//! M107 Runtime KTX2 (BC7/BC5) PBR Manifest Loader, Disk Magic-Header Validator & Wave-5 Binder.
//!
//! Responsibilities:
//! 1. Scans `rust/assets/pbr/*.ktx2` at startup and validates the 12-byte KTX2 v2.0 binary magic
//!    header (`0xAB 0x4B 0x54 0x58 0x20 0x32 0x30 0xBB 0x0D 0x0A 0x1A 0x0A`) and 80-byte header
//!    metadata directly from disk without decoding full payloads.
//! 2. Reads `rust/assets/pbr/wave5/ktx2_manifest.json` (`schema_version == 1`, matching
//!    `tools/cook_ktx2_pbr.py` 1:1), validates every referenced `.ktx2` file on disk (magic, PoT
//!    dimensions, mip levels, and expected BC7/BC5 Vulkan format IDs), and deduplicates Bevy
//!    `Handle<Image>` loads through `AssetServer`.
//! 3. Binds validated BC7 (`albedo` sRGB, `orm` linear) and BC5 (`normal` linear) texture handles
//!    onto spawned Wave-5 glTF `StandardMaterial`s at runtime with safe fallback to embedded GLB
//!    textures whenever a manifest or KTX2 asset is missing, corrupt, or fails to load.
//! 4. Exposes live telemetry via `Ktx2PbrTelemetry` and `Ktx2PbrRegistry`.

use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    sync::RwLock,
};

static ACTIVE_ASSET_ROOT: RwLock<Option<PathBuf>> = RwLock::new(None);

/// Records the active resolved `rust/assets` root directory so `textures.rs` can inspect disk
/// & `pbr/portable/` drop-in files identically to `AssetPlugin.file_path`.
pub(crate) fn set_active_asset_root(root: PathBuf) {
    if let Ok(mut guard) = ACTIVE_ASSET_ROOT.write() {
        *guard = Some(root);
    }
}

/// Returns the active `rust/assets` directory, preferring the root configured via
/// `init_ktx2_pbr_registry` and falling back cleanly across CWD, manifest, and exe ancestors.
pub(crate) fn active_asset_root() -> PathBuf {
    if let Ok(guard) = ACTIVE_ASSET_ROOT.read()
        && let Some(root) = guard.as_ref()
    {
        return root.clone();
    }
    if let Ok(cwd) = std::env::current_dir() {
        for cand in [cwd.join("rust/assets"), cwd.join("assets")] {
            if cand.is_dir() {
                return cand;
            }
        }
    }
    let manifest_assets = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("assets");
    if manifest_assets.is_dir() {
        return manifest_assets;
    }
    if let Ok(exe) = std::env::current_exe() {
        for ancestor in exe.ancestors().skip(1) {
            for rel in ["rust/assets", "assets"] {
                let cand = ancestor.join(rel);
                if cand.is_dir() {
                    return cand;
                }
            }
        }
    }
    PathBuf::from("rust/assets")
}

/// Validates a binary glTF (`.glb`) 12-byte magic header (`"glTF"`, version 2, size >= 20 bytes).
pub fn validate_glb_file(path: &Path) -> Result<u64, String> {
    let mut file =
        File::open(path).map_err(|err| format!("failed opening `{}`: {err}", path.display()))?;
    let file_bytes = file
        .metadata()
        .map_err(|err| format!("failed reading metadata for `{}`: {err}", path.display()))?
        .len();
    if file_bytes < 20 {
        return Err(format!(
            "`{}` too small for GLB ({file_bytes} bytes)",
            path.display()
        ));
    }
    let mut header = [0u8; 12];
    file.read_exact(&mut header)
        .map_err(|err| format!("failed reading GLB header `{}`: {err}", path.display()))?;
    if &header[..4] != b"glTF" {
        return Err(format!("invalid GLB magic in `{}`", path.display()));
    }
    let version = u32::from_le_bytes([header[4], header[5], header[6], header[7]]);
    if version != 2 {
        return Err(format!(
            "unsupported GLB version {version} in `{}`",
            path.display()
        ));
    }
    Ok(file_bytes)
}

/// Disk resolution outcome for an optional gitignored PBR `.ktx2` or `pbr/props/*.glb` asset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PbrDiskResolution {
    /// Found and header-validated under `rust/assets/pbr/...`.
    NativeDisk(String),
    /// Found and header-validated under the portable drop-in `rust/assets/pbr/portable/...`.
    PortableDropIn(String),
    /// Absent or invalid on disk — caller should use deterministic procedural fallback.
    Missing,
}

fn validate_pbr_candidate(disk_path: &Path, rel: &str) -> bool {
    if !disk_path.is_file() {
        return false;
    }
    if rel.ends_with(".ktx2") {
        validate_ktx2_file(disk_path).is_ok()
    } else if rel.ends_with(".glb") {
        validate_glb_file(disk_path).is_ok()
    } else {
        true
    }
}

/// Resolves a PBR asset relative to `rust/assets/pbr/` (`pbr_rel` may optionally start with `pbr/`),
/// checking native `pbr/...` first, then portable drop-in `pbr/portable/...`, verifying binary
/// magic headers before ever invoking `AssetServer::load`.
pub fn resolve_pbr_asset_path(asset_root: &Path, pbr_rel: &str) -> PbrDiskResolution {
    let norm = normalize_asset_rel(pbr_rel);
    let inner = norm.strip_prefix("pbr/").unwrap_or(&norm);
    if !is_safe_asset_rel(inner) {
        return PbrDiskResolution::Missing;
    }
    let native_rel = format!("pbr/{inner}");
    let native_disk = asset_root.join(&native_rel);
    if validate_pbr_candidate(&native_disk, inner) {
        return PbrDiskResolution::NativeDisk(native_rel);
    }
    let portable_rel = format!("pbr/portable/{inner}");
    let portable_disk = asset_root.join(&portable_rel);
    if validate_pbr_candidate(&portable_disk, inner) {
        return PbrDiskResolution::PortableDropIn(portable_rel);
    }
    PbrDiskResolution::Missing
}

use bevy::{
    asset::LoadState,
    gltf::GltfMaterialName,
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
};
use serde::{Deserialize, Serialize};

/// Canonical 12-byte KTX2 v2.0 file identifier (`«KTX 20»\r\n\x1A\n`).
pub const KTX2_MAGIC: [u8; 12] = [
    0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A,
];

/// Minimum KTX2 v2.0 binary header size in bytes (12-byte identifier + 68-byte fixed header).
pub const KTX2_HEADER_MIN_BYTES: usize = 80;

/// Expected schema version for `rust/assets/pbr/wave5/ktx2_manifest.json`.
pub const KTX2_MANIFEST_SCHEMA_VERSION: u32 = 1;

/// Asset-relative path of the cooked Wave-5 KTX2 manifest under `rust/assets/`.
pub const WAVE5_MANIFEST_REL_PATH: &str = "pbr/wave5/ktx2_manifest.json";

/// Vulkan format constants verified on cooked KTX2 BC7/BC5 assets.
pub const VK_FORMAT_UNDEFINED: u32 = 0;
pub const VK_FORMAT_BC5_UNORM_BLOCK: u32 = 141;
pub const VK_FORMAT_BC7_UNORM_BLOCK: u32 = 145;
pub const VK_FORMAT_BC7_SRGB_BLOCK: u32 = 146;

/// Parsed KTX2 v2.0 fixed binary header fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ktx2HeaderInfo {
    pub vk_format_id: u32,
    pub type_size: u32,
    pub pixel_width: u32,
    pub pixel_height: u32,
    pub pixel_depth: u32,
    pub layer_count: u32,
    pub face_count: u32,
    pub level_count: u32,
    pub supercompression_scheme: u32,
    pub file_bytes: u64,
}

impl Ktx2HeaderInfo {
    #[inline]
    pub const fn is_power_of_two(&self) -> bool {
        self.pixel_width > 0
            && self.pixel_height > 0
            && self.pixel_width.is_power_of_two()
            && self.pixel_height.is_power_of_two()
    }
}

/// Validates a KTX2 v2.0 header buffer (`>= 80` bytes) and rejects corrupt magic bytes.
pub fn parse_ktx2_header_bytes(bytes: &[u8], file_bytes: u64) -> Result<Ktx2HeaderInfo, String> {
    if bytes.len() < KTX2_HEADER_MIN_BYTES {
        return Err(format!(
            "truncated KTX2 header: {} bytes (minimum {})",
            bytes.len(),
            KTX2_HEADER_MIN_BYTES
        ));
    }
    if bytes[..12] != KTX2_MAGIC {
        return Err(format!(
            "invalid KTX2 v2.0 magic header: got {:02x?}",
            &bytes[..12]
        ));
    }
    let read_u32 = |offset: usize| -> u32 {
        u32::from_le_bytes([
            bytes[offset],
            bytes[offset + 1],
            bytes[offset + 2],
            bytes[offset + 3],
        ])
    };
    let info = Ktx2HeaderInfo {
        vk_format_id: read_u32(12),
        type_size: read_u32(16),
        pixel_width: read_u32(20),
        pixel_height: read_u32(24),
        pixel_depth: read_u32(28),
        layer_count: read_u32(32),
        face_count: read_u32(36),
        level_count: read_u32(40),
        supercompression_scheme: read_u32(44),
        file_bytes,
    };
    if info.pixel_width == 0 || info.pixel_height == 0 {
        return Err(format!(
            "invalid KTX2 dimensions {}x{}",
            info.pixel_width, info.pixel_height
        ));
    }
    if info.face_count == 0 {
        return Err("invalid KTX2 face_count == 0".to_owned());
    }
    Ok(info)
}

/// Reads only the 80-byte header of an on-disk `.ktx2` file and validates its KTX2 v2.0 magic.
pub fn validate_ktx2_file(path: &Path) -> Result<Ktx2HeaderInfo, String> {
    let mut file =
        File::open(path).map_err(|err| format!("failed opening `{}`: {err}", path.display()))?;
    let file_bytes = file
        .metadata()
        .map_err(|err| format!("failed reading metadata for `{}`: {err}", path.display()))?
        .len();
    if file_bytes < KTX2_HEADER_MIN_BYTES as u64 {
        return Err(format!(
            "`{}` too small ({file_bytes} bytes < {KTX2_HEADER_MIN_BYTES})",
            path.display()
        ));
    }
    let mut header = [0u8; KTX2_HEADER_MIN_BYTES];
    file.read_exact(&mut header)
        .map_err(|err| format!("failed reading header of `{}`: {err}", path.display()))?;
    parse_ktx2_header_bytes(&header, file_bytes)
}

/// PBR texture slot bound from `ktx2_manifest.json`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ktx2PbrSlot {
    Albedo,
    Orm,
    Normal,
}

impl Ktx2PbrSlot {
    #[inline]
    pub const fn is_srgb(self) -> bool {
        matches!(self, Self::Albedo)
    }

    #[inline]
    pub const fn expected_vk_format_name(self) -> &'static str {
        match self {
            Self::Albedo => "BC7_SRGB",
            Self::Orm => "BC7_UNORM",
            Self::Normal => "BC5_UNORM",
        }
    }

    #[inline]
    pub const fn expected_vk_format_id(self) -> u32 {
        match self {
            Self::Albedo => VK_FORMAT_BC7_SRGB_BLOCK,
            Self::Orm => VK_FORMAT_BC7_UNORM_BLOCK,
            Self::Normal => VK_FORMAT_BC5_UNORM_BLOCK,
        }
    }
}

/// One deterministic manifest record matching `rust/assets/pbr/wave5/ktx2_manifest.json` 1:1.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ktx2ManifestEntry {
    pub id: String,
    pub source_glb: String,
    pub material_name: String,
    pub slot: Ktx2PbrSlot,
    pub ktx2_rel_path: String,
    pub vk_format: String,
    pub width: u32,
    pub height: u32,
    pub mip_levels: u32,
    pub sha256: String,
}

/// Top-level Wave-5 KTX2 PBR manifest matching `tools/cook_ktx2_pbr.py` 1:1.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ktx2Wave5Manifest {
    pub schema_version: u32,
    pub asset_root_rel: String,
    pub unique_ktx2_files: u32,
    pub total_ktx2_bytes: u64,
    pub entries: Vec<Ktx2ManifestEntry>,
}

fn collect_ktx2_files_recursive(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(read_dir) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in read_dir.filter_map(Result::ok) {
        let path = entry.path();
        if path.is_dir() {
            collect_ktx2_files_recursive(&path, out);
        } else if path.is_file()
            && path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("ktx2"))
        {
            out.push(path);
        }
    }
}

/// Normalizes an asset-relative path to forward slashes without leading `./`.
fn normalize_asset_rel(raw: &str) -> String {
    let replaced = raw.trim().replace('\\', "/");
    replaced.trim_start_matches("./").to_owned()
}

/// Rejects absolute paths or `..` traversal segments inside manifest relative paths.
fn is_safe_asset_rel(rel: &str) -> bool {
    if rel.is_empty() || rel.starts_with('/') || rel.contains(':') {
        return false;
    }
    !rel.split('/').any(|seg| seg.is_empty() || seg == "..")
}

/// Validates SHA-256 hex format (64 lowercase or uppercase ASCII hex chars).
fn is_valid_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Validates manifest structural invariants before touching disk files.
pub fn validate_manifest(manifest: &Ktx2Wave5Manifest) -> Result<(), String> {
    if manifest.schema_version != KTX2_MANIFEST_SCHEMA_VERSION {
        return Err(format!(
            "unsupported ktx2_manifest schema_version {} (expected {})",
            manifest.schema_version, KTX2_MANIFEST_SCHEMA_VERSION
        ));
    }
    let mut seen_ids = HashSet::with_capacity(manifest.entries.len());
    for entry in &manifest.entries {
        if entry.id.trim().is_empty() || !seen_ids.insert(entry.id.as_str()) {
            return Err(format!(
                "empty or duplicate manifest entry id `{}`",
                entry.id
            ));
        }
        let glb_rel = normalize_asset_rel(&entry.source_glb);
        let ktx_rel = normalize_asset_rel(&entry.ktx2_rel_path);
        if !is_safe_asset_rel(&glb_rel) || !is_safe_asset_rel(&ktx_rel) {
            return Err(format!(
                "unsafe relative path in manifest entry `{}` (`{}` / `{}`)",
                entry.id, entry.source_glb, entry.ktx2_rel_path
            ));
        }
        if entry.material_name.trim().is_empty() {
            return Err(format!(
                "empty material_name in manifest entry `{}`",
                entry.id
            ));
        }
        if entry.vk_format != entry.slot.expected_vk_format_name() {
            return Err(format!(
                "manifest entry `{}` vk_format `{}` mismatches slot {:?} (expected `{}`)",
                entry.id,
                entry.vk_format,
                entry.slot,
                entry.slot.expected_vk_format_name()
            ));
        }
        if entry.width == 0
            || entry.height == 0
            || !entry.width.is_power_of_two()
            || !entry.height.is_power_of_two()
        {
            return Err(format!(
                "manifest entry `{}` non-PoT dimensions {}x{}",
                entry.id, entry.width, entry.height
            ));
        }
        if entry.mip_levels == 0 {
            return Err(format!("manifest entry `{}` mip_levels == 0", entry.id));
        }
        if !is_valid_sha256_hex(&entry.sha256) {
            return Err(format!(
                "manifest entry `{}` has malformed sha256 `{}`",
                entry.id, entry.sha256
            ));
        }
    }
    Ok(())
}

/// Cached Bevy `Handle<Image>` slots for one Wave-5 glTF material.
#[derive(Clone, Debug, Default)]
pub struct Wave5MaterialSlots {
    pub albedo: Option<Handle<Image>>,
    pub orm: Option<Handle<Image>>,
    pub normal: Option<Handle<Image>>,
}

impl Wave5MaterialSlots {
    #[inline]
    pub fn set_slot(&mut self, slot: Ktx2PbrSlot, handle: Handle<Image>) {
        match slot {
            Ktx2PbrSlot::Albedo => self.albedo = Some(handle),
            Ktx2PbrSlot::Orm => self.orm = Some(handle),
            Ktx2PbrSlot::Normal => self.normal = Some(handle),
        }
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.albedo.is_none() && self.orm.is_none() && self.normal.is_none()
    }
}

/// Runtime telemetry snapshot exported as a Bevy `Resource` for inspection & automated QA.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Ktx2PbrTelemetry {
    pub manifest_loaded: bool,
    pub manifest_schema_version: u32,
    pub manifest_entries_total: usize,
    pub manifest_entries_valid: usize,
    pub manifest_entries_invalid: usize,
    pub scanned_pbr_ktx2_valid: usize,
    pub scanned_portable_ktx2_valid: usize,
    pub scanned_pbr_ktx2_invalid: usize,
    pub cached_unique_handles: usize,
    pub bound_wave5_materials: usize,
    pub bound_slot_overrides: usize,
    pub fallback_materials: usize,
    pub total_validated_ktx2_bytes: u64,
    pub last_error: Option<String>,
}

/// Runtime KTX2 PBR asset registry, handle deduplication cache, and Wave-5 material binding table.
#[derive(Resource, Default)]
pub struct Ktx2PbrRegistry {
    pub asset_root: PathBuf,
    pub manifest_path: PathBuf,
    pub handle_cache: HashMap<String, Handle<Image>>,
    pub validated_headers: HashMap<String, Ktx2HeaderInfo>,
    pub material_slots: HashMap<(String, String), Wave5MaterialSlots>,
    pub unique_name_fallback: HashMap<String, Wave5MaterialSlots>,
    pub bound_materials: HashSet<AssetId<StandardMaterial>>,
    pub telemetry: Ktx2PbrTelemetry,
}

fn load_ktx2_handle(asset_server: &AssetServer, rel_path: String, is_srgb: bool) -> Handle<Image> {
    asset_server
        .load_builder()
        .with_settings(move |s: &mut ImageLoaderSettings| {
            s.is_srgb = is_srgb;
            s.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                address_mode_u: ImageAddressMode::Repeat,
                address_mode_v: ImageAddressMode::Repeat,
                anisotropy_clamp: 16,
                ..ImageSamplerDescriptor::linear()
            });
        })
        .load(rel_path)
}

impl Ktx2PbrRegistry {
    /// Resolves `rust/assets` from `repo_root`, scans `pbr/*.ktx2`, parses & validates
    /// `pbr/wave5/ktx2_manifest.json`, and caches deduplicated `Handle<Image>` slots via `AssetServer`.
    pub fn load_from_repo(repo_root: &Path, asset_server: Option<&AssetServer>) -> Self {
        let candidate = repo_root.join("rust/assets");
        let asset_root = if candidate.is_dir() {
            candidate
        } else {
            PathBuf::from("assets")
        };
        Self::load_from_asset_root(&asset_root, asset_server)
    }

    /// Loads directly from an explicit `asset_root` directory (also used by unit tests).
    pub fn load_from_asset_root(asset_root: &Path, asset_server: Option<&AssetServer>) -> Self {
        let manifest_path = asset_root.join(WAVE5_MANIFEST_REL_PATH);
        let mut reg = Self {
            asset_root: asset_root.to_path_buf(),
            manifest_path: manifest_path.clone(),
            ..Default::default()
        };

        // 1. Recursively scan `rust/assets/pbr/**/*.ktx2` (both top-level & Wave-5 packs) and
        //    validate every KTX2 v2.0 magic header.
        let pbr_dir = asset_root.join("pbr");
        let mut scanned_paths: HashSet<PathBuf> = HashSet::new();
        let mut ktx_files: Vec<PathBuf> = Vec::new();
        collect_ktx2_files_recursive(&pbr_dir, &mut ktx_files);
        ktx_files.sort();
        for path in ktx_files {
            let is_portable = path
                .strip_prefix(&pbr_dir)
                .ok()
                .and_then(|rel| rel.components().next())
                .is_some_and(|c| c.as_os_str().eq_ignore_ascii_case("portable"));
            match validate_ktx2_file(&path) {
                Ok(info) => {
                    reg.telemetry.scanned_pbr_ktx2_valid += 1;
                    if is_portable {
                        reg.telemetry.scanned_portable_ktx2_valid += 1;
                    }
                    reg.telemetry.total_validated_ktx2_bytes = reg
                        .telemetry
                        .total_validated_ktx2_bytes
                        .saturating_add(info.file_bytes);
                    scanned_paths.insert(path);
                }
                Err(err) => {
                    reg.telemetry.scanned_pbr_ktx2_invalid += 1;
                    reg.telemetry.last_error = Some(err);
                }
            }
        }

        // 2. Read & validate `pbr/wave5/ktx2_manifest.json` with safe fallback if missing/corrupt.
        let raw_manifest = match std::fs::read_to_string(&manifest_path) {
            Ok(s) => s,
            Err(err) => {
                reg.telemetry.last_error = Some(format!(
                    "wave5 manifest unavailable at `{}` ({err}); using embedded GLB fallback",
                    manifest_path.display()
                ));
                return reg;
            }
        };
        let manifest: Ktx2Wave5Manifest = match serde_json::from_str(&raw_manifest) {
            Ok(m) => m,
            Err(err) => {
                reg.telemetry.last_error = Some(format!(
                    "failed parsing wave5 ktx2_manifest.json ({err}); using embedded GLB fallback"
                ));
                return reg;
            }
        };
        if let Err(err) = validate_manifest(&manifest) {
            reg.telemetry.last_error = Some(err);
            return reg;
        }

        reg.telemetry.manifest_loaded = true;
        reg.telemetry.manifest_schema_version = manifest.schema_version;
        reg.telemetry.manifest_entries_total = manifest.entries.len();

        // Track material-name uniqueness so fallback lookup is strictly unambiguous.
        let mut name_to_glbs: HashMap<String, HashSet<String>> = HashMap::new();
        let mut validated_unique_paths: HashSet<String> = HashSet::new();

        for entry in &manifest.entries {
            let rel_ktx = normalize_asset_rel(&entry.ktx2_rel_path);
            let rel_glb = normalize_asset_rel(&entry.source_glb);
            let disk_path = asset_root.join(&rel_ktx);

            // Validate disk header once per unique `.ktx2` path, caching the parsed header.
            let header = if let Some(&cached) = reg.validated_headers.get(&rel_ktx) {
                Ok(cached)
            } else {
                match validate_ktx2_file(&disk_path) {
                    Ok(info) => {
                        reg.validated_headers.insert(rel_ktx.clone(), info);
                        if validated_unique_paths.insert(rel_ktx.clone())
                            && !scanned_paths.contains(&disk_path)
                        {
                            reg.telemetry.total_validated_ktx2_bytes = reg
                                .telemetry
                                .total_validated_ktx2_bytes
                                .saturating_add(info.file_bytes);
                        }
                        Ok(info)
                    }
                    Err(err) => Err(err),
                }
            };

            let header = match header {
                Ok(info) => info,
                Err(err) => {
                    reg.telemetry.manifest_entries_invalid += 1;
                    reg.telemetry.last_error = Some(format!("entry `{}`: {err}", entry.id));
                    continue;
                }
            };

            // Verify on-disk KTX2 header matches manifest PoT dimensions, mip levels & BC7/BC5 format.
            let format_ok = header.vk_format_id == VK_FORMAT_UNDEFINED
                || header.vk_format_id == entry.slot.expected_vk_format_id();
            if !header.is_power_of_two()
                || header.pixel_width != entry.width
                || header.pixel_height != entry.height
                || header.level_count < entry.mip_levels
                || !format_ok
            {
                reg.telemetry.manifest_entries_invalid += 1;
                reg.telemetry.last_error = Some(format!(
                    "entry `{}` header mismatch on `{rel_ktx}`: disk={}x{} mips={} vk={} vs manifest={}x{} mips={} {}",
                    entry.id,
                    header.pixel_width,
                    header.pixel_height,
                    header.level_count,
                    header.vk_format_id,
                    entry.width,
                    entry.height,
                    entry.mip_levels,
                    entry.vk_format,
                ));
                continue;
            }

            reg.telemetry.manifest_entries_valid += 1;
            name_to_glbs
                .entry(entry.material_name.clone())
                .or_default()
                .insert(rel_glb.clone());

            let handle = if let Some(existing) = reg.handle_cache.get(&rel_ktx) {
                existing.clone()
            } else if let Some(server) = asset_server {
                let h = load_ktx2_handle(server, rel_ktx.clone(), entry.slot.is_srgb());
                reg.handle_cache.insert(rel_ktx.clone(), h.clone());
                h
            } else {
                // Headless/unit-test mode without an AssetServer: still track unique validated paths.
                reg.handle_cache.entry(rel_ktx.clone()).or_default().clone()
            };

            reg.material_slots
                .entry((rel_glb, entry.material_name.clone()))
                .or_default()
                .set_slot(entry.slot, handle);
        }

        // Populate unambiguous material-name fallback lookup for scenes lacking AssetPath metadata.
        for ((_glb, mat_name), slots) in &reg.material_slots {
            if name_to_glbs
                .get(mat_name)
                .is_some_and(|glbs| glbs.len() == 1)
            {
                reg.unique_name_fallback
                    .insert(mat_name.clone(), slots.clone());
            }
        }

        reg.telemetry.cached_unique_handles = reg.handle_cache.len();
        reg
    }

    /// Looks up cached Wave-5 BC7/BC5 PBR texture slots for `(source_glb, material_name)`.
    pub fn lookup_slots(
        &self,
        source_glb: Option<&str>,
        material_name: &str,
    ) -> Option<&Wave5MaterialSlots> {
        if let Some(glb) = source_glb {
            let norm = normalize_asset_rel(glb);
            if let Some(slots) = self.material_slots.get(&(norm, material_name.to_owned())) {
                return Some(slots);
            }
        }
        self.unique_name_fallback.get(material_name)
    }
}

/// Applies available BC7/BC5 PBR handles onto a `StandardMaterial` with safe fallback.
/// Returns the number of texture slots overridden (`0..=3`).
pub fn apply_slots_to_material(
    mat: &mut StandardMaterial,
    slots: &Wave5MaterialSlots,
    asset_server: Option<&AssetServer>,
) -> usize {
    let is_usable = |h: &Handle<Image>| -> bool {
        match asset_server {
            Some(server) => !matches!(server.get_load_state(h.id()), Some(LoadState::Failed(_))),
            None => true,
        }
    };

    let mut applied = 0usize;
    if let Some(albedo) = &slots.albedo
        && is_usable(albedo)
    {
        mat.base_color_texture = Some(albedo.clone());
        applied += 1;
    }
    if let Some(orm) = &slots.orm
        && is_usable(orm)
    {
        mat.occlusion_texture = Some(orm.clone());
        mat.metallic_roughness_texture = Some(orm.clone());
        applied += 1;
    }
    if let Some(normal) = &slots.normal
        && is_usable(normal)
    {
        mat.normal_map_texture = Some(normal.clone());
        applied += 1;
    }
    applied
}

/// Startup helper registering `Ktx2PbrRegistry` & `Ktx2PbrTelemetry` in Bevy `setup_scene`.
pub fn init_ktx2_pbr_registry(
    commands: &mut Commands,
    repo_root: &Path,
    asset_server: &AssetServer,
) {
    let reg = Ktx2PbrRegistry::load_from_repo(repo_root, Some(asset_server));
    set_active_asset_root(reg.asset_root.clone());
    let tel = reg.telemetry.clone();
    println!(
        "[jianghu_ktx2] root={} manifest={} | PBR scan valid={} portable={} invalid={} | Wave5 loaded={} entries={}/{} unique_handles={} bytes={}",
        reg.asset_root.display(),
        reg.manifest_path.display(),
        tel.scanned_pbr_ktx2_valid,
        tel.scanned_portable_ktx2_valid,
        tel.scanned_pbr_ktx2_invalid,
        tel.manifest_loaded,
        tel.manifest_entries_valid,
        tel.manifest_entries_total,
        tel.cached_unique_handles,
        tel.total_validated_ktx2_bytes,
    );
    commands.insert_resource(tel);
    commands.insert_resource(reg);
}

/// Update system binding validated Wave-5 BC7/BC5 KTX2 handles onto spawned glTF `StandardMaterial`s
/// with zero per-frame rescanning and safe fallback to embedded GLB textures.
#[allow(clippy::type_complexity)]
pub fn bind_wave5_ktx2_materials(
    asset_server: Option<Res<AssetServer>>,
    mut registry: ResMut<Ktx2PbrRegistry>,
    mut telemetry: ResMut<Ktx2PbrTelemetry>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    spawned_q: Query<
        (&MeshMaterial3d<StandardMaterial>, &GltfMaterialName),
        Added<MeshMaterial3d<StandardMaterial>>,
    >,
) {
    if !registry.telemetry.manifest_loaded {
        return;
    }
    let server_ref = asset_server.as_deref();
    let mut changed = false;
    for (mat_comp, gltf_name) in &spawned_q {
        let mat_id = mat_comp.0.id();
        if registry.bound_materials.contains(&mat_id) {
            continue;
        }
        let source_glb = server_ref
            .and_then(|s| s.get_path(mat_id))
            .map(|p| p.path().to_string_lossy().into_owned());
        let Some(slots) = registry
            .lookup_slots(source_glb.as_deref(), &gltf_name.0)
            .cloned()
        else {
            continue;
        };
        if slots.is_empty() {
            registry.telemetry.fallback_materials += 1;
            registry.bound_materials.insert(mat_id);
            changed = true;
            continue;
        }
        if let Some(mut mat) = materials.get_mut(mat_id) {
            let applied = apply_slots_to_material(&mut mat, &slots, server_ref);
            if applied > 0 {
                registry.telemetry.bound_wave5_materials += 1;
                registry.telemetry.bound_slot_overrides += applied;
            } else {
                registry.telemetry.fallback_materials += 1;
            }
            registry.bound_materials.insert(mat_id);
            changed = true;
        }
    }
    if changed {
        *telemetry = registry.telemetry.clone();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthesize_ktx2_header(vk_format: u32, width: u32, height: u32, levels: u32) -> [u8; 80] {
        let mut buf = [0u8; 80];
        buf[..12].copy_from_slice(&KTX2_MAGIC);
        buf[12..16].copy_from_slice(&vk_format.to_le_bytes());
        buf[16..20].copy_from_slice(&1u32.to_le_bytes()); // typeSize
        buf[20..24].copy_from_slice(&width.to_le_bytes());
        buf[24..28].copy_from_slice(&height.to_le_bytes());
        buf[28..32].copy_from_slice(&0u32.to_le_bytes()); // pixelDepth
        buf[32..36].copy_from_slice(&0u32.to_le_bytes()); // layerCount
        buf[36..40].copy_from_slice(&1u32.to_le_bytes()); // faceCount
        buf[40..44].copy_from_slice(&levels.to_le_bytes());
        buf[44..48].copy_from_slice(&2u32.to_le_bytes()); // Zstandard supercompression
        buf
    }

    fn repo_root_from_manifest() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("..")
    }

    #[test]
    fn valid_ktx2_magic_and_bc7_bc5_headers_parse_cleanly() {
        let bc7_srgb = synthesize_ktx2_header(VK_FORMAT_BC7_SRGB_BLOCK, 512, 512, 10);
        let info = parse_ktx2_header_bytes(&bc7_srgb, 244_230).expect("valid BC7_SRGB KTX2");
        assert_eq!(info.vk_format_id, VK_FORMAT_BC7_SRGB_BLOCK);
        assert_eq!(info.pixel_width, 512);
        assert_eq!(info.pixel_height, 512);
        assert_eq!(info.level_count, 10);
        assert_eq!(info.supercompression_scheme, 2);
        assert!(info.is_power_of_two());

        let bc5_norm = synthesize_ktx2_header(VK_FORMAT_BC5_UNORM_BLOCK, 256, 256, 9);
        let info_n = parse_ktx2_header_bytes(&bc5_norm, 80_000).expect("valid BC5_UNORM KTX2");
        assert_eq!(info_n.vk_format_id, VK_FORMAT_BC5_UNORM_BLOCK);
        assert_eq!(info_n.level_count, 9);
    }

    #[test]
    fn negative_control_rejects_corrupt_magic_bytes_and_truncated_headers() {
        // 1. Corrupt single byte in 12-byte KTX2 v2.0 magic identifier
        let mut corrupt = synthesize_ktx2_header(VK_FORMAT_BC7_SRGB_BLOCK, 512, 512, 10);
        corrupt[0] = 0x89; // PNG-like corruption
        let err = parse_ktx2_header_bytes(&corrupt, 80).expect_err("corrupt magic must fail");
        assert!(err.contains("invalid KTX2 v2.0 magic header"));

        // 2. PNG file magic bytes strictly rejected
        let mut png_bytes = [0u8; 80];
        png_bytes[..8].copy_from_slice(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
        assert!(parse_ktx2_header_bytes(&png_bytes, 80).is_err());

        // 3. Truncated (< 80 bytes) header strictly rejected
        assert!(parse_ktx2_header_bytes(&KTX2_MAGIC, 12).is_err());
        assert!(parse_ktx2_header_bytes(&corrupt[..79], 79).is_err());

        // 4. Zero dimensions strictly rejected
        let zero_dim = synthesize_ktx2_header(VK_FORMAT_BC7_UNORM_BLOCK, 0, 256, 9);
        assert!(parse_ktx2_header_bytes(&zero_dim, 80).is_err());
    }

    #[test]
    fn loads_real_repo_pbr_ktx2_and_wave5_manifest_with_zero_invalid_entries() {
        let repo = repo_root_from_manifest();
        let reg = Ktx2PbrRegistry::load_from_repo(&repo, None);
        assert!(
            reg.telemetry.scanned_pbr_ktx2_valid > 0,
            "expected valid scanned rust/assets/pbr/*.ktx2 files"
        );
        assert_eq!(
            reg.telemetry.scanned_pbr_ktx2_invalid, 0,
            "all committed rust/assets/pbr/*.ktx2 files must have valid KTX2 v2.0 headers"
        );
        assert!(
            reg.telemetry.manifest_loaded,
            "expected rust/assets/pbr/wave5/ktx2_manifest.json to load cleanly: {:?}",
            reg.telemetry.last_error
        );
        assert_eq!(reg.telemetry.manifest_schema_version, 1);
        assert_eq!(
            reg.telemetry.manifest_entries_invalid, 0,
            "zero invalid Wave-5 manifest entries allowed: {:?}",
            reg.telemetry.last_error
        );
        assert_eq!(
            reg.telemetry.manifest_entries_valid,
            reg.telemetry.manifest_entries_total
        );
        assert!(reg.telemetry.manifest_entries_total >= 141);
        assert!(reg.telemetry.cached_unique_handles >= 45);
        assert!(
            reg.lookup_slots(
                Some("models/m94_wave5a_cities/m94_jingdezhen_dragon_kiln_chimney.glb"),
                "CamphorTimber"
            )
            .is_some()
        );
    }

    #[test]
    fn negative_control_corrupt_disk_ktx2_is_rejected_while_valid_slots_bind_cleanly() {
        let scratch = PathBuf::from(format!(
            r"E:\tmp\jianghu\test_ktx2_runtime_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&scratch);
        let wave5_dir = scratch.join("pbr").join("wave5");
        std::fs::create_dir_all(&wave5_dir).expect("create E: scratch wave5 dir");

        let valid_albedo = wave5_dir.join("good_albedo.bc7.ktx2");
        let valid_orm = wave5_dir.join("good_orm.bc7.ktx2");
        let corrupt_normal = wave5_dir.join("corrupt_normal.bc5.ktx2");

        std::fs::write(
            &valid_albedo,
            synthesize_ktx2_header(VK_FORMAT_BC7_SRGB_BLOCK, 512, 512, 10),
        )
        .expect("write valid albedo");
        std::fs::write(
            &valid_orm,
            synthesize_ktx2_header(VK_FORMAT_BC7_UNORM_BLOCK, 256, 256, 9),
        )
        .expect("write valid orm");
        let mut bad_norm = synthesize_ktx2_header(VK_FORMAT_BC5_UNORM_BLOCK, 256, 256, 9);
        bad_norm[3] = b'Z'; // Corrupt magic byte!
        std::fs::write(&corrupt_normal, bad_norm).expect("write corrupt normal");

        let sha_stub = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let manifest = Ktx2Wave5Manifest {
            schema_version: 1,
            asset_root_rel: "rust/assets".to_owned(),
            unique_ktx2_files: 3,
            total_ktx2_bytes: 240,
            entries: vec![
                Ktx2ManifestEntry {
                    id: "test_glb/TestMat/albedo".to_owned(),
                    source_glb: "models/m94_wave5a_cities/test.glb".to_owned(),
                    material_name: "TestMat".to_owned(),
                    slot: Ktx2PbrSlot::Albedo,
                    ktx2_rel_path: "pbr/wave5/good_albedo.bc7.ktx2".to_owned(),
                    vk_format: "BC7_SRGB".to_owned(),
                    width: 512,
                    height: 512,
                    mip_levels: 10,
                    sha256: sha_stub.to_owned(),
                },
                Ktx2ManifestEntry {
                    id: "test_glb/TestMat/orm".to_owned(),
                    source_glb: "models/m94_wave5a_cities/test.glb".to_owned(),
                    material_name: "TestMat".to_owned(),
                    slot: Ktx2PbrSlot::Orm,
                    ktx2_rel_path: "pbr/wave5/good_orm.bc7.ktx2".to_owned(),
                    vk_format: "BC7_UNORM".to_owned(),
                    width: 256,
                    height: 256,
                    mip_levels: 9,
                    sha256: sha_stub.to_owned(),
                },
                Ktx2ManifestEntry {
                    id: "test_glb/TestMat/normal".to_owned(),
                    source_glb: "models/m94_wave5a_cities/test.glb".to_owned(),
                    material_name: "TestMat".to_owned(),
                    slot: Ktx2PbrSlot::Normal,
                    ktx2_rel_path: "pbr/wave5/corrupt_normal.bc5.ktx2".to_owned(),
                    vk_format: "BC5_UNORM".to_owned(),
                    width: 256,
                    height: 256,
                    mip_levels: 9,
                    sha256: sha_stub.to_owned(),
                },
            ],
        };
        std::fs::write(
            wave5_dir.join("ktx2_manifest.json"),
            serde_json::to_string_pretty(&manifest).expect("serialize manifest"),
        )
        .expect("write manifest");

        let reg = Ktx2PbrRegistry::load_from_asset_root(&scratch, None);
        assert!(reg.telemetry.manifest_loaded);
        assert_eq!(reg.telemetry.manifest_entries_total, 3);
        assert_eq!(reg.telemetry.manifest_entries_valid, 2);
        assert_eq!(reg.telemetry.manifest_entries_invalid, 1);
        assert_eq!(reg.telemetry.cached_unique_handles, 2);
        assert!(
            reg.telemetry
                .last_error
                .as_deref()
                .is_some_and(|e| e.contains("invalid KTX2 v2.0 magic header"))
        );

        // Bind via live Bevy ECS system: valid albedo & ORM bind while corrupt normal keeps fallback!
        let mut world = World::new();
        let mut mat_assets = Assets::<StandardMaterial>::default();
        let fallback_normal = Handle::<Image>::default();
        let mat_handle = mat_assets.add(StandardMaterial {
            normal_map_texture: Some(fallback_normal.clone()),
            ..default()
        });
        let tel = reg.telemetry.clone();
        world.insert_resource(mat_assets);
        world.insert_resource(reg);
        world.insert_resource(tel);
        world.spawn((
            MeshMaterial3d(mat_handle.clone()),
            GltfMaterialName("TestMat".to_owned()),
        ));

        world
            .run_system_cached(bind_wave5_ktx2_materials)
            .expect("run wave5 KTX2 binder");

        let tel_after = world.resource::<Ktx2PbrTelemetry>();
        assert_eq!(tel_after.bound_wave5_materials, 1);
        assert_eq!(tel_after.bound_slot_overrides, 2);
        let bound_mat = world
            .resource::<Assets<StandardMaterial>>()
            .get(&mat_handle)
            .expect("material exists");
        assert!(bound_mat.base_color_texture.is_some());
        assert!(bound_mat.occlusion_texture.is_some());
        assert!(bound_mat.metallic_roughness_texture.is_some());
        assert_eq!(
            bound_mat.normal_map_texture,
            Some(fallback_normal),
            "corrupt normal KTX2 must safely preserve fallback embedded texture"
        );

        let _ = std::fs::remove_dir_all(&scratch);
    }

    #[test]
    fn resolves_native_portable_and_missing_pbr_and_glb_with_magic_validation() {
        let scratch =
            std::env::temp_dir().join(format!("jianghu_test_pbr_resolve_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&scratch);
        let pbr_dir = scratch.join("pbr");
        let portable_dir = pbr_dir.join("portable");
        let portable_props = portable_dir.join("props");
        std::fs::create_dir_all(&portable_props).expect("create scratch portable dirs");

        // 1. Clean missing path resolves to Missing (never triggers AssetLoadError)
        assert_eq!(
            resolve_pbr_asset_path(&scratch, "grass_ground-Diffuse.ktx2"),
            PbrDiskResolution::Missing
        );
        assert_eq!(
            resolve_pbr_asset_path(&scratch, "props/market-crates.glb"),
            PbrDiskResolution::Missing
        );

        // 2. Portable drop-in KTX2 and GLB resolve to PortableDropIn when valid
        std::fs::write(
            portable_dir.join("grass_ground-Diffuse.ktx2"),
            synthesize_ktx2_header(VK_FORMAT_BC7_SRGB_BLOCK, 512, 512, 10),
        )
        .expect("write portable ktx2");
        let mut valid_glb = [0u8; 24];
        valid_glb[..4].copy_from_slice(b"glTF");
        valid_glb[4..8].copy_from_slice(&2u32.to_le_bytes());
        valid_glb[8..12].copy_from_slice(&24u32.to_le_bytes());
        std::fs::write(portable_props.join("market-crates.glb"), valid_glb)
            .expect("write portable glb");

        assert_eq!(
            resolve_pbr_asset_path(&scratch, "grass_ground-Diffuse.ktx2"),
            PbrDiskResolution::PortableDropIn("pbr/portable/grass_ground-Diffuse.ktx2".to_owned())
        );
        assert_eq!(
            resolve_pbr_asset_path(&scratch, "props/market-crates.glb"),
            PbrDiskResolution::PortableDropIn("pbr/portable/props/market-crates.glb".to_owned())
        );

        // 3. Corrupt native file falls through to valid portable drop-in instead of failing load!
        std::fs::write(pbr_dir.join("grass_ground-Diffuse.ktx2"), b"corrupt_data")
            .expect("write corrupt native");
        assert_eq!(
            resolve_pbr_asset_path(&scratch, "grass_ground-Diffuse.ktx2"),
            PbrDiskResolution::PortableDropIn("pbr/portable/grass_ground-Diffuse.ktx2".to_owned())
        );

        // 4. Valid native file takes priority over portable
        std::fs::write(
            pbr_dir.join("grass_ground-Diffuse.ktx2"),
            synthesize_ktx2_header(VK_FORMAT_BC7_SRGB_BLOCK, 512, 512, 10),
        )
        .expect("write valid native ktx2");
        assert_eq!(
            resolve_pbr_asset_path(&scratch, "grass_ground-Diffuse.ktx2"),
            PbrDiskResolution::NativeDisk("pbr/grass_ground-Diffuse.ktx2".to_owned())
        );

        let _ = std::fs::remove_dir_all(&scratch);
    }
}
