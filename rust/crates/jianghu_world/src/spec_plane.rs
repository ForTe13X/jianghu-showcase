//! M104B — Report-70 Law 5 Zero-Recompile Spec-Plane Engine (`零重编译声明式镜头与天时规范引擎`).
//!
//! Operationalizes Report 70 Law 5 (*Zero-Recompile Spec Plane*) to close the `DUAL_VIEW_TOOLING`
//! gap (`Showcase camera rails, cuts & weather beats remain compiled in Rust showcase.rs instead of
//! <0.5 ms hot-reload Lisp/JSON specs`):
//!
//! - **Pure Deterministic Integer / Fixed-Point Schema**: Zero SceneTree/Bevy coupling, zero
//!   floating-point transcendental math, zero global RNG.
//! - **Zero-Dependency Strict Single-Pass JSON Parser**: Parses `SpecPlaneDoc` directly from UTF-8
//!   JSON bytes without external JSON crates, enforcing payload size, nesting depth, strict integer
//!   grammar, duplicate-key rejection, and unknown-field rejection in well under `0.5 ms`.
//! - **8-Rule Report-70 Law 5 Safety Blocklist Validator (`validate_spec_doc`)**:
//!   1. `schema_version == 1`, valid `doc_id`, and non-empty `presets` & `beats`.
//!   2. Unique strict `snake_case` `preset.id` values.
//!   3. Valid Northern Song region index `region_id <= 30` (`31` playable regions `0..=30`).
//!   4. Safe optics bounds: `240 <= fov_deg_x10 <= 850` (`24.0°..=85.0°`) and
//!      `6_000 <= iso_zoom_bps <= 18_000`.
//!   5. Safe elevation bounds: `-1_000 <= eye_mm[1] <= 120_000` (no underground void clipping or
//!      orbital exile) and non-degenerate `eye_mm != look_mm`.
//!   6. Valid `weather_id <= 4` and `time_of_day_bps <= 10_000`.
//!   7. Strictly monotonic, non-overlapping beat frame ranges (`start_frame <= end_frame`,
//!      `prev.end_frame < next.start_frame`, strictly increasing `beat_index`).
//!   8. Referential integrity (every beat's `preset_id` exists in `presets`,
//!      `anatomy_tab <= Some(4)`) plus zero banned execution / path-traversal tokens
//!      (`..`, `cmd`, `powershell`, `http://`, `https://`, `file://`, `C:\`, `D:\`, `C:/`, `D:/`).
//! - **Hot-Reload State Tracker (`SpecHotReloadCache`)**: Hashes raw spec bytes via 64-bit
//!   `FNV-1a`, skips re-parse when content is unchanged, reloads cleanly on valid edits, and
//!   preserves the last-known-good `SpecPlaneDoc` on malformed live edits (never panics).

use jianghu_core::StateHash;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, fmt};

/// Canonical schema version accepted by `validate_spec_doc`.
pub const SPEC_SCHEMA_VERSION: u16 = 1;
/// Maximum accepted raw JSON spec payload size (`256 KiB` sandbox guard).
pub const SPEC_MAX_BYTES: usize = 256 * 1024;
/// Maximum JSON container nesting depth allowed by the strict parser.
pub const SPEC_MAX_JSON_DEPTH: usize = 16;
/// Highest valid `WorldRegionId` index (`31` playable Song regions: `0..=30`).
pub const MAX_REGION_ID: u8 = 30;
/// Minimum vertical FOV in tenths of a degree (`24.0°`).
pub const MIN_FOV_DEG_X10: u16 = 240;
/// Maximum vertical FOV in tenths of a degree (`85.0°`).
pub const MAX_FOV_DEG_X10: u16 = 850;
/// Minimum orthographic isometric zoom in basis points (`0.60x`).
pub const MIN_ISO_ZOOM_BPS: u16 = 6_000;
/// Maximum orthographic isometric zoom in basis points (`1.80x`).
pub const MAX_ISO_ZOOM_BPS: u16 = 18_000;
/// Minimum camera eye elevation in millimeters (`-1.0 m`, prevents underground void clipping).
pub const MIN_EYE_Y_MM: i32 = -1_000;
/// Maximum camera eye elevation in millimeters (`+120.0 m`, prevents orbital exile).
pub const MAX_EYE_Y_MM: i32 = 120_000;
/// Maximum valid spec weather regime index (`0..=4`).
pub const MAX_WEATHER_ID: u8 = 4;
/// Maximum solar time-of-day in basis points (`0..=10_000`).
pub const MAX_TIME_OF_DAY_BPS: u16 = 10_000;
/// Maximum `[F12]` anatomy/telemetry tab index (`0..=4`; Tab 5 = `4`).
pub const MAX_ANATOMY_TAB: u8 = 4;
/// Report-70 Law 5 hot-reload parse+validate latency budget in microseconds (`0.500 ms`).
pub const SPEC_LATENCY_BUDGET_US: u64 = 500;

/// Lowercased banned execution, network, and path-traversal tokens rejected by Law 5 Rule 8.
pub const BANNED_SPEC_TOKENS: &[&str] = &[
    "..",
    "cmd",
    "powershell",
    "http://",
    "https://",
    "file://",
    "c:\\",
    "d:\\",
    "c:/",
    "d:/",
    "\0",
];

/// Dual camera view mode selectable declaratively from the zero-recompile spec plane.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum SpecViewMode {
    /// Default Project Zomboid-style orthographic isometric cutaway gameplay view.
    IsoPlay = 0,
    /// Free two-point perspective architectural inspection & showcase view (`[F10]`).
    ArchVizDev = 1,
}

impl SpecViewMode {
    /// Canonical JSON wire token for this view mode.
    #[inline]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::IsoPlay => "IsoPlay",
            Self::ArchVizDev => "ArchVizDev",
        }
    }

    /// Parses a strict canonical view-mode wire token.
    #[inline]
    pub fn from_str_strict(s: &str) -> Option<Self> {
        match s {
            "IsoPlay" => Some(Self::IsoPlay),
            "ArchVizDev" => Some(Self::ArchVizDev),
            _ => None,
        }
    }

    /// English-first display label.
    #[inline]
    pub const fn label_en(self) -> &'static str {
        match self {
            Self::IsoPlay => "ISO Play",
            Self::ArchVizDev => "ArchViz Dev",
        }
    }

    /// Auxiliary Chinese display label.
    #[inline]
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::IsoPlay => "等距实战",
            Self::ArchVizDev => "建筑运维",
        }
    }
}

/// Declarative camera, atmosphere, and framing preset in millimeter / basis-point units.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpecCameraPreset {
    pub id: String,
    pub title_en: String,
    pub title_zh: String,
    pub region_id: u8,
    pub view_mode: SpecViewMode,
    pub eye_mm: [i32; 3],
    pub look_mm: [i32; 3],
    pub fov_deg_x10: u16,
    pub iso_zoom_bps: u16,
    pub weather_id: u8,
    pub time_of_day_bps: u16,
    pub cinemascope: bool,
}

/// Declarative showcase timeline beat referencing a validated `SpecCameraPreset`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpecShowcaseBeat {
    pub beat_index: u16,
    pub start_frame: u32,
    pub end_frame: u32,
    pub preset_id: String,
    pub caption_en: String,
    pub caption_zh: String,
    pub open_options_drawer: bool,
    pub open_world_map: bool,
    pub anatomy_tab: Option<u8>,
}

/// Root hot-reloadable spec-plane document uniting camera presets and showcase timeline beats.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpecPlaneDoc {
    pub schema_version: u16,
    pub doc_id: String,
    pub presets: Vec<SpecCameraPreset>,
    pub beats: Vec<SpecShowcaseBeat>,
}

impl SpecPlaneDoc {
    /// Looks up a camera preset by its exact `snake_case` identifier.
    pub fn preset_by_id(&self, id: &str) -> Option<&SpecCameraPreset> {
        self.presets.iter().find(|p| p.id == id)
    }

    /// Resolves the active showcase beat covering `frame` (`start_frame <= frame <= end_frame`).
    pub fn beat_at_frame(&self, frame: u32) -> Option<&SpecShowcaseBeat> {
        self.beats
            .iter()
            .find(|b| frame >= b.start_frame && frame <= b.end_frame)
    }

    /// Computes the canonical deterministic BLAKE3 `StateHash` over every field of the document.
    pub fn state_hash(&self) -> StateHash {
        let mut h = StateHash::builder();
        h.bytes(b"jianghu.spec_plane.doc.v1");
        h.u32(u32::from(self.schema_version));
        hash_str(&mut h, &self.doc_id);
        h.u32(self.presets.len() as u32);
        for p in &self.presets {
            hash_str(&mut h, &p.id);
            hash_str(&mut h, &p.title_en);
            hash_str(&mut h, &p.title_zh);
            h.u8(p.region_id);
            h.u8(p.view_mode as u8);
            for coord in p.eye_mm {
                h.i32(coord);
            }
            for coord in p.look_mm {
                h.i32(coord);
            }
            h.u32(u32::from(p.fov_deg_x10));
            h.u32(u32::from(p.iso_zoom_bps));
            h.u8(p.weather_id);
            h.u32(u32::from(p.time_of_day_bps));
            h.u8(u8::from(p.cinemascope));
        }
        h.u32(self.beats.len() as u32);
        for b in &self.beats {
            h.u32(u32::from(b.beat_index));
            h.u32(b.start_frame);
            h.u32(b.end_frame);
            hash_str(&mut h, &b.preset_id);
            hash_str(&mut h, &b.caption_en);
            hash_str(&mut h, &b.caption_zh);
            h.u8(u8::from(b.open_options_drawer));
            h.u8(u8::from(b.open_world_map));
            match b.anatomy_tab {
                Some(tab) => {
                    h.u8(1);
                    h.u8(tab);
                }
                None => {
                    h.u8(0);
                }
            }
        }
        h.finish()
    }

    /// Serializes this document to deterministic canonical pretty-printed JSON (LF line endings).
    pub fn to_canonical_json(&self) -> String {
        let mut out = String::with_capacity(2048);
        out.push_str("{\n");
        out.push_str(&format!("  \"schema_version\": {},\n", self.schema_version));
        out.push_str("  \"doc_id\": ");
        write_json_escaped_str(&mut out, &self.doc_id);
        out.push_str(",\n  \"presets\": [\n");
        for (idx, p) in self.presets.iter().enumerate() {
            out.push_str("    {\n");
            out.push_str("      \"id\": ");
            write_json_escaped_str(&mut out, &p.id);
            out.push_str(",\n      \"title_en\": ");
            write_json_escaped_str(&mut out, &p.title_en);
            out.push_str(",\n      \"title_zh\": ");
            write_json_escaped_str(&mut out, &p.title_zh);
            out.push_str(&format!(",\n      \"region_id\": {},\n", p.region_id));
            out.push_str(&format!(
                "      \"view_mode\": \"{}\",\n",
                p.view_mode.as_str()
            ));
            out.push_str(&format!(
                "      \"eye_mm\": [{}, {}, {}],\n",
                p.eye_mm[0], p.eye_mm[1], p.eye_mm[2]
            ));
            out.push_str(&format!(
                "      \"look_mm\": [{}, {}, {}],\n",
                p.look_mm[0], p.look_mm[1], p.look_mm[2]
            ));
            out.push_str(&format!("      \"fov_deg_x10\": {},\n", p.fov_deg_x10));
            out.push_str(&format!("      \"iso_zoom_bps\": {},\n", p.iso_zoom_bps));
            out.push_str(&format!("      \"weather_id\": {},\n", p.weather_id));
            out.push_str(&format!(
                "      \"time_of_day_bps\": {},\n",
                p.time_of_day_bps
            ));
            out.push_str(&format!("      \"cinemascope\": {}\n", p.cinemascope));
            if idx + 1 < self.presets.len() {
                out.push_str("    },\n");
            } else {
                out.push_str("    }\n");
            }
        }
        out.push_str("  ],\n  \"beats\": [\n");
        for (idx, b) in self.beats.iter().enumerate() {
            out.push_str("    {\n");
            out.push_str(&format!("      \"beat_index\": {},\n", b.beat_index));
            out.push_str(&format!("      \"start_frame\": {},\n", b.start_frame));
            out.push_str(&format!("      \"end_frame\": {},\n", b.end_frame));
            out.push_str("      \"preset_id\": ");
            write_json_escaped_str(&mut out, &b.preset_id);
            out.push_str(",\n      \"caption_en\": ");
            write_json_escaped_str(&mut out, &b.caption_en);
            out.push_str(",\n      \"caption_zh\": ");
            write_json_escaped_str(&mut out, &b.caption_zh);
            out.push_str(&format!(
                ",\n      \"open_options_drawer\": {},\n",
                b.open_options_drawer
            ));
            out.push_str(&format!(
                "      \"open_world_map\": {},\n",
                b.open_world_map
            ));
            match b.anatomy_tab {
                Some(tab) => out.push_str(&format!("      \"anatomy_tab\": {tab}\n")),
                None => out.push_str("      \"anatomy_tab\": null\n"),
            }
            if idx + 1 < self.beats.len() {
                out.push_str("    },\n");
            } else {
                out.push_str("    }\n");
            }
        }
        out.push_str("  ]\n}\n");
        out
    }
}

#[inline]
fn hash_str(h: &mut jianghu_core::StateHasher, s: &str) {
    h.u32(s.len() as u32);
    h.bytes(s.as_bytes());
}

fn write_json_escaped_str(out: &mut String, s: &str) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Deterministic 64-bit FNV-1a content hash used by `SpecHotReloadCache`.
#[inline]
pub fn fnv1a_64(bytes: &[u8]) -> u64 {
    const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
    const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut hash = FNV_OFFSET_BASIS;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

/// Canonical identifier for each of the 8 Report-70 Law 5 Safety Blocklist Rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SpecRuleId {
    Rule1SchemaAndNonEmpty = 1,
    Rule2UniqueSnakeCaseId = 2,
    Rule3ValidSongRegion = 3,
    Rule4OpticsBounds = 4,
    Rule5ElevationAndNonDegenerate = 5,
    Rule6WeatherAndTimeBounds = 6,
    Rule7MonotonicNonOverlappingBeats = 7,
    Rule8ReferentialIntegrityAndBlocklist = 8,
}

impl SpecRuleId {
    /// All 8 Report-70 Law 5 safety rules in canonical order.
    pub const ALL: [Self; 8] = [
        Self::Rule1SchemaAndNonEmpty,
        Self::Rule2UniqueSnakeCaseId,
        Self::Rule3ValidSongRegion,
        Self::Rule4OpticsBounds,
        Self::Rule5ElevationAndNonDegenerate,
        Self::Rule6WeatherAndTimeBounds,
        Self::Rule7MonotonicNonOverlappingBeats,
        Self::Rule8ReferentialIntegrityAndBlocklist,
    ];

    /// Numeric rule index (`1..=8`).
    #[inline]
    pub const fn number(self) -> u8 {
        self as u8
    }

    /// Stable machine-readable rule code.
    #[inline]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Rule1SchemaAndNonEmpty => "LAW5_R1_SCHEMA_NON_EMPTY",
            Self::Rule2UniqueSnakeCaseId => "LAW5_R2_UNIQUE_SNAKE_ID",
            Self::Rule3ValidSongRegion => "LAW5_R3_SONG_REGION_0_30",
            Self::Rule4OpticsBounds => "LAW5_R4_OPTICS_BOUNDS",
            Self::Rule5ElevationAndNonDegenerate => "LAW5_R5_ELEVATION_NON_DEGEN",
            Self::Rule6WeatherAndTimeBounds => "LAW5_R6_WEATHER_SOLAR_BOUNDS",
            Self::Rule7MonotonicNonOverlappingBeats => "LAW5_R7_MONOTONIC_BEATS",
            Self::Rule8ReferentialIntegrityAndBlocklist => "LAW5_R8_INTEGRITY_BLOCKLIST",
        }
    }

    /// English-first human title.
    #[inline]
    pub const fn title_en(self) -> &'static str {
        match self {
            Self::Rule1SchemaAndNonEmpty => "Schema v1 & Non-Empty Presets/Beats",
            Self::Rule2UniqueSnakeCaseId => "Unique Strict snake_case Preset IDs",
            Self::Rule3ValidSongRegion => "Valid Song Region Bounds (0..=30)",
            Self::Rule4OpticsBounds => "Safe Optics Bounds (FOV 24..=85 deg, ISO 0.6..=1.8x)",
            Self::Rule5ElevationAndNonDegenerate => {
                "Safe Elevation (-1..=120 m) & Non-Degenerate Ray"
            }
            Self::Rule6WeatherAndTimeBounds => "Valid Weather (0..=4) & Solar Time (0..=10000 bps)",
            Self::Rule7MonotonicNonOverlappingBeats => "Strictly Monotonic Non-Overlapping Beats",
            Self::Rule8ReferentialIntegrityAndBlocklist => {
                "Referential Integrity, Anatomy Tab <= 4 & Zero Banned Tokens"
            }
        }
    }

    /// Auxiliary Chinese title.
    #[inline]
    pub const fn title_zh(self) -> &'static str {
        match self {
            Self::Rule1SchemaAndNonEmpty => "架构版本1且预设与分镜非空",
            Self::Rule2UniqueSnakeCaseId => "预设ID唯一且符合蛇形命名",
            Self::Rule3ValidSongRegion => "大宋31域合法范围(0..=30)",
            Self::Rule4OpticsBounds => "镜头光学安全边界(视场与等距缩放)",
            Self::Rule5ElevationAndNonDegenerate => "机位高程防穿地飞天与非退化视线",
            Self::Rule6WeatherAndTimeBounds => "天时(0..=4)与日晷时刻(0..=10000)合法",
            Self::Rule7MonotonicNonOverlappingBeats => "分镜帧区间严格单调无重叠",
            Self::Rule8ReferentialIntegrityAndBlocklist => "引用完整、面板页<=4且零高危词",
        }
    }
}

/// Structured safety-rule violation returned by `validate_spec_doc`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpecViolation {
    pub rule: SpecRuleId,
    pub field: String,
    pub message: String,
}

impl fmt::Display for SpecViolation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}: {}", self.rule.code(), self.field, self.message)
    }
}

/// Parse or safety-validation failure returned by the spec-plane loader.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpecError {
    OversizedPayload { len: usize, max: usize },
    InvalidUtf8 { byte_offset: usize },
    JsonSyntax { offset: usize, message: String },
    ValidationFailed(Vec<SpecViolation>),
}

impl SpecError {
    /// Returns true if this error is a validation rejection containing `rule`.
    pub fn contains_rule(&self, rule: SpecRuleId) -> bool {
        match self {
            Self::ValidationFailed(vs) => vs.iter().any(|v| v.rule == rule),
            _ => false,
        }
    }
}

impl fmt::Display for SpecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OversizedPayload { len, max } => {
                write!(f, "spec payload {len} bytes exceeds {max}-byte sandbox cap")
            }
            Self::InvalidUtf8 { byte_offset } => {
                write!(f, "spec payload is not valid UTF-8 at byte {byte_offset}")
            }
            Self::JsonSyntax { offset, message } => {
                write!(f, "JSON syntax error at byte {offset}: {message}")
            }
            Self::ValidationFailed(vs) => {
                write!(f, "spec validation failed with {} violation(s)", vs.len())?;
                if let Some(first) = vs.first() {
                    write!(f, ": {first}")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for SpecError {}

/// Checks strict ASCII `snake_case` format (`[a-z][a-z0-9_]*`, no trailing `_`, no `__`).
pub fn is_valid_snake_case(s: &str) -> bool {
    let bytes = s.as_bytes();
    if bytes.is_empty() || !bytes[0].is_ascii_lowercase() || *bytes.last().unwrap_or(&0) == b'_' {
        return false;
    }
    let mut prev_underscore = false;
    for &b in bytes {
        let ok = b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_';
        if !ok {
            return false;
        }
        if b == b'_' {
            if prev_underscore {
                return false;
            }
            prev_underscore = true;
        } else {
            prev_underscore = false;
        }
    }
    true
}

/// Scans `s` case-insensitively for Report-70 Law 5 banned execution/path-traversal tokens.
pub fn find_banned_token(s: &str) -> Option<&'static str> {
    let lower = s.to_ascii_lowercase();
    BANNED_SPEC_TOKENS
        .iter()
        .copied()
        .find(|&tok| lower.contains(tok))
}

/// Validates a parsed `SpecPlaneDoc` against all 8 Report-70 Law 5 Safety Blocklist rules.
///
/// Collects all violations across all 8 rules deterministically so callers and negative-control
/// audits observe every triggered gate without short-circuit masking.
pub fn validate_spec_doc(doc: &SpecPlaneDoc) -> Result<(), Vec<SpecViolation>> {
    let mut violations = Vec::new();

    // Rule 1: Valid schema_version == 1 & non-empty presets/beats.
    if doc.schema_version != SPEC_SCHEMA_VERSION {
        violations.push(SpecViolation {
            rule: SpecRuleId::Rule1SchemaAndNonEmpty,
            field: "schema_version".to_owned(),
            message: format!(
                "expected schema_version == {SPEC_SCHEMA_VERSION}, got {}",
                doc.schema_version
            ),
        });
    }
    if doc.doc_id.is_empty() {
        violations.push(SpecViolation {
            rule: SpecRuleId::Rule1SchemaAndNonEmpty,
            field: "doc_id".to_owned(),
            message: "doc_id must be non-empty".to_owned(),
        });
    }
    if doc.presets.is_empty() {
        violations.push(SpecViolation {
            rule: SpecRuleId::Rule1SchemaAndNonEmpty,
            field: "presets".to_owned(),
            message: "presets list must be non-empty".to_owned(),
        });
    }
    if doc.beats.is_empty() {
        violations.push(SpecViolation {
            rule: SpecRuleId::Rule1SchemaAndNonEmpty,
            field: "beats".to_owned(),
            message: "beats list must be non-empty".to_owned(),
        });
    }

    // Rule 2: doc_id and every preset.id must be strict snake_case, and preset.id must be unique.
    if !doc.doc_id.is_empty() && !is_valid_snake_case(&doc.doc_id) {
        violations.push(SpecViolation {
            rule: SpecRuleId::Rule2UniqueSnakeCaseId,
            field: "doc_id".to_owned(),
            message: format!("doc_id '{}' is not valid ASCII snake_case", doc.doc_id),
        });
    }
    if let Some(tok) = find_banned_token(&doc.doc_id) {
        violations.push(SpecViolation {
            rule: SpecRuleId::Rule8ReferentialIntegrityAndBlocklist,
            field: "doc_id".to_owned(),
            message: format!("forbidden token '{tok}' detected in doc_id"),
        });
    }

    let mut seen_presets: HashSet<&str> = HashSet::with_capacity(doc.presets.len());
    for (idx, preset) in doc.presets.iter().enumerate() {
        let prefix = format!("presets[{idx}]");

        // Rule 2: unique snake_case preset.id
        if !is_valid_snake_case(&preset.id) {
            violations.push(SpecViolation {
                rule: SpecRuleId::Rule2UniqueSnakeCaseId,
                field: format!("{prefix}.id"),
                message: format!("preset id '{}' is not valid ASCII snake_case", preset.id),
            });
        }
        if !seen_presets.insert(preset.id.as_str()) {
            violations.push(SpecViolation {
                rule: SpecRuleId::Rule2UniqueSnakeCaseId,
                field: format!("{prefix}.id"),
                message: format!("duplicate preset id '{}'", preset.id),
            });
        }

        // Rule 3: valid Song region_id <= 30 (31 playable regions)
        if preset.region_id > MAX_REGION_ID {
            violations.push(SpecViolation {
                rule: SpecRuleId::Rule3ValidSongRegion,
                field: format!("{prefix}.region_id"),
                message: format!(
                    "region_id {} exceeds max valid Song region {MAX_REGION_ID}",
                    preset.region_id
                ),
            });
        }

        // Rule 4: safe optics bounds (FOV 24.0..=85.0 deg, ISO zoom 6000..=18000 bps)
        if !(MIN_FOV_DEG_X10..=MAX_FOV_DEG_X10).contains(&preset.fov_deg_x10) {
            violations.push(SpecViolation {
                rule: SpecRuleId::Rule4OpticsBounds,
                field: format!("{prefix}.fov_deg_x10"),
                message: format!(
                    "fov_deg_x10 {} outside safe optics range [{MIN_FOV_DEG_X10}..={MAX_FOV_DEG_X10}]",
                    preset.fov_deg_x10
                ),
            });
        }
        if !(MIN_ISO_ZOOM_BPS..=MAX_ISO_ZOOM_BPS).contains(&preset.iso_zoom_bps) {
            violations.push(SpecViolation {
                rule: SpecRuleId::Rule4OpticsBounds,
                field: format!("{prefix}.iso_zoom_bps"),
                message: format!(
                    "iso_zoom_bps {} outside safe zoom range [{MIN_ISO_ZOOM_BPS}..={MAX_ISO_ZOOM_BPS}]",
                    preset.iso_zoom_bps
                ),
            });
        }

        // Rule 5: safe elevation bounds (-1_000..=120_000 mm) & non-degenerate eye_mm != look_mm
        if !(MIN_EYE_Y_MM..=MAX_EYE_Y_MM).contains(&preset.eye_mm[1]) {
            violations.push(SpecViolation {
                rule: SpecRuleId::Rule5ElevationAndNonDegenerate,
                field: format!("{prefix}.eye_mm[1]"),
                message: format!(
                    "eye_mm[1]={} mm outside safe elevation [{MIN_EYE_Y_MM}..={MAX_EYE_Y_MM}] mm",
                    preset.eye_mm[1]
                ),
            });
        }
        if preset.eye_mm == preset.look_mm {
            violations.push(SpecViolation {
                rule: SpecRuleId::Rule5ElevationAndNonDegenerate,
                field: format!("{prefix}.look_mm"),
                message: "degenerate camera ray: eye_mm == look_mm".to_owned(),
            });
        }

        // Rule 6: valid weather_id <= 4 & time_of_day_bps <= 10_000
        if preset.weather_id > MAX_WEATHER_ID {
            violations.push(SpecViolation {
                rule: SpecRuleId::Rule6WeatherAndTimeBounds,
                field: format!("{prefix}.weather_id"),
                message: format!(
                    "weather_id {} exceeds max valid weather {MAX_WEATHER_ID}",
                    preset.weather_id
                ),
            });
        }
        if preset.time_of_day_bps > MAX_TIME_OF_DAY_BPS {
            violations.push(SpecViolation {
                rule: SpecRuleId::Rule6WeatherAndTimeBounds,
                field: format!("{prefix}.time_of_day_bps"),
                message: format!(
                    "time_of_day_bps {} exceeds {MAX_TIME_OF_DAY_BPS}",
                    preset.time_of_day_bps
                ),
            });
        }

        // Rule 8 (string token blocklist on preset text fields)
        for (fname, val) in [
            ("id", preset.id.as_str()),
            ("title_en", preset.title_en.as_str()),
            ("title_zh", preset.title_zh.as_str()),
        ] {
            if let Some(tok) = find_banned_token(val) {
                violations.push(SpecViolation {
                    rule: SpecRuleId::Rule8ReferentialIntegrityAndBlocklist,
                    field: format!("{prefix}.{fname}"),
                    message: format!("forbidden token '{tok}' detected in {fname}"),
                });
            }
        }
    }

    // Rule 7 & Rule 8 across showcase beats
    for (idx, beat) in doc.beats.iter().enumerate() {
        let prefix = format!("beats[{idx}]");

        if beat.start_frame > beat.end_frame {
            violations.push(SpecViolation {
                rule: SpecRuleId::Rule7MonotonicNonOverlappingBeats,
                field: format!("{prefix}.start_frame"),
                message: format!(
                    "inverted beat range: start_frame {} > end_frame {}",
                    beat.start_frame, beat.end_frame
                ),
            });
        }
        if idx > 0 {
            let prev = &doc.beats[idx - 1];
            if prev.end_frame >= beat.start_frame {
                violations.push(SpecViolation {
                    rule: SpecRuleId::Rule7MonotonicNonOverlappingBeats,
                    field: format!("{prefix}.start_frame"),
                    message: format!(
                        "non-monotonic or overlapping beat: prev.end_frame={} >= start_frame={}",
                        prev.end_frame, beat.start_frame
                    ),
                });
            }
            if prev.beat_index >= beat.beat_index {
                violations.push(SpecViolation {
                    rule: SpecRuleId::Rule7MonotonicNonOverlappingBeats,
                    field: format!("{prefix}.beat_index"),
                    message: format!(
                        "beat_index not strictly increasing: prev={} >= current={}",
                        prev.beat_index, beat.beat_index
                    ),
                });
            }
        }

        // Rule 8: referential integrity, anatomy_tab <= Some(4), and zero banned tokens
        if !seen_presets.contains(beat.preset_id.as_str()) {
            violations.push(SpecViolation {
                rule: SpecRuleId::Rule8ReferentialIntegrityAndBlocklist,
                field: format!("{prefix}.preset_id"),
                message: format!(
                    "dangling preset_id '{}' not found in doc.presets",
                    beat.preset_id
                ),
            });
        }
        if let Some(tab) = beat.anatomy_tab
            && tab > MAX_ANATOMY_TAB
        {
            violations.push(SpecViolation {
                rule: SpecRuleId::Rule8ReferentialIntegrityAndBlocklist,
                field: format!("{prefix}.anatomy_tab"),
                message: format!("anatomy_tab {tab} exceeds max valid tab {MAX_ANATOMY_TAB}"),
            });
        }
        for (fname, val) in [
            ("preset_id", beat.preset_id.as_str()),
            ("caption_en", beat.caption_en.as_str()),
            ("caption_zh", beat.caption_zh.as_str()),
        ] {
            if let Some(tok) = find_banned_token(val) {
                violations.push(SpecViolation {
                    rule: SpecRuleId::Rule8ReferentialIntegrityAndBlocklist,
                    field: format!("{prefix}.{fname}"),
                    message: format!("forbidden token '{tok}' detected in {fname}"),
                });
            }
        }
    }

    if violations.is_empty() {
        Ok(())
    } else {
        Err(violations)
    }
}

/// Parses a `SpecPlaneDoc` from strict UTF-8 JSON text without external parser dependencies.
pub fn parse_spec_doc_str(src: &str) -> Result<SpecPlaneDoc, SpecError> {
    if src.len() > SPEC_MAX_BYTES {
        return Err(SpecError::OversizedPayload {
            len: src.len(),
            max: SPEC_MAX_BYTES,
        });
    }
    let mut parser = StrictJsonScanner::new(src);
    let doc = parser.parse_doc(0)?;
    parser.skip_ws();
    if !parser.is_eof() {
        return Err(parser.err("unexpected trailing content after root JSON object"));
    }
    Ok(doc)
}

/// Parses a `SpecPlaneDoc` from raw UTF-8 JSON bytes.
pub fn parse_spec_doc_bytes(bytes: &[u8]) -> Result<SpecPlaneDoc, SpecError> {
    if bytes.len() > SPEC_MAX_BYTES {
        return Err(SpecError::OversizedPayload {
            len: bytes.len(),
            max: SPEC_MAX_BYTES,
        });
    }
    let src = std::str::from_utf8(bytes).map_err(|e| SpecError::InvalidUtf8 {
        byte_offset: e.valid_up_to(),
    })?;
    parse_spec_doc_str(src)
}

/// Parses AND validates a `SpecPlaneDoc` from raw JSON bytes against all 8 Law 5 safety rules.
pub fn load_and_validate_spec_bytes(bytes: &[u8]) -> Result<SpecPlaneDoc, SpecError> {
    let doc = parse_spec_doc_bytes(bytes)?;
    validate_spec_doc(&doc).map_err(SpecError::ValidationFailed)?;
    Ok(doc)
}

/// Parses AND validates a `SpecPlaneDoc` from a JSON string slice against all 8 Law 5 safety rules.
pub fn load_and_validate_spec_str(src: &str) -> Result<SpecPlaneDoc, SpecError> {
    load_and_validate_spec_bytes(src.as_bytes())
}

// ================================================================================================
// Hot-Reload State Tracker (FNV-1a 64-bit Change Detection + Last-Known-Good Fallback)
// ================================================================================================

/// Outcome reported by `SpecHotReloadCache::reload_from_bytes`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpecReloadOutcome {
    /// Initial valid load or live edit with a new content hash that passed all 8 Law 5 rules.
    Reloaded {
        content_hash_fnv64: u64,
        state_hash: StateHash,
        generation: u64,
    },
    /// Raw bytes matched the cached FNV-1a 64-bit hash; skipped redundant parse/validation.
    Unchanged {
        content_hash_fnv64: u64,
        state_hash: StateHash,
        generation: u64,
    },
    /// Malformed or unsafe live edit rejected; runtime safely retained last-known-good spec.
    KeptLastKnownGood {
        rejected_hash_fnv64: u64,
        active_hash_fnv64: u64,
        active_state_hash: StateHash,
        generation: u64,
        error: SpecError,
    },
    /// Cold load failed before any valid spec existed in the cache.
    FailedWithoutFallback {
        rejected_hash_fnv64: u64,
        error: SpecError,
    },
}

/// Deterministic zero-crash hot-reload cache backed by FNV-1a 64-bit byte hashing.
#[derive(Clone, Debug, Default)]
pub struct SpecHotReloadCache {
    active_doc: Option<SpecPlaneDoc>,
    active_content_hash_fnv64: Option<u64>,
    active_state_hash: Option<StateHash>,
    last_rejected_hash_fnv64: Option<u64>,
    generation: u64,
    reload_count: u64,
    unchanged_hit_count: u64,
    rejected_fallback_count: u64,
}

impl SpecHotReloadCache {
    /// Creates an empty hot-reload cache awaiting its first valid spec.
    pub fn new() -> Self {
        Self::default()
    }

    /// Evaluates raw spec bytes: skips parse if FNV-1a hash is unchanged, applies valid updates,
    /// and rolls back cleanly to last-known-good on malformed/unsafe live edits.
    pub fn reload_from_bytes(&mut self, bytes: &[u8]) -> SpecReloadOutcome {
        let incoming_hash = fnv1a_64(bytes);
        if self.active_content_hash_fnv64 == Some(incoming_hash)
            && let Some(active_state_hash) = self.active_state_hash
        {
            self.unchanged_hit_count += 1;
            return SpecReloadOutcome::Unchanged {
                content_hash_fnv64: incoming_hash,
                state_hash: active_state_hash,
                generation: self.generation,
            };
        }

        match load_and_validate_spec_bytes(bytes) {
            Ok(doc) => {
                let state_hash = doc.state_hash();
                self.generation += 1;
                self.reload_count += 1;
                self.active_doc = Some(doc);
                self.active_content_hash_fnv64 = Some(incoming_hash);
                self.active_state_hash = Some(state_hash);
                self.last_rejected_hash_fnv64 = None;
                SpecReloadOutcome::Reloaded {
                    content_hash_fnv64: incoming_hash,
                    state_hash,
                    generation: self.generation,
                }
            }
            Err(error) => {
                self.last_rejected_hash_fnv64 = Some(incoming_hash);
                if let (Some(active_hash_fnv64), Some(active_state_hash)) =
                    (self.active_content_hash_fnv64, self.active_state_hash)
                {
                    self.rejected_fallback_count += 1;
                    SpecReloadOutcome::KeptLastKnownGood {
                        rejected_hash_fnv64: incoming_hash,
                        active_hash_fnv64,
                        active_state_hash,
                        generation: self.generation,
                        error,
                    }
                } else {
                    SpecReloadOutcome::FailedWithoutFallback {
                        rejected_hash_fnv64: incoming_hash,
                        error,
                    }
                }
            }
        }
    }

    /// Convenience wrapper over `reload_from_bytes` for UTF-8 strings.
    #[inline]
    pub fn reload_from_str(&mut self, src: &str) -> SpecReloadOutcome {
        self.reload_from_bytes(src.as_bytes())
    }

    /// Currently active validated `SpecPlaneDoc`, if any.
    #[inline]
    pub fn active_doc(&self) -> Option<&SpecPlaneDoc> {
        self.active_doc.as_ref()
    }

    /// 64-bit FNV-1a hash of the currently active valid raw spec bytes.
    #[inline]
    pub fn active_content_hash_fnv64(&self) -> Option<u64> {
        self.active_content_hash_fnv64
    }

    /// Canonical BLAKE3 `StateHash` of the currently active validated `SpecPlaneDoc`.
    #[inline]
    pub fn active_state_hash(&self) -> Option<StateHash> {
        self.active_state_hash
    }

    /// 64-bit FNV-1a hash of the most recently rejected payload (cleared on next clean reload).
    #[inline]
    pub fn last_rejected_hash_fnv64(&self) -> Option<u64> {
        self.last_rejected_hash_fnv64
    }

    /// Monotonic generation counter incremented only on clean validated reloads.
    #[inline]
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Total clean validated reloads performed.
    #[inline]
    pub fn reload_count(&self) -> u64 {
        self.reload_count
    }

    /// Total unchanged FNV-1a hash short-circuit hits.
    #[inline]
    pub fn unchanged_hit_count(&self) -> u64 {
        self.unchanged_hit_count
    }

    /// Total rejected live edits safely absorbed via last-known-good fallback.
    #[inline]
    pub fn rejected_fallback_count(&self) -> u64 {
        self.rejected_fallback_count
    }
}

// ================================================================================================
// Deterministic Law-5 Blocklist & Anti-Tautology Negative-Control Audit Suite
// ================================================================================================

/// Verification result for one Report-70 Law 5 safety blocklist rule (`Rule 1..=8`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpecBlocklistProbeResult {
    pub rule: SpecRuleId,
    pub probe_en: &'static str,
    pub rejected: bool,
    pub matched_expected_rule: bool,
    pub violation_count: usize,
}

/// Summary of the 4 mandatory anti-tautology negative controls + 8/8 blocklist rule probes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpecNegControlSummary {
    pub blocklist_probes: Vec<SpecBlocklistProbeResult>,
    pub blocklist_rules_verified: usize,
    pub neg_a_fov_140_rejected: bool,
    pub neg_b_underground_rejected: bool,
    pub neg_b_degenerate_ray_rejected: bool,
    pub neg_c_overlap_beat_rejected: bool,
    pub neg_c_dangling_preset_rejected: bool,
    pub neg_d_windows_drive_rejected: bool,
    pub neg_d_powershell_rejected: bool,
    pub neg_d_path_traversal_rejected: bool,
    pub neg_d_hot_reload_fallback_preserved: bool,
    pub neg_controls_passed: usize,
    pub all_passed: bool,
    pub probe_hash: StateHash,
}

/// Runs all 8 Law 5 safety blocklist probes AND all 4 mandatory anti-tautology negative controls
/// against a real validated spec document & raw byte payload.
pub fn run_spec_plane_negative_controls(
    baseline_doc: &SpecPlaneDoc,
    baseline_raw: &[u8],
) -> SpecNegControlSummary {
    // 8/8 individual Law 5 rule probes derived from the real baseline spec.
    let mut probes = Vec::with_capacity(8);

    // Rule 1: invalid schema_version
    let mut d1 = baseline_doc.clone();
    d1.schema_version = 99;
    probes.push(eval_rule_probe(
        SpecRuleId::Rule1SchemaAndNonEmpty,
        "schema_version mutated to 99",
        &d1,
    ));

    // Rule 2: duplicate preset id
    let mut d2 = baseline_doc.clone();
    if d2.presets.len() >= 2 {
        d2.presets[1].id = d2.presets[0].id.clone();
    } else if let Some(first) = d2.presets.first_mut() {
        first.id = "BadCamelCaseId".to_owned();
    }
    probes.push(eval_rule_probe(
        SpecRuleId::Rule2UniqueSnakeCaseId,
        "duplicate preset.id injected",
        &d2,
    ));

    // Rule 3: out-of-range Song region_id (31 > 30)
    let mut d3 = baseline_doc.clone();
    if let Some(first) = d3.presets.first_mut() {
        first.region_id = MAX_REGION_ID + 1;
    }
    probes.push(eval_rule_probe(
        SpecRuleId::Rule3ValidSongRegion,
        "region_id mutated to 31 (> 30)",
        &d3,
    ));

    // Rule 4: out-of-bounds FOV 140.0 deg (1400 > 850) — also Mandatory Negative Control (a)
    let mut d4 = baseline_doc.clone();
    if let Some(first) = d4.presets.first_mut() {
        first.fov_deg_x10 = 1_400;
    }
    let p4 = eval_rule_probe(
        SpecRuleId::Rule4OpticsBounds,
        "fov_deg_x10 mutated to 1400 (140.0 deg)",
        &d4,
    );
    let neg_a_fov_140_rejected = p4.rejected && p4.matched_expected_rule;
    probes.push(p4);

    // Rule 5: underground void eye_y = -5.0 m (-5000 mm) AND degenerate eye == look — Control (b)
    let mut d5_void = baseline_doc.clone();
    if let Some(first) = d5_void.presets.first_mut() {
        first.eye_mm[1] = -5_000;
    }
    let p5 = eval_rule_probe(
        SpecRuleId::Rule5ElevationAndNonDegenerate,
        "eye_mm[1] mutated to -5000 mm (-5.0 m underground void)",
        &d5_void,
    );
    let neg_b_underground_rejected = p5.rejected && p5.matched_expected_rule;
    probes.push(p5);

    let mut d5_degen = baseline_doc.clone();
    if let Some(first) = d5_degen.presets.first_mut() {
        first.look_mm = first.eye_mm;
    }
    let p5_degen = eval_rule_probe(
        SpecRuleId::Rule5ElevationAndNonDegenerate,
        "look_mm mutated equal to eye_mm",
        &d5_degen,
    );
    let neg_b_degenerate_ray_rejected = p5_degen.rejected && p5_degen.matched_expected_rule;

    // Rule 6: invalid weather_id = 7 (> 4) & time_of_day_bps = 12_500 (> 10_000)
    let mut d6 = baseline_doc.clone();
    if let Some(first) = d6.presets.first_mut() {
        first.weather_id = 7;
        first.time_of_day_bps = 12_500;
    }
    probes.push(eval_rule_probe(
        SpecRuleId::Rule6WeatherAndTimeBounds,
        "weather_id=7 & time_of_day_bps=12500",
        &d6,
    ));

    // Rule 7: overlapping beat frames — Control (c1)
    let mut d7 = baseline_doc.clone();
    if d7.beats.len() >= 2 {
        d7.beats[1].start_frame = d7.beats[0].end_frame;
    } else if let Some(first) = d7.beats.first_mut() {
        first.start_frame = first.end_frame.saturating_add(10);
    }
    let p7 = eval_rule_probe(
        SpecRuleId::Rule7MonotonicNonOverlappingBeats,
        "beats[1].start_frame overlapped onto beats[0].end_frame",
        &d7,
    );
    let neg_c_overlap_beat_rejected = p7.rejected && p7.matched_expected_rule;
    probes.push(p7);

    // Rule 8: dangling preset_id (Control c2) + banned tokens C:\, powershell, .. (Control d)
    let mut d8_dangling = baseline_doc.clone();
    if let Some(first) = d8_dangling.beats.first_mut() {
        first.preset_id = "nonexistent_ghost_preset".to_owned();
    }
    let p8_dangling = eval_rule_probe(
        SpecRuleId::Rule8ReferentialIntegrityAndBlocklist,
        "dangling preset_id + forbidden token check",
        &d8_dangling,
    );
    let neg_c_dangling_preset_rejected = p8_dangling.rejected && p8_dangling.matched_expected_rule;

    let mut d8_drive = baseline_doc.clone();
    if let Some(first) = d8_drive.beats.first_mut() {
        first.caption_en = "Load shader from C:\\Windows\\System32\\evil.dll".to_owned();
    }
    let p8_drive = eval_rule_probe(
        SpecRuleId::Rule8ReferentialIntegrityAndBlocklist,
        "forbidden Windows drive token C:\\ injected",
        &d8_drive,
    );
    let neg_d_windows_drive_rejected = p8_drive.rejected && p8_drive.matched_expected_rule;

    let mut d8_ps = baseline_doc.clone();
    if let Some(first) = d8_ps.presets.first_mut() {
        first.title_en = "Run PowerShell -Command Get-ChildItem".to_owned();
    }
    let p8_ps = eval_rule_probe(
        SpecRuleId::Rule8ReferentialIntegrityAndBlocklist,
        "forbidden shell token powershell injected",
        &d8_ps,
    );
    let neg_d_powershell_rejected = p8_ps.rejected && p8_ps.matched_expected_rule;

    let mut d8_trav = baseline_doc.clone();
    if let Some(first) = d8_trav.beats.first_mut() {
        first.caption_en = "Traverse ../../secret_spec.json".to_owned();
    }
    let p8_trav = eval_rule_probe(
        SpecRuleId::Rule8ReferentialIntegrityAndBlocklist,
        "forbidden path traversal token .. injected",
        &d8_trav,
    );
    let neg_d_path_traversal_rejected = p8_trav.rejected && p8_trav.matched_expected_rule;

    // Rule 8 summary probe combines all 4 sub-checks so Rule 8 passes iff every sub-check passes.
    let r8_all = neg_c_dangling_preset_rejected
        && neg_d_windows_drive_rejected
        && neg_d_powershell_rejected
        && neg_d_path_traversal_rejected;
    probes.push(SpecBlocklistProbeResult {
        rule: SpecRuleId::Rule8ReferentialIntegrityAndBlocklist,
        probe_en: "dangling preset_id + C:\\ + powershell + .. traversal",
        rejected: r8_all,
        matched_expected_rule: r8_all,
        violation_count: p8_dangling.violation_count
            + p8_drive.violation_count
            + p8_ps.violation_count
            + p8_trav.violation_count,
    });

    // Control (d) hot-reload fallback verification with corrupt live-edit bytes
    let mut cache = SpecHotReloadCache::new();
    let baseline_hash = baseline_doc.state_hash();
    let first = cache.reload_from_bytes(baseline_raw);
    let second = cache.reload_from_bytes(baseline_raw);
    let corrupt_json = br#"{"schema_version": 1, "doc_id": "broken_live_edit", "presets": [{"#;
    let third = cache.reload_from_bytes(corrupt_json);
    let banned_json = d8_ps.to_canonical_json();
    let fourth = cache.reload_from_str(&banned_json);

    let neg_d_hot_reload_fallback_preserved = matches!(first, SpecReloadOutcome::Reloaded { state_hash, generation: 1, .. } if state_hash == baseline_hash)
        && matches!(second, SpecReloadOutcome::Unchanged { state_hash, generation: 1, .. } if state_hash == baseline_hash)
        && matches!(third, SpecReloadOutcome::KeptLastKnownGood { active_state_hash, generation: 1, .. } if active_state_hash == baseline_hash)
        && matches!(fourth, SpecReloadOutcome::KeptLastKnownGood { active_state_hash, generation: 1, .. } if active_state_hash == baseline_hash)
        && cache.active_state_hash() == Some(baseline_hash)
        && cache.rejected_fallback_count() == 2;

    let blocklist_rules_verified = probes
        .iter()
        .filter(|p| p.rejected && p.matched_expected_rule)
        .count();

    let ctrl_a = neg_a_fov_140_rejected;
    let ctrl_b = neg_b_underground_rejected && neg_b_degenerate_ray_rejected;
    let ctrl_c = neg_c_overlap_beat_rejected && neg_c_dangling_preset_rejected;
    let ctrl_d = neg_d_windows_drive_rejected
        && neg_d_powershell_rejected
        && neg_d_path_traversal_rejected
        && neg_d_hot_reload_fallback_preserved;
    let neg_controls_passed =
        usize::from(ctrl_a) + usize::from(ctrl_b) + usize::from(ctrl_c) + usize::from(ctrl_d);
    let all_passed = blocklist_rules_verified == SpecRuleId::ALL.len() && neg_controls_passed == 4;

    let mut h = StateHash::builder();
    h.bytes(b"jianghu.spec_plane.neg_controls.v1");
    h.bytes(&baseline_hash.0);
    for p in &probes {
        h.u8(p.rule.number());
        h.u8(u8::from(p.rejected));
        h.u8(u8::from(p.matched_expected_rule));
        h.u32(p.violation_count as u32);
    }
    h.u8(u8::from(neg_a_fov_140_rejected));
    h.u8(u8::from(neg_b_underground_rejected));
    h.u8(u8::from(neg_b_degenerate_ray_rejected));
    h.u8(u8::from(neg_c_overlap_beat_rejected));
    h.u8(u8::from(neg_c_dangling_preset_rejected));
    h.u8(u8::from(neg_d_windows_drive_rejected));
    h.u8(u8::from(neg_d_powershell_rejected));
    h.u8(u8::from(neg_d_path_traversal_rejected));
    h.u8(u8::from(neg_d_hot_reload_fallback_preserved));
    let probe_hash = h.finish();

    SpecNegControlSummary {
        blocklist_probes: probes,
        blocklist_rules_verified,
        neg_a_fov_140_rejected,
        neg_b_underground_rejected,
        neg_b_degenerate_ray_rejected,
        neg_c_overlap_beat_rejected,
        neg_c_dangling_preset_rejected,
        neg_d_windows_drive_rejected,
        neg_d_powershell_rejected,
        neg_d_path_traversal_rejected,
        neg_d_hot_reload_fallback_preserved,
        neg_controls_passed,
        all_passed,
        probe_hash,
    }
}

fn eval_rule_probe(
    expected_rule: SpecRuleId,
    probe_en: &'static str,
    mutated_doc: &SpecPlaneDoc,
) -> SpecBlocklistProbeResult {
    match validate_spec_doc(mutated_doc) {
        Ok(()) => SpecBlocklistProbeResult {
            rule: expected_rule,
            probe_en,
            rejected: false,
            matched_expected_rule: false,
            violation_count: 0,
        },
        Err(vs) => SpecBlocklistProbeResult {
            rule: expected_rule,
            probe_en,
            rejected: true,
            matched_expected_rule: vs.iter().any(|v| v.rule == expected_rule),
            violation_count: vs.len(),
        },
    }
}

// ================================================================================================
// Zero-Dependency Strict Single-Pass RFC-8259 Integer-Only JSON Scanner
// ================================================================================================

struct StrictJsonScanner<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> StrictJsonScanner<'a> {
    #[inline]
    fn new(src: &'a str) -> Self {
        Self {
            src,
            bytes: src.as_bytes(),
            pos: 0,
        }
    }

    #[inline]
    fn is_eof(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    #[inline]
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    #[inline]
    fn err(&self, message: impl Into<String>) -> SpecError {
        SpecError::JsonSyntax {
            offset: self.pos,
            message: message.into(),
        }
    }

    #[inline]
    fn skip_ws(&mut self) {
        while let Some(&b) = self.bytes.get(self.pos) {
            if matches!(b, b' ' | b'\t' | b'\r' | b'\n') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn expect_byte(&mut self, expected: u8) -> Result<(), SpecError> {
        self.skip_ws();
        match self.peek() {
            Some(b) if b == expected => {
                self.pos += 1;
                Ok(())
            }
            Some(other) => Err(self.err(format!(
                "expected '{}', found '{}'",
                expected as char, other as char
            ))),
            None => Err(self.err(format!("unexpected EOF waiting for '{}'", expected as char))),
        }
    }

    fn check_depth(&self, depth: usize) -> Result<(), SpecError> {
        if depth > SPEC_MAX_JSON_DEPTH {
            Err(self.err(format!(
                "JSON nesting depth {depth} exceeds sandbox cap {SPEC_MAX_JSON_DEPTH}"
            )))
        } else {
            Ok(())
        }
    }

    fn parse_doc(&mut self, depth: usize) -> Result<SpecPlaneDoc, SpecError> {
        self.check_depth(depth)?;
        self.expect_byte(b'{')?;
        self.skip_ws();

        let mut schema_version: Option<u16> = None;
        let mut doc_id: Option<String> = None;
        let mut presets: Option<Vec<SpecCameraPreset>> = None;
        let mut beats: Option<Vec<SpecShowcaseBeat>> = None;
        let mut seen: u8 = 0;

        if self.peek() != Some(b'}') {
            loop {
                self.skip_ws();
                let key = self.parse_string()?;
                self.expect_byte(b':')?;
                let bit = match key.as_str() {
                    "schema_version" => {
                        schema_version = Some(self.parse_u16()?);
                        1u8 << 0
                    }
                    "doc_id" => {
                        doc_id = Some(self.parse_string()?);
                        1u8 << 1
                    }
                    "presets" => {
                        presets = Some(self.parse_presets(depth + 1)?);
                        1u8 << 2
                    }
                    "beats" => {
                        beats = Some(self.parse_beats(depth + 1)?);
                        1u8 << 3
                    }
                    other => {
                        return Err(self.err(format!("unknown SpecPlaneDoc field '{other}'")));
                    }
                };
                if seen & bit != 0 {
                    return Err(self.err(format!("duplicate SpecPlaneDoc field '{key}'")));
                }
                seen |= bit;

                self.skip_ws();
                match self.peek() {
                    Some(b',') => {
                        self.pos += 1;
                    }
                    Some(b'}') => break,
                    _ => return Err(self.err("expected ',' or '}' in SpecPlaneDoc object")),
                }
            }
        }
        self.expect_byte(b'}')?;

        Ok(SpecPlaneDoc {
            schema_version: schema_version
                .ok_or_else(|| self.err("missing required field 'schema_version'"))?,
            doc_id: doc_id.ok_or_else(|| self.err("missing required field 'doc_id'"))?,
            presets: presets.ok_or_else(|| self.err("missing required field 'presets'"))?,
            beats: beats.ok_or_else(|| self.err("missing required field 'beats'"))?,
        })
    }

    fn parse_presets(&mut self, depth: usize) -> Result<Vec<SpecCameraPreset>, SpecError> {
        self.check_depth(depth)?;
        self.expect_byte(b'[')?;
        self.skip_ws();
        let mut out = Vec::new();
        if self.peek() != Some(b']') {
            loop {
                out.push(self.parse_preset(depth + 1)?);
                self.skip_ws();
                match self.peek() {
                    Some(b',') => {
                        self.pos += 1;
                    }
                    Some(b']') => break,
                    _ => return Err(self.err("expected ',' or ']' in presets array")),
                }
            }
        }
        self.expect_byte(b']')?;
        Ok(out)
    }

    fn parse_preset(&mut self, depth: usize) -> Result<SpecCameraPreset, SpecError> {
        self.check_depth(depth)?;
        self.expect_byte(b'{')?;
        self.skip_ws();

        let mut id: Option<String> = None;
        let mut title_en: Option<String> = None;
        let mut title_zh: Option<String> = None;
        let mut region_id: Option<u8> = None;
        let mut view_mode: Option<SpecViewMode> = None;
        let mut eye_mm: Option<[i32; 3]> = None;
        let mut look_mm: Option<[i32; 3]> = None;
        let mut fov_deg_x10: Option<u16> = None;
        let mut iso_zoom_bps: Option<u16> = None;
        let mut weather_id: Option<u8> = None;
        let mut time_of_day_bps: Option<u16> = None;
        let mut cinemascope: Option<bool> = None;
        let mut seen: u16 = 0;

        if self.peek() != Some(b'}') {
            loop {
                self.skip_ws();
                let key = self.parse_string()?;
                self.expect_byte(b':')?;
                let bit = match key.as_str() {
                    "id" => {
                        id = Some(self.parse_string()?);
                        1u16 << 0
                    }
                    "title_en" => {
                        title_en = Some(self.parse_string()?);
                        1u16 << 1
                    }
                    "title_zh" => {
                        title_zh = Some(self.parse_string()?);
                        1u16 << 2
                    }
                    "region_id" => {
                        region_id = Some(self.parse_u8()?);
                        1u16 << 3
                    }
                    "view_mode" => {
                        let raw = self.parse_string()?;
                        let mode = SpecViewMode::from_str_strict(&raw).ok_or_else(|| {
                            self.err(format!(
                                "invalid SpecViewMode '{raw}' (expected 'IsoPlay' or 'ArchVizDev')"
                            ))
                        })?;
                        view_mode = Some(mode);
                        1u16 << 4
                    }
                    "eye_mm" => {
                        eye_mm = Some(self.parse_i32_triple(depth + 1)?);
                        1u16 << 5
                    }
                    "look_mm" => {
                        look_mm = Some(self.parse_i32_triple(depth + 1)?);
                        1u16 << 6
                    }
                    "fov_deg_x10" => {
                        fov_deg_x10 = Some(self.parse_u16()?);
                        1u16 << 7
                    }
                    "iso_zoom_bps" => {
                        iso_zoom_bps = Some(self.parse_u16()?);
                        1u16 << 8
                    }
                    "weather_id" => {
                        weather_id = Some(self.parse_u8()?);
                        1u16 << 9
                    }
                    "time_of_day_bps" => {
                        time_of_day_bps = Some(self.parse_u16()?);
                        1u16 << 10
                    }
                    "cinemascope" => {
                        cinemascope = Some(self.parse_bool()?);
                        1u16 << 11
                    }
                    other => {
                        return Err(self.err(format!("unknown SpecCameraPreset field '{other}'")));
                    }
                };
                if seen & bit != 0 {
                    return Err(self.err(format!("duplicate SpecCameraPreset field '{key}'")));
                }
                seen |= bit;

                self.skip_ws();
                match self.peek() {
                    Some(b',') => {
                        self.pos += 1;
                    }
                    Some(b'}') => break,
                    _ => return Err(self.err("expected ',' or '}' in SpecCameraPreset object")),
                }
            }
        }
        self.expect_byte(b'}')?;

        Ok(SpecCameraPreset {
            id: id.ok_or_else(|| self.err("missing preset field 'id'"))?,
            title_en: title_en.ok_or_else(|| self.err("missing preset field 'title_en'"))?,
            title_zh: title_zh.ok_or_else(|| self.err("missing preset field 'title_zh'"))?,
            region_id: region_id.ok_or_else(|| self.err("missing preset field 'region_id'"))?,
            view_mode: view_mode.ok_or_else(|| self.err("missing preset field 'view_mode'"))?,
            eye_mm: eye_mm.ok_or_else(|| self.err("missing preset field 'eye_mm'"))?,
            look_mm: look_mm.ok_or_else(|| self.err("missing preset field 'look_mm'"))?,
            fov_deg_x10: fov_deg_x10
                .ok_or_else(|| self.err("missing preset field 'fov_deg_x10'"))?,
            iso_zoom_bps: iso_zoom_bps
                .ok_or_else(|| self.err("missing preset field 'iso_zoom_bps'"))?,
            weather_id: weather_id.ok_or_else(|| self.err("missing preset field 'weather_id'"))?,
            time_of_day_bps: time_of_day_bps
                .ok_or_else(|| self.err("missing preset field 'time_of_day_bps'"))?,
            cinemascope: cinemascope
                .ok_or_else(|| self.err("missing preset field 'cinemascope'"))?,
        })
    }

    fn parse_beats(&mut self, depth: usize) -> Result<Vec<SpecShowcaseBeat>, SpecError> {
        self.check_depth(depth)?;
        self.expect_byte(b'[')?;
        self.skip_ws();
        let mut out = Vec::new();
        if self.peek() != Some(b']') {
            loop {
                out.push(self.parse_beat(depth + 1)?);
                self.skip_ws();
                match self.peek() {
                    Some(b',') => {
                        self.pos += 1;
                    }
                    Some(b']') => break,
                    _ => return Err(self.err("expected ',' or ']' in beats array")),
                }
            }
        }
        self.expect_byte(b']')?;
        Ok(out)
    }

    fn parse_beat(&mut self, depth: usize) -> Result<SpecShowcaseBeat, SpecError> {
        self.check_depth(depth)?;
        self.expect_byte(b'{')?;
        self.skip_ws();

        let mut beat_index: Option<u16> = None;
        let mut start_frame: Option<u32> = None;
        let mut end_frame: Option<u32> = None;
        let mut preset_id: Option<String> = None;
        let mut caption_en: Option<String> = None;
        let mut caption_zh: Option<String> = None;
        let mut open_options_drawer: Option<bool> = None;
        let mut open_world_map: Option<bool> = None;
        let mut anatomy_tab: Option<u8> = None;
        let mut seen: u16 = 0;

        if self.peek() != Some(b'}') {
            loop {
                self.skip_ws();
                let key = self.parse_string()?;
                self.expect_byte(b':')?;
                let bit = match key.as_str() {
                    "beat_index" => {
                        beat_index = Some(self.parse_u16()?);
                        1u16 << 0
                    }
                    "start_frame" => {
                        start_frame = Some(self.parse_u32()?);
                        1u16 << 1
                    }
                    "end_frame" => {
                        end_frame = Some(self.parse_u32()?);
                        1u16 << 2
                    }
                    "preset_id" => {
                        preset_id = Some(self.parse_string()?);
                        1u16 << 3
                    }
                    "caption_en" => {
                        caption_en = Some(self.parse_string()?);
                        1u16 << 4
                    }
                    "caption_zh" => {
                        caption_zh = Some(self.parse_string()?);
                        1u16 << 5
                    }
                    "open_options_drawer" => {
                        open_options_drawer = Some(self.parse_bool()?);
                        1u16 << 6
                    }
                    "open_world_map" => {
                        open_world_map = Some(self.parse_bool()?);
                        1u16 << 7
                    }
                    "anatomy_tab" => {
                        anatomy_tab = self.parse_opt_u8()?;
                        1u16 << 8
                    }
                    other => {
                        return Err(self.err(format!("unknown SpecShowcaseBeat field '{other}'")));
                    }
                };
                if seen & bit != 0 {
                    return Err(self.err(format!("duplicate SpecShowcaseBeat field '{key}'")));
                }
                seen |= bit;

                self.skip_ws();
                match self.peek() {
                    Some(b',') => {
                        self.pos += 1;
                    }
                    Some(b'}') => break,
                    _ => return Err(self.err("expected ',' or '}' in SpecShowcaseBeat object")),
                }
            }
        }
        self.expect_byte(b'}')?;

        Ok(SpecShowcaseBeat {
            beat_index: beat_index.ok_or_else(|| self.err("missing beat field 'beat_index'"))?,
            start_frame: start_frame.ok_or_else(|| self.err("missing beat field 'start_frame'"))?,
            end_frame: end_frame.ok_or_else(|| self.err("missing beat field 'end_frame'"))?,
            preset_id: preset_id.ok_or_else(|| self.err("missing beat field 'preset_id'"))?,
            caption_en: caption_en.ok_or_else(|| self.err("missing beat field 'caption_en'"))?,
            caption_zh: caption_zh.ok_or_else(|| self.err("missing beat field 'caption_zh'"))?,
            open_options_drawer: open_options_drawer
                .ok_or_else(|| self.err("missing beat field 'open_options_drawer'"))?,
            open_world_map: open_world_map
                .ok_or_else(|| self.err("missing beat field 'open_world_map'"))?,
            anatomy_tab,
        })
    }

    fn parse_i32_triple(&mut self, depth: usize) -> Result<[i32; 3], SpecError> {
        self.check_depth(depth)?;
        self.expect_byte(b'[')?;
        let x = self.parse_i32()?;
        self.expect_byte(b',')?;
        let y = self.parse_i32()?;
        self.expect_byte(b',')?;
        let z = self.parse_i32()?;
        self.expect_byte(b']')?;
        Ok([x, y, z])
    }

    fn parse_bool(&mut self) -> Result<bool, SpecError> {
        self.skip_ws();
        if self.bytes[self.pos..].starts_with(b"true") {
            self.pos += 4;
            Ok(true)
        } else if self.bytes[self.pos..].starts_with(b"false") {
            self.pos += 5;
            Ok(false)
        } else {
            Err(self.err("expected boolean literal 'true' or 'false'"))
        }
    }

    fn parse_opt_u8(&mut self) -> Result<Option<u8>, SpecError> {
        self.skip_ws();
        if self.bytes[self.pos..].starts_with(b"null") {
            self.pos += 4;
            Ok(None)
        } else {
            Ok(Some(self.parse_u8()?))
        }
    }

    fn parse_u8(&mut self) -> Result<u8, SpecError> {
        let v = self.parse_u64()?;
        u8::try_from(v).map_err(|_| self.err(format!("integer {v} overflows u8")))
    }

    fn parse_u16(&mut self) -> Result<u16, SpecError> {
        let v = self.parse_u64()?;
        u16::try_from(v).map_err(|_| self.err(format!("integer {v} overflows u16")))
    }

    fn parse_u32(&mut self) -> Result<u32, SpecError> {
        let v = self.parse_u64()?;
        u32::try_from(v).map_err(|_| self.err(format!("integer {v} overflows u32")))
    }

    fn parse_u64(&mut self) -> Result<u64, SpecError> {
        self.skip_ws();
        let start = self.pos;
        match self.peek() {
            Some(b'0') => {
                self.pos += 1;
                if matches!(self.peek(), Some(b'0'..=b'9')) {
                    return Err(self.err("leading zeros are forbidden in JSON numbers"));
                }
            }
            Some(b'1'..=b'9') => {
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            _ => return Err(self.err("expected unsigned JSON integer")),
        }
        if matches!(self.peek(), Some(b'.' | b'e' | b'E')) {
            return Err(self.err("floating-point numbers are forbidden in fixed-point spec"));
        }
        self.src[start..self.pos]
            .parse::<u64>()
            .map_err(|_| self.err("unsigned integer overflow"))
    }

    fn parse_i32(&mut self) -> Result<i32, SpecError> {
        self.skip_ws();
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        match self.peek() {
            Some(b'0') => {
                self.pos += 1;
                if matches!(self.peek(), Some(b'0'..=b'9')) {
                    return Err(self.err("leading zeros are forbidden in JSON numbers"));
                }
            }
            Some(b'1'..=b'9') => {
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            _ => return Err(self.err("expected signed JSON integer")),
        }
        if matches!(self.peek(), Some(b'.' | b'e' | b'E')) {
            return Err(self.err("floating-point numbers are forbidden in fixed-point spec"));
        }
        self.src[start..self.pos]
            .parse::<i32>()
            .map_err(|_| self.err("signed i32 integer overflow"))
    }

    fn parse_string(&mut self) -> Result<String, SpecError> {
        self.skip_ws();
        self.expect_byte(b'"')?;
        let mut out = String::new();
        let mut chunk_start = self.pos;

        while let Some(&b) = self.bytes.get(self.pos) {
            match b {
                b'"' => {
                    out.push_str(&self.src[chunk_start..self.pos]);
                    self.pos += 1;
                    return Ok(out);
                }
                b'\\' => {
                    out.push_str(&self.src[chunk_start..self.pos]);
                    self.pos += 1;
                    let esc = self
                        .peek()
                        .ok_or_else(|| self.err("unterminated escape sequence in string"))?;
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000C}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let code = self.parse_hex4()?;
                            if (0xD800..=0xDBFF).contains(&code) {
                                if self.bytes.get(self.pos..self.pos + 2) != Some(b"\\u") {
                                    return Err(self.err("unpaired UTF-16 high surrogate"));
                                }
                                self.pos += 2;
                                let low = self.parse_hex4()?;
                                if !(0xDC00..=0xDFFF).contains(&low) {
                                    return Err(self.err("invalid UTF-16 low surrogate"));
                                }
                                let cp = 0x10000
                                    + (((u32::from(code) - 0xD800) << 10)
                                        | (u32::from(low) - 0xDC00));
                                let ch = char::from_u32(cp)
                                    .ok_or_else(|| self.err("invalid Unicode scalar"))?;
                                out.push(ch);
                            } else if (0xDC00..=0xDFFF).contains(&code) {
                                return Err(self.err("unexpected UTF-16 low surrogate"));
                            } else {
                                let ch = char::from_u32(u32::from(code))
                                    .ok_or_else(|| self.err("invalid Unicode scalar"))?;
                                out.push(ch);
                            }
                        }
                        other => {
                            return Err(
                                self.err(format!("invalid JSON escape '\\{}'", other as char))
                            );
                        }
                    }
                    chunk_start = self.pos;
                }
                0x00..=0x1F => {
                    return Err(self.err("unescaped control character in JSON string"));
                }
                _ => {
                    self.pos += 1;
                }
            }
        }
        Err(self.err("unterminated JSON string"))
    }

    fn parse_hex4(&mut self) -> Result<u16, SpecError> {
        let slice = self
            .bytes
            .get(self.pos..self.pos + 4)
            .ok_or_else(|| self.err("truncated \\uXXXX escape"))?;
        let mut val: u16 = 0;
        for &b in slice {
            let nibble = match b {
                b'0'..=b'9' => u16::from(b - b'0'),
                b'a'..=b'f' => u16::from(b - b'a' + 10),
                b'A'..=b'F' => u16::from(b - b'A' + 10),
                _ => return Err(self.err("non-hex digit inside \\uXXXX escape")),
            };
            val = (val << 4) | nibble;
        }
        self.pos += 4;
        Ok(val)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_valid_doc() -> SpecPlaneDoc {
        SpecPlaneDoc {
            schema_version: SPEC_SCHEMA_VERSION,
            doc_id: "unit_test_spec_v1".to_owned(),
            presets: vec![
                SpecCameraPreset {
                    id: "qinghe_six_doors_iso".to_owned(),
                    title_en: "Six Doors Patrol Hall ISO".to_owned(),
                    title_zh: "六扇门巡亭等距视角".to_owned(),
                    region_id: 0,
                    view_mode: SpecViewMode::IsoPlay,
                    eye_mm: [29_800, 18_500, 8_400],
                    look_mm: [15_800, 1_200, -5_600],
                    fov_deg_x10: 360,
                    iso_zoom_bps: 10_200,
                    weather_id: 0,
                    time_of_day_bps: 2_800,
                    cinemascope: false,
                },
                SpecCameraPreset {
                    id: "zigong_salt_well_archviz".to_owned(),
                    title_en: "Zigong Bamboo Salt Well ArchViz".to_owned(),
                    title_zh: "自贡卓筒盐井建筑运维".to_owned(),
                    region_id: 30,
                    view_mode: SpecViewMode::ArchVizDev,
                    eye_mm: [-3_407_000, 11_800, 3_613_500],
                    look_mm: [-3_400_500, 9_700, 3_596_500],
                    fov_deg_x10: 480,
                    iso_zoom_bps: 10_000,
                    weather_id: 0,
                    time_of_day_bps: 2_900,
                    cinemascope: true,
                },
            ],
            beats: vec![
                SpecShowcaseBeat {
                    beat_index: 0,
                    start_frame: 0,
                    end_frame: 89,
                    preset_id: "qinghe_six_doors_iso".to_owned(),
                    caption_en: "ISO Play Default Cutaway".to_owned(),
                    caption_zh: "默认等距实战剖面".to_owned(),
                    open_options_drawer: false,
                    open_world_map: false,
                    anatomy_tab: None,
                },
                SpecShowcaseBeat {
                    beat_index: 1,
                    start_frame: 90,
                    end_frame: 179,
                    preset_id: "zigong_salt_well_archviz".to_owned(),
                    caption_en: "Zigong Salt Well ArchViz + F12 Tab 5".to_owned(),
                    caption_zh: "自贡盐井建筑检视与进度总账".to_owned(),
                    open_options_drawer: true,
                    open_world_map: false,
                    anatomy_tab: Some(4),
                },
            ],
        }
    }

    #[test]
    fn valid_doc_roundtrips_json_and_produces_bit_exact_state_hash() {
        let doc = sample_valid_doc();
        assert!(validate_spec_doc(&doc).is_ok());

        let json = doc.to_canonical_json();
        let parsed_a = load_and_validate_spec_str(&json).expect("canonical JSON must validate");
        let parsed_b = load_and_validate_spec_str(&json).expect("second replay must validate");
        assert_eq!(doc, parsed_a);
        assert_eq!(parsed_a.state_hash(), parsed_b.state_hash());
        assert_eq!(parsed_a.beat_at_frame(45).map(|b| b.beat_index), Some(0));
        assert_eq!(parsed_a.beat_at_frame(120).map(|b| b.beat_index), Some(1));
        assert!(parsed_a.beat_at_frame(180).is_none());
    }

    #[test]
    fn neg_control_a_rejects_out_of_bounds_fov_140_deg_and_zoom() {
        let mut doc = sample_valid_doc();
        doc.presets[0].fov_deg_x10 = 1_400; // 140.0 deg (> 85.0 deg)
        let err = validate_spec_doc(&doc).expect_err("140.0 deg FOV must be rejected");
        assert!(err.iter().any(|v| v.rule == SpecRuleId::Rule4OpticsBounds));

        let mut doc_low = sample_valid_doc();
        doc_low.presets[0].fov_deg_x10 = 150; // 15.0 deg (< 24.0 deg)
        doc_low.presets[0].iso_zoom_bps = 25_000; // > 18_000
        let err_low = validate_spec_doc(&doc_low).expect_err("out-of-bounds optics must fail");
        assert_eq!(
            err_low
                .iter()
                .filter(|v| v.rule == SpecRuleId::Rule4OpticsBounds)
                .count(),
            2
        );
    }

    #[test]
    fn neg_control_b_rejects_underground_void_and_degenerate_eye_look() {
        let mut doc_void = sample_valid_doc();
        doc_void.presets[0].eye_mm[1] = -5_000; // -5.0 m underground void
        let err_void =
            validate_spec_doc(&doc_void).expect_err("underground camera must be rejected");
        assert!(
            err_void
                .iter()
                .any(|v| v.rule == SpecRuleId::Rule5ElevationAndNonDegenerate)
        );

        let mut doc_orbit = sample_valid_doc();
        doc_orbit.presets[0].eye_mm[1] = 250_000; // +250 m orbital exile
        let err_orbit = validate_spec_doc(&doc_orbit).expect_err("orbital camera must be rejected");
        assert!(
            err_orbit
                .iter()
                .any(|v| v.rule == SpecRuleId::Rule5ElevationAndNonDegenerate)
        );

        let mut doc_degen = sample_valid_doc();
        doc_degen.presets[1].look_mm = doc_degen.presets[1].eye_mm;
        let err_degen =
            validate_spec_doc(&doc_degen).expect_err("degenerate eye == look must be rejected");
        assert!(
            err_degen
                .iter()
                .any(|v| v.rule == SpecRuleId::Rule5ElevationAndNonDegenerate)
        );
    }

    #[test]
    fn neg_control_c_rejects_overlapping_beats_and_dangling_preset_id() {
        let mut doc_overlap = sample_valid_doc();
        doc_overlap.beats[1].start_frame = doc_overlap.beats[0].end_frame;
        let err_ovl =
            validate_spec_doc(&doc_overlap).expect_err("overlapping beats must be rejected");
        assert!(
            err_ovl
                .iter()
                .any(|v| v.rule == SpecRuleId::Rule7MonotonicNonOverlappingBeats)
        );

        let mut doc_dangling = sample_valid_doc();
        doc_dangling.beats[1].preset_id = "missing_preset_id".to_owned();
        let err_dang =
            validate_spec_doc(&doc_dangling).expect_err("dangling preset_id must be rejected");
        assert!(
            err_dang
                .iter()
                .any(|v| v.rule == SpecRuleId::Rule8ReferentialIntegrityAndBlocklist)
        );
    }

    #[test]
    fn neg_control_d_rejects_banned_tokens_and_hot_reload_preserves_last_known_good() {
        for bad_str in [
            "C:\\Users\\admin\\payload.exe",
            "D:\\temp\\leak.json",
            "powershell -NoProfile -Command whoami",
            "cmd /c dir",
            "http://example.invalid/spec.json",
            "../../etc/passwd",
        ] {
            let mut doc = sample_valid_doc();
            doc.beats[0].caption_en = bad_str.to_owned();
            let Err(err) = validate_spec_doc(&doc) else {
                panic!("banned token '{bad_str}' must be rejected");
            };
            assert!(
                err.iter()
                    .any(|v| v.rule == SpecRuleId::Rule8ReferentialIntegrityAndBlocklist),
                "banned token '{bad_str}' must trigger Rule 8"
            );
        }

        let baseline = sample_valid_doc();
        let baseline_json = baseline.to_canonical_json();
        let baseline_hash = baseline.state_hash();

        let mut cache = SpecHotReloadCache::new();
        assert!(matches!(
            cache.reload_from_str(&baseline_json),
            SpecReloadOutcome::Reloaded {
                state_hash,
                generation: 1,
                ..
            } if state_hash == baseline_hash
        ));
        // Unchanged bytes short-circuit via FNV-1a hash
        assert!(matches!(
            cache.reload_from_str(&baseline_json),
            SpecReloadOutcome::Unchanged {
                state_hash,
                generation: 1,
                ..
            } if state_hash == baseline_hash
        ));
        assert_eq!(cache.unchanged_hit_count(), 1);

        // Corrupt JSON live edit keeps last-known-good
        let corrupt = r#"{"schema_version": 1, "doc_id": "corrupt", "presets": ["#;
        assert!(matches!(
            cache.reload_from_str(corrupt),
            SpecReloadOutcome::KeptLastKnownGood {
                active_state_hash,
                generation: 1,
                ..
            } if active_state_hash == baseline_hash
        ));
        assert_eq!(cache.active_doc(), Some(&baseline));

        // Banned token live edit also keeps last-known-good
        let mut hostile = baseline.clone();
        hostile.presets[0].title_en = "Invoke PowerShell payload".to_owned();
        let hostile_json = hostile.to_canonical_json();
        assert!(matches!(
            cache.reload_from_str(&hostile_json),
            SpecReloadOutcome::KeptLastKnownGood {
                active_state_hash,
                generation: 1,
                error: SpecError::ValidationFailed(_),
                ..
            } if active_state_hash == baseline_hash
        ));
        assert_eq!(cache.rejected_fallback_count(), 2);
        assert_eq!(cache.active_state_hash(), Some(baseline_hash));

        // Clean follow-up live edit advances generation cleanly
        let mut updated = baseline.clone();
        updated.presets[0].time_of_day_bps = 4_200;
        let updated_json = updated.to_canonical_json();
        let updated_hash = updated.state_hash();
        assert_ne!(updated_hash, baseline_hash);
        assert!(matches!(
            cache.reload_from_str(&updated_json),
            SpecReloadOutcome::Reloaded {
                state_hash,
                generation: 2,
                ..
            } if state_hash == updated_hash
        ));
        assert_eq!(cache.active_state_hash(), Some(updated_hash));
        assert!(cache.last_rejected_hash_fnv64().is_none());
    }

    #[test]
    fn all_eight_law5_rules_and_four_neg_controls_pass_summary_suite() {
        let doc = sample_valid_doc();
        let raw = doc.to_canonical_json();
        let summary = run_spec_plane_negative_controls(&doc, raw.as_bytes());
        assert!(summary.all_passed);
        assert_eq!(summary.blocklist_rules_verified, 8);
        assert_eq!(summary.neg_controls_passed, 4);
    }

    #[test]
    fn strict_json_parser_rejects_floats_duplicate_keys_and_unknown_fields() {
        let doc = sample_valid_doc();
        let valid = doc.to_canonical_json();

        let with_float = valid.replace("\"fov_deg_x10\": 360", "\"fov_deg_x10\": 360.5");
        assert!(matches!(
            parse_spec_doc_str(&with_float),
            Err(SpecError::JsonSyntax { .. })
        ));

        let with_unknown = valid.replace(
            "\"schema_version\": 1,",
            "\"schema_version\": 1, \"shell_exec\": \"whoami\",",
        );
        assert!(matches!(
            parse_spec_doc_str(&with_unknown),
            Err(SpecError::JsonSyntax { .. })
        ));

        let with_dup = valid.replace(
            "\"schema_version\": 1,",
            "\"schema_version\": 1, \"schema_version\": 1,",
        );
        assert!(matches!(
            parse_spec_doc_str(&with_dup),
            Err(SpecError::JsonSyntax { .. })
        ));
    }

    #[test]
    fn rule_1_2_3_6_8_additional_edge_cases_enforced() {
        // Empty presets & beats -> Rule 1
        let empty_doc = SpecPlaneDoc {
            schema_version: 1,
            doc_id: "empty_test".to_owned(),
            presets: vec![],
            beats: vec![],
        };
        let e1 = validate_spec_doc(&empty_doc).expect_err("empty presets/beats must fail");
        assert_eq!(
            e1.iter()
                .filter(|v| v.rule == SpecRuleId::Rule1SchemaAndNonEmpty)
                .count(),
            2
        );

        // Non-snake_case preset id -> Rule 2
        let mut d_camel = sample_valid_doc();
        d_camel.presets[0].id = "QingheSixDoors".to_owned();
        d_camel.beats[0].preset_id = "QingheSixDoors".to_owned();
        let e2 = validate_spec_doc(&d_camel).expect_err("CamelCase id must fail");
        assert!(
            e2.iter()
                .any(|v| v.rule == SpecRuleId::Rule2UniqueSnakeCaseId)
        );

        // Region > 30 -> Rule 3
        let mut d_reg = sample_valid_doc();
        d_reg.presets[0].region_id = 31;
        let e3 = validate_spec_doc(&d_reg).expect_err("region_id 31 must fail");
        assert!(
            e3.iter()
                .any(|v| v.rule == SpecRuleId::Rule3ValidSongRegion)
        );

        // Weather > 4 & time > 10000 -> Rule 6
        let mut d_wx = sample_valid_doc();
        d_wx.presets[0].weather_id = 5;
        d_wx.presets[0].time_of_day_bps = 10_001;
        let e6 = validate_spec_doc(&d_wx).expect_err("invalid weather/time must fail");
        assert_eq!(
            e6.iter()
                .filter(|v| v.rule == SpecRuleId::Rule6WeatherAndTimeBounds)
                .count(),
            2
        );

        // anatomy_tab > 4 -> Rule 8
        let mut d_tab = sample_valid_doc();
        d_tab.beats[0].anatomy_tab = Some(5);
        let e8 = validate_spec_doc(&d_tab).expect_err("anatomy_tab 5 must fail");
        assert!(
            e8.iter()
                .any(|v| v.rule == SpecRuleId::Rule8ReferentialIntegrityAndBlocklist)
        );
    }
}
