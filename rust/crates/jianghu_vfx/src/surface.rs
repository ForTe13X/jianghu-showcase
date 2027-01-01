//! Decode the two skinned surface graphs once, with the same bone and
//! edge indexing for the game and the laboratory.
use super::{bounded, require};
use glam::Vec3;
use serde::Deserialize;
use std::{f32::consts::TAU, io, path::Path};

#[derive(Clone, Copy, Debug)]
pub enum Rig {
    Hm08,
    Citizen,
}

impl Rig {
    pub fn id(self) -> &'static str {
        match self {
            Self::Hm08 => "hm08_27j",
            Self::Citizen => "citizen_72j",
        }
    }

    pub fn load(self, root: &Path) -> io::Result<SurfaceFlowGraph> {
        let name = match self {
            Self::Hm08 => "hm08_surface_flow.json",
            Self::Citizen => "citizen_72j_surface_flow.json",
        };
        let bytes = bounded(&root.join("rigs/flow").join(name), 80 * 1024)?;
        let file: BakedSurfaceFlowFile = serde_json::from_slice(&bytes)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        file.build(self)
    }
}

#[derive(Deserialize, Debug)]
struct BakedSurfaceFlowFile {
    schema_version: u32,
    rig_id: String,
    vertex_count: usize,
    k_neighbors: usize,
    joint_names: Vec<String>,
    bones: Vec<u16>,
    rest_pos_mm: Vec<[i32; 3]>,
    local_pos_mm: Vec<[i32; 3]>,
    smooth_nrm_q1000: Vec<[i32; 3]>,
    local_nrm_q1000: Vec<[i32; 3]>,
    flow_tan_q1000: Vec<[i32; 3]>,
    neighbors: Vec<[u16; 6]>,
    edge_mm: Vec<[u16; 6]>,
    transport_mrad: Vec<[i16; 6]>,
}

#[derive(Clone, Copy, Debug)]
pub struct SurfaceFlowNode {
    pub bone_idx: u16,
    pub local_pos: Vec3,
    pub local_nrm: Vec3,
    pub rest_pos: Vec3,
    pub smooth_nrm: Vec3,
    pub neighbors: [u16; 6],
    pub inv_edge_len: [f32; 6],
    pub edge_dir_2d: [[f32; 2]; 6],
    pub transport_cs: [[f32; 2]; 6],
}

#[derive(Clone, Debug)]
pub struct SurfaceFlowGraph {
    pub rig_id: String,
    pub joint_names: Vec<String>,
    pub nodes: Vec<SurfaceFlowNode>,
}

fn decode(v: [i32; 3]) -> Vec3 {
    Vec3::from_array(v.map(|i| i as f32 * 0.001))
}

fn direction(q: [i32; 3]) -> io::Result<Vec3> {
    let v = decode(q);
    // Quantizing a unit vector in thousandths moves it by at most
    // sqrt(3) / 2000. Reject missing normals before normalization.
    require(
        (v.length_squared() - 1.).abs() < 0.002,
        "invalid surface direction",
    )?;
    Ok(v.normalize())
}

impl BakedSurfaceFlowFile {
    fn build(self, rig: Rig) -> io::Result<SurfaceFlowGraph> {
        let joints = match rig {
            Rig::Hm08 => 27,
            Rig::Citizen => 72,
        };
        let n = self.vertex_count;
        require(
            self.schema_version == 1
                && self.rig_id == rig.id()
                && n == 512
                && self.k_neighbors == 6
                && self.joint_names.len() == joints,
            "incompatible surface rig",
        )?;
        let rows = [
            self.bones.len(),
            self.rest_pos_mm.len(),
            self.local_pos_mm.len(),
            self.smooth_nrm_q1000.len(),
            self.local_nrm_q1000.len(),
            self.flow_tan_q1000.len(),
            self.neighbors.len(),
            self.edge_mm.len(),
            self.transport_mrad.len(),
        ];
        require(
            rows.iter().all(|count| *count == n),
            "incomplete surface graph",
        )?;

        for (i, name) in self.joint_names.iter().enumerate() {
            require(
                !name.trim().is_empty() && !self.joint_names[..i].contains(name),
                "invalid surface joint name",
            )?;
        }
        let positions: Vec<_> = self.rest_pos_mm.into_iter().map(decode).collect();
        let mut nodes = Vec::with_capacity(n);
        for i in 0..n {
            let bone_idx = self.bones[i];
            require(usize::from(bone_idx) < joints, "unknown surface bone")?;
            let normal = direction(self.smooth_nrm_q1000[i])?;
            let raw = direction(self.flow_tan_q1000[i])?;
            let u = (raw - normal * raw.dot(normal))
                .try_normalize()
                .ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidData, "parallel surface axes")
                })?;
            let v = normal.cross(u).normalize();
            let neighbors = self.neighbors[i];
            let mut edge_dir_2d = [[0.; 2]; 6];
            for (k, &neighbor) in neighbors.iter().enumerate() {
                let nb = usize::from(neighbor);
                require(
                    nb < n
                        && nb != i
                        && !neighbors[..k].contains(&neighbor)
                        && self.edge_mm[i][k] > 0,
                    "invalid surface edge",
                )?;
                let offset = positions[nb] - positions[i];
                // Both endpoints and the edge length are rounded to mm.
                let measured = offset.length() * 1000.;
                require(
                    measured > 0. && (measured - f32::from(self.edge_mm[i][k])).abs() <= 2.24,
                    "inconsistent surface distance",
                )?;
                let (x, y) = (offset.dot(u), offset.dot(v));
                let length = x.hypot(y);
                edge_dir_2d[k] = if length > 1e-5 {
                    [x / length, y / length]
                } else {
                    let a = k as f32 * (TAU / 6.);
                    [a.cos(), a.sin()]
                };
            }
            nodes.push(SurfaceFlowNode {
                bone_idx,
                local_pos: decode(self.local_pos_mm[i]),
                local_nrm: direction(self.local_nrm_q1000[i])?,
                rest_pos: positions[i],
                smooth_nrm: normal,
                neighbors,
                edge_dir_2d,
                inv_edge_len: self.edge_mm[i]
                    .map(|mm| 1. / (f32::from(mm) * 0.001).clamp(0.015, 0.45)),
                transport_cs: self.transport_mrad[i].map(|mr| {
                    let angle = f32::from(mr) * 0.001;
                    [angle.cos(), angle.sin()]
                }),
            });
        }
        Ok(SurfaceFlowGraph {
            rig_id: self.rig_id,
            joint_names: self.joint_names,
            nodes,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> &'static Path {
        Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets"))
    }

    #[test]
    fn both_shipped_graphs_decode_without_procedural_replacement() {
        for rig in [Rig::Hm08, Rig::Citizen] {
            let graph = rig.load(root()).unwrap();
            assert_eq!(graph.rig_id, rig.id());
            for node in graph.nodes {
                assert!(node.local_nrm.is_normalized() && node.smooth_nrm.is_normalized());
                assert!(
                    node.edge_dir_2d
                        .iter()
                        .all(|[x, y]| (x.hypot(*y) - 1.).abs() < 1e-5)
                );
            }
        }
    }

    #[test]
    fn rejects_swapped_rigs_dangling_bones_and_damaged_topology() {
        let bytes = bounded(
            &root().join("rigs/flow/citizen_72j_surface_flow.json"),
            80 * 1024,
        )
        .unwrap();
        let file = || serde_json::from_slice::<BakedSurfaceFlowFile>(&bytes).unwrap();
        assert!(file().build(Rig::Hm08).is_err());
        let edits: [fn(&mut BakedSurfaceFlowFile); 8] = [
            |f| f.bones[0] = 72,
            |f| f.joint_names[0] = f.joint_names[1].clone(),
            |f| f.smooth_nrm_q1000[10] = [0; 3],
            |f| f.local_nrm_q1000[11] = [1000; 3],
            |f| f.edge_mm[0][0] += 25,
            |f| f.neighbors[0][1] = 0,
            |f| f.neighbors[0][1] = 512,
            |f| {
                f.local_nrm_q1000.pop();
            },
        ];
        for edit in edits {
            let mut f = file();
            edit(&mut f);
            assert!(f.build(Rig::Citizen).is_err());
        }
    }
}
