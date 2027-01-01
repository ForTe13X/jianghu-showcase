//! Extend the two recorded edges when the renderer has both the mantle
//! and the fitted coat. The joint matrices alone omit the skirt morphs.
use super::*;
use crate::song_cloth::mantle_quad;
use bevy::mesh::Indices;

const ROWS: usize = 9;
const COLUMNS: usize = STITCHES - 1;

#[derive(Serialize)]
pub(super) struct Surface {
    // Row zero already lives in mantle_edges. Both sides run from
    // the binding to the hem. Bit x of right_first[y] is one when
    // quad (x,y) starts along the upper edge on the outside face.
    outside: Vec<Edge>,
    inside: Vec<Edge>,
    right_first: [u8; ROWS],
    skirt_weights: [f32; 2],
}

fn sheet(points: &[[f32; 3]], indices: &Indices, weights: &[f32]) -> Option<Surface> {
    let n = STITCHES * (ROWS + 1);
    if points.len() != 2 * n || indices.len() != ROWS * COLUMNS * 12 {
        return None;
    }
    let Indices::U32(triangles) = indices else {
        return None;
    };
    let mut right_first = [0; ROWS];
    for (cell, quad) in triangles.chunks_exact(12).enumerate() {
        let row = cell / COLUMNS;
        let col = cell % COLUMNS;
        let a = (row * STITCHES + col) as u32;
        let forward = quad[1] == a + 1;
        if quad != mantle_quad(a, STITCHES as u32, n as u32, forward) {
            return None;
        }
        right_first[row] |= u8::from(forward) << col;
    }
    let skirt_weights: [f32; 2] = weights.try_into().ok()?;
    if !skirt_weights.into_iter().all(f32::is_finite) {
        return None;
    }
    let hem = |side: &[[f32; 3]]| side.as_chunks::<STITCHES>().0[1..].to_vec();
    Some(Surface {
        outside: hem(&points[..n]),
        inside: hem(&points[n..]),
        right_first,
        skirt_weights,
    })
}

impl CombatView<'_, '_> {
    // Resolve the same reference or local override used by Bevy's
    // morph extraction. Ancestor order does not identify the source.
    fn skirt<'a>(&'a self, data: &'a MeshMorphWeights) -> Option<&'a [f32]> {
        match data {
            MeshMorphWeights::Reference(entity) => {
                self.morphs.get(*entity).ok().map(MorphWeights::weights)
            }
            MeshMorphWeights::Value { weights } => Some(weights.as_slice()),
        }
    }

    pub(super) fn mantle(
        &self,
        skirt: Option<&MeshMorphWeights>,
    ) -> Option<([Edge; 2], Option<Surface>)> {
        let mut active = self
            .mantles
            .iter()
            .filter(|(c, _, vis)| c.actor_idx == -1 && vis.get());
        let (cloth, handle, _) = active.next()?;
        if active.next().is_some() {
            return None;
        }
        let mesh = self.meshes.as_deref()?.get(handle.id())?;
        let VertexAttributeValues::Float32x3(p) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)? else {
            return None;
        };
        let mantle = &cloth.panels[2];
        let n = mantle.vert_count();
        if mantle.nx != STITCHES || n < STITCHES || p.len() != 2 * n {
            return None;
        }
        let edges = [
            p[..STITCHES].try_into().ok()?,
            p[n..n + STITCHES].try_into().ok()?,
        ];
        let surface = skirt.and_then(|weights| sheet(p, mesh.indices()?, self.skirt(weights)?));
        Some((edges, surface))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mesh() -> (Vec<[f32; 3]>, Vec<u32>) {
        let n = STITCHES * (ROWS + 1);
        let p = (0..2 * n).map(|i| [i as f32, 0., 1.]).collect();
        let mut indices = Vec::new();
        for row in 0..ROWS {
            for col in 0..COLUMNS {
                indices.extend(mantle_quad(
                    (row * STITCHES + col) as u32,
                    STITCHES as u32,
                    n as u32,
                    (row + col) % 2 == 0,
                ));
            }
        }
        (p, indices)
    }
    #[test]
    fn measured_lining_keeps_the_mesh_order_without_repeating_the_seam() {
        let (p, i) = mesh();
        let sample = sheet(&p, &Indices::U32(i), &[0.125, 0.75]).unwrap();
        assert_eq!(sample.outside.len(), 9);
        assert_eq!(sample.outside[0][0], p[7]);
        assert_eq!(sample.inside[0][0], p[77]);
        assert_eq!(sample.inside[8][6], p[139]);
        assert_eq!(sample.right_first, [21, 42, 21, 42, 21, 42, 21, 42, 21]);
        assert_eq!(sample.skirt_weights, [0.125, 0.75]);
    }
    #[test]
    fn a_changed_diagonal_or_missing_morph_cannot_produce_a_complete_surface() {
        let (p, mut i) = mesh();
        assert!(sheet(&p, &Indices::U32(i.clone()), &[0.]).is_none());
        assert!(sheet(&p, &Indices::U32(i.clone()), &[0., f32::NAN]).is_none());
        assert!(sheet(&p[1..], &Indices::U32(i.clone()), &[0., 0.]).is_none());
        i.swap(6, 7);
        assert!(sheet(&p, &Indices::U32(i), &[0., 0.]).is_none());
    }
}
