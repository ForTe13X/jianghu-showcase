//! Read only the named rows used by the fit tests. A fitted rig can mix
//! inline accessors, views of the original GLB and sparse overrides.
use serde_json::Value;
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
};

pub(super) const ROSTER: [&str; 6] = [
    "hero_xingzhe",
    "merchant_zhang",
    "scholar_su",
    "constable_zhan",
    "heroine_linwan",
    "warlord_hu",
];

fn asset(name: &str) -> File {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/models/m38_chars");
    File::open(dir.join(name)).unwrap()
}

fn read_header(file: &mut File) -> (Value, u64) {
    let mut header = [0u8; 20];
    file.read_exact(&mut header).unwrap();
    assert_eq!(&header[..4], b"glTF");
    assert_eq!(&header[16..], b"JSON");
    let len = u32::from_le_bytes(header[12..16].try_into().unwrap()) as usize;
    assert!(len < 1_000_000);
    let mut data = vec![0u8; len];
    file.read_exact(&mut data).unwrap();
    (serde_json::from_slice(&data).unwrap(), len as u64 + 28)
}

pub(super) fn rig_header(name: &str) -> Value {
    read_header(&mut asset(name)).0
}

pub(crate) struct Rig {
    pub(crate) doc: Value,
    file: File,
    source: File,
    start: u64,
}

impl Rig {
    pub(crate) fn open(mesh: &str) -> Self {
        let mut file = asset(&format!("{mesh}_fit.glb"));
        let (doc, start) = read_header(&mut file);
        let source = asset(&format!("{mesh}.glb"));
        assert_eq!(doc["buffers"][1]["uri"], format!("{mesh}.glb"));
        assert_eq!(
            doc["buffers"][1]["byteLength"],
            source.metadata().unwrap().len()
        );
        assert_eq!(doc["meshes"][0]["name"], format!("{mesh}_BodyMesh"));
        Self {
            doc,
            file,
            source,
            start,
        }
    }

    fn read_view(&self, view: &Value, offset: u64, out: &mut [u8]) {
        assert!(offset + out.len() as u64 <= view["byteLength"].as_u64().unwrap());
        let (mut data, start) = match view["buffer"].as_u64() {
            Some(0) => (&self.file, self.start),
            Some(1) => (&self.source, 0),
            _ => panic!("unknown buffer"),
        };
        let at = start + view["byteOffset"].as_u64().unwrap_or(0) + offset;
        data.seek(SeekFrom::Start(at)).unwrap();
        data.read_exact(out).unwrap();
    }

    fn sample(&self, a: &Value, index: usize, elem: usize, component: u32) -> [u8; 64] {
        let g = &self.doc;
        let acc = &g["accessors"][a.as_u64().unwrap() as usize];
        assert_eq!(acc["componentType"], component);
        assert!(acc["count"].as_u64().unwrap() > index as u64);
        let mut view = acc["bufferView"]
            .as_u64()
            .map(|id| &g["bufferViews"][id as usize]);
        let stride = view
            .and_then(|v| v["byteStride"].as_u64())
            .unwrap_or(elem as u64);
        let mut off = acc["byteOffset"].as_u64().unwrap_or(0) + stride * index as u64;

        if let Some(count) = acc["sparse"]["count"].as_u64() {
            let s = &acc["sparse"];
            let ids = &s["indices"];
            let v = &g["bufferViews"][ids["bufferView"].as_u64().unwrap() as usize];
            assert_eq!(ids["componentType"], 5123);
            assert!(count <= 65535);
            let mut keys = vec![0; 2 * count as usize];
            self.read_view(v, ids["byteOffset"].as_u64().unwrap_or(0), &mut keys);
            if let Some(row) = keys
                .chunks_exact(2)
                .position(|key| usize::from(u16::from_le_bytes([key[0], key[1]])) == index)
            {
                let values = &s["values"];
                view = Some(&g["bufferViews"][values["bufferView"].as_u64().unwrap() as usize]);
                off = values["byteOffset"].as_u64().unwrap_or(0) + (row * elem) as u64;
            }
        }
        let mut out = [0u8; 64];
        let Some(view) = view else {
            // A purely sparse morph has a zero base. Only rows not
            // found in its index table can take this branch.
            assert!(
                acc["bufferView"].is_null()
                    && acc["sparse"]["count"].as_u64().is_some_and(|n| n > 0)
            );
            assert!(acc["byteOffset"].is_null());
            return out;
        };
        self.read_view(view, off, &mut out[..elem]);
        out
    }

    pub(crate) fn floats<const N: usize>(&self, a: &Value, row: usize) -> [f32; N] {
        let bytes = self.sample(a, row, 4 * N, 5126);
        std::array::from_fn(|i| f32::from_le_bytes(bytes[4 * i..4 * i + 4].try_into().unwrap()))
    }

    pub(crate) fn joint(&self, a: &Value, row: usize) -> usize {
        usize::from(self.sample(a, row, 4, 5121)[0])
    }
}
