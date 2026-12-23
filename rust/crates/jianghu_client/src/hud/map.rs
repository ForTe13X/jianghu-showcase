//! Detail of the street plan, seen through a bronze mirror.
//! Drawn north-up. The amber arrow shows the actor's facing.
use super::{
    Presentation,
    charts::{At, Charts, District, View},
    ink::Ink,
};
use bevy::prelude::*;
use jianghu_core::Faction;
use jianghu_sim::{AI_DEAD, SimWorld, festivals::eval_lantern_boat_deck_mm};
use jianghu_world::qinghe;

const RIM: f32 = 144.;
const RADIUS: f32 = RIM * 0.412;
const CAP: usize = 22;
const ARROW: f32 = 22.;

#[derive(Component)]
pub(super) struct Ground;
#[derive(Component)]
pub(super) struct Bearing;
#[derive(Component)]
pub(super) struct Point(usize);

pub(super) fn spawn(parent: &mut ChildSpawnerCommands, ink: &Ink, charts: &Charts) {
    parent
        .spawn((
            super::Panel::Compass,
            Node {
                position_type: PositionType::Absolute,
                top: px(12),
                right: px(20),
                width: px(RIM),
                height: px(RIM),
                ..default()
            },
        ))
        .with_children(|frame| {
            let inset = RIM * 0.5 - RADIUS;
            frame.spawn((
                Ground,
                ImageNode::new(charts.select(District::Town).clone()),
                Node {
                    position_type: PositionType::Absolute,
                    top: px(inset),
                    left: px(inset),
                    width: px(RADIUS * 2.),
                    height: px(RADIUS * 2.),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
            ));
            for i in (0..CAP).rev() {
                frame.spawn((
                    Point(i),
                    Node {
                        position_type: PositionType::Absolute,
                        border: UiRect::all(px(1)),
                        ..default()
                    },
                    BorderColor::all(Color::srgb(0.1, 0.14, 0.12)),
                    BackgroundColor(Color::NONE),
                    Visibility::Hidden,
                ));
            }
            frame.spawn((
                Bearing,
                ImageNode::new(ink.needle.clone()),
                Node {
                    position_type: PositionType::Absolute,
                    left: px((RIM - ARROW) / 2.),
                    top: px((RIM - ARROW) / 2.),
                    width: px(ARROW),
                    height: px(ARROW),
                    ..default()
                },
            ));
            frame.spawn((
                ImageNode::new(ink.rim.clone()),
                Node {
                    position_type: PositionType::Absolute,
                    top: px(0),
                    left: px(0),
                    width: px(RIM),
                    height: px(RIM),
                    ..default()
                },
            ));
        });
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Feature {
    PierBoat,
    Post,
    Shop,
    Boss,
    Hostile,
    Clue,
    Officer,
    Boat,
    Gather,
    Walker,
}

impl Feature {
    fn mark(self) -> (Color, Vec2, bool) {
        use Feature::*;
        let dot = |d| Vec2::splat(d);
        match self {
            PierBoat => (Color::srgb(1., 0.9, 0.55), Vec2::new(10., 6.), true),
            Post => (Color::srgb(1., 0.91, 0.64), dot(7.), false),
            Shop => (Color::srgb(1., 0.56, 0.21), dot(7.), false),
            Boss => (Color::srgb(0.81, 0.19, 0.09), dot(7.), true),
            Hostile => (Color::srgb(0.96, 0.35, 0.19), dot(5.), true),
            Clue => (Color::srgb(1., 0.8, 0.14), dot(5.), false),
            Officer => (Color::srgb(0.38, 0.72, 0.95), dot(4.), true),
            Boat => (Color::srgb(0.95, 0.87, 0.71), Vec2::new(7., 4.), true),
            Gather => (Color::srgb(0.48, 0.87, 0.65), dot(4.), false),
            Walker => (Color::srgb(0.83, 0.90, 0.86), dot(3.), true),
        }
    }
}

#[derive(Clone, Copy)]
struct Mark {
    feature: Feature,
    offset: Vec2,
    distance: f32,
}

// Keep a small ordered set. A crowd can contain hundreds of people but
// can never displace a landing, an open clue or an approaching threat.
// Points closer than the width of the centre arrow are underneath it.
#[derive(Default)]
pub(crate) struct Points(Vec<Mark>);

impl Points {
    fn pin(&mut self, offset: Vec2, feature: Feature) {
        let distance = offset.length_squared();
        if !(7_f32.powi(2)..=(RADIUS - 5.).powi(2)).contains(&distance) {
            return;
        }
        let index = self.0.partition_point(|m| {
            m.feature < feature || (m.feature == feature && m.distance <= distance)
        });
        if index >= CAP
            || self.0[..index]
                .iter()
                .any(|m| m.offset.distance_squared(offset) < 25.)
        {
            return;
        }
        // A nearer point can arrive after a lower-priority one.
        // Cull in both directions, even with a full set.
        self.0.retain(|m| m.offset.distance_squared(offset) >= 25.);
        self.0.insert(
            index,
            Mark {
                feature,
                offset,
                distance,
            },
        );
        self.0.truncate(CAP);
    }

    fn collect(&mut self, sim: &SimWorld, view: View, detail: bool) {
        self.0.clear();
        let mut put = |at: At, feature: Feature| self.pin(view.project(at) * RADIUS, feature);
        if !crate::tomb_render::is_subterranean_active(sim) {
            if view.district == District::Town {
                put(qinghe::CUSTOMER, Feature::Shop);
            }
            for p in &sim.scene.wayposts {
                put((p.x_mm, p.z_mm), Feature::Post);
            }
            for b in &sim.festivals.lantern_boats {
                let (x, _, z) = eval_lantern_boat_deck_mm(b);
                put(
                    (x, z),
                    if b.route_idx == 0 {
                        Feature::PierBoat
                    } else {
                        Feature::Boat
                    },
                );
            }
            for b in &sim.cruising_boats {
                put((b.x_mm, b.z_mm), Feature::Boat);
            }
            for cl in &sim.scene.clue_nodes {
                if cl.floor_level == sim.player.floor_level
                    && sim.hero_build.pantry.clues_found & (1 << cl.id) == 0
                {
                    put((cl.x_mm, cl.z_mm), Feature::Clue);
                }
            }
            if sim.player.floor_level == 0 {
                for (i, p) in sim.scene.resource_nodes.iter().enumerate() {
                    if sim.node_harvested.get(i) == Some(&false) {
                        put((p.x_mm, p.z_mm), Feature::Gather);
                    }
                }
            }
        }
        let a = &sim.agents;
        for i in 0..a.tier0_count {
            if a.ai_state[i] == AI_DEAD {
                continue;
            }
            let mark = match Faction::from_u8(a.faction[i]) {
                Faction::BlackwindBandit if a.cold.get(&(i as u32)).is_some_and(|v| v.is_boss) => {
                    Feature::Boss
                }
                Faction::BlackwindBandit => Feature::Hostile,
                Faction::SixDoorsConstable => Feature::Officer,
                other if detail && !other.is_wildling() => Feature::Walker,
                _ => continue,
            };
            put((a.rel_x_mm[i], a.rel_z_mm[i]), mark);
        }
    }
}

#[allow(clippy::type_complexity)]
pub(super) fn update(
    sim: Res<crate::SimRes>,
    ui: Res<Presentation>,
    charts: Res<Charts>,
    mut paper: Query<&mut ImageNode, With<Ground>>,
    mut bearing: Query<&mut UiTransform, With<Bearing>>,
    mut marks: Query<(&Point, &mut Visibility, &mut Node, &mut BackgroundColor)>,
    mut pins: Local<Points>,
) {
    if !ui.compass() {
        return;
    }
    let w = &sim.0;
    let p = &w.player;
    let view = View::of(
        (p.x_mm, p.z_mm),
        crate::tomb_render::is_subterranean_active(w),
    );
    if let Ok(mut img) = paper.single_mut() {
        let handle = charts.select(view.district);
        if img.image != *handle {
            img.image = handle.clone();
        }
        if img.rect != view.crop {
            img.rect = view.crop;
        }
    }
    if let Ok(mut arrow) = bearing.single_mut() {
        let yaw = f32::from(p.yaw_u16) * (std::f32::consts::TAU / 65_536.);
        arrow.set_if_neq(UiTransform::from_rotation(Rot2::radians(yaw)));
    }
    pins.collect(w, view, ui.guide);
    for (id, mut vis, mut node, mut bg) in &mut marks {
        let Some(m) = pins.0.get(id.0) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        vis.set_if_neq(Visibility::Inherited);
        let (color, size, round) = m.feature.mark();
        let top_left = Vec2::splat(RIM * 0.5) + m.offset - 0.5 * size;
        bg.set_if_neq(BackgroundColor(color));
        let (x, y) = (px(top_left.x), px(top_left.y));
        let radius = if round {
            BorderRadius::MAX
        } else {
            BorderRadius::ZERO
        };
        if node.left != x
            || node.top != y
            || node.border_radius != radius
            || node.width != px(size.x)
        {
            node.left = x;
            node.top = y;
            node.border_radius = radius;
            node.width = px(size.x);
            node.height = px(size.y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hud_nearby_markers_keep_the_more_useful_one_in_either_order() {
        let mut points = Points::default();
        for reverse in [true, false] {
            points.0.clear();
            let mut pins = [(21., Feature::Officer), (23., Feature::Shop)];
            if reverse {
                pins.reverse()
            }
            for (x, f) in pins {
                points.pin(Vec2::new(x, 0.), f)
            }
            points.pin(Vec2::ZERO, Feature::PierBoat);
            points.pin(Vec2::splat(RADIUS), Feature::Hostile);
            assert_eq!(points.0.len(), 1);
            assert_eq!(points.0[0].feature, Feature::Shop);
        }
        points.pin(Vec2::new(36., 0.), Feature::Walker);
        points.pin(Vec2::new(33., 0.), Feature::Walker);
        assert_eq!(points.0.len(), 2);
        assert_eq!(points.0[1].offset.x, 33.);
    }
}
