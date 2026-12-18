//! A press and its caption resolve the same target in the same order.
//! Indices live only for the current invocation, never across simulation
//! steps, save files or changes of region. A refusal also owns the press.
use super::*;
use crate::maritime_voyage::MaritimeRouteId;
use crate::mountain_trials::MountainBossKind;
use crate::open_road::RoadStop;

// A preview is never an instruction. The reducer resolves the next
// press against the live world and never accepts a cached index from UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreetCue {
    Press(String),
    Light(String),
    Notice(String),
    Refused(String),
    Counter { again: bool },
    Crossing(crate::festivals::WestPier),
}

impl StreetCue {
    pub(super) fn keyboard(self) -> (bool, String) {
        use StreetCue::*;
        match self {
            Press(line) => (false, format!("［V］{line}")),
            Light(line) => (false, format!("［V / 火雷］{line}")),
            Refused(line) => (true, line),
            Notice(line) => (false, line),
            Counter { again } => (
                false,
                if again {
                    "［V］张掌柜 · 又来买酥？"
                } else {
                    "［V］张掌柜 · 问荷花酥"
                }
                .into(),
            ),
            Crossing(pier) => (false, pier.prompt().into()),
        }
    }
}

#[derive(Clone, Copy)]
enum Interaction {
    Ferry,
    Tomb(TombUse),
    Chest(usize),
    Lever(usize),
    Beacon(usize),
    Clue(usize),
    Harvest(usize),
    Inn,
    Road(RoadStop),
    Trial(MountainBossKind),
    Voyage(MaritimeRouteId),
    Post(usize),
    Convoy(u8),
    LockedGate(u8),
}

pub(super) const LODGING: u32 = 60;
const CHEST_REACH: i32 = 3_600;

fn nearest(
    items: impl Iterator<Item = (usize, Point)>,
    origin: Point,
    radius: i32,
) -> Option<usize> {
    let limit = i64::from(radius).pow(2);
    items
        .map(|(i, p)| (d2(origin, p), i))
        .filter(|&(d, _)| d <= limit)
        .min()
        .map(|(_, i)| i)
}

impl SimWorld {
    // The reducer handles a press before refreshing the cutaway cache.
    // Resolve both endpoints from coordinates, including the first step
    // after a transfer. A roof over a chest is not its ground floor.
    fn hand_room(&self) -> Option<BuildingId> {
        self.scene
            .building_containing(self.player.x_mm, self.player.z_mm)
            .map(|b| b.id)
    }

    pub(super) fn clear_reach(&self, x: i32, z: i32) -> bool {
        let h = &self.player;
        !self.scene.walls.iter().any(|wall| {
            wall.floor_level == h.floor_level
                && wall.height_mm > 350
                && intersects(
                    (h.x_mm, h.z_mm),
                    (x, z),
                    (wall.min_x, wall.min_z),
                    (wall.max_x, wall.max_z),
                )
        })
    }

    fn chest_in_reach(&self) -> Option<usize> {
        self.chest_near((self.player.x_mm, self.player.z_mm), CHEST_REACH)
    }

    pub(super) fn chest_near(&self, at: Point, radius: i32) -> Option<usize> {
        let p = &self.player;
        if p.on_rooftop
            || p.vel_y_mm != 0
            || p.floor_level > 0
            || radius < 0
            || self.active_tomb.active_inside
        {
            return None;
        }
        // Reject by range before asking which room owns a chest.
        let near = nearby(at);
        let chests = self.scene.chests.iter().enumerate().filter_map(|(i, c)| {
            if self.chest_opened.get(i).copied().unwrap_or(true) || !near(c.x_mm, c.z_mm, radius) {
                return None;
            }
            let room = self.scene.building_containing(c.x_mm, c.z_mm).map(|b| b.id);
            (room == self.hand_room() && self.clear_reach(c.x_mm, c.z_mm))
                .then_some((i, (c.x_mm, c.z_mm)))
        });
        nearest(chests, at, radius)
    }

    pub(super) fn beacon_in_reach(&self, at: Point, radius: i32) -> Option<usize> {
        let near = nearby(at);
        self.scene.signal_beacons.iter().position(|b| {
            (self.signal_beacons_lit & (1u8 << (b.id & 7))) == 0
                && (self.player.elevation_mm - b.y_mm).abs() <= 2_600
                && near(b.x_mm, b.z_mm, radius)
        })
    }

    pub fn nearby_chest_prompt(&self) -> Option<(bool, &'static str)> {
        let i = self.chest_in_reach()?;
        Some((self.is_chest_vault_sealed(i), self.scene.chests[i].label_zh))
    }

    fn interaction(&self) -> Option<Interaction> {
        use Interaction::*;
        let p = &self.player;
        let at = (p.x_mm, p.z_mm);
        let near = nearby(at);
        if self.lake_boat_available() {
            return Some(Ferry);
        }
        if p.on_rooftop || p.vel_y_mm != 0 {
            return None;
        }
        if let Some(t) = self.tomb_use() {
            return Some(Tomb(t));
        }
        if self.active_tomb.active_inside {
            return None;
        }
        if let Some(i) = self.chest_in_reach() {
            return Some(Chest(i));
        }
        let room = self.hand_room();
        let ground = p.floor_level == 0;
        if ground
            && let Some(i) = self.scene.maze_levers.iter().position(|lever| {
                let eligible = if lever.building_id == 250 {
                    room.is_none() && (p.elevation_mm - lever.y_mm).abs() <= 2_400
                } else {
                    room == Some(lever.building_id)
                };
                eligible
                    && self.maze_levers_pulled & (1u8 << lever.id) == 0
                    && near(lever.x_mm, lever.z_mm, 3_200)
            })
        {
            return Some(Lever(i));
        }
        if let Some(i) = self.beacon_in_reach(at, 3_600) {
            return Some(Beacon(i));
        }
        if let Some(i) = self.scene.clue_nodes.iter().position(|c| {
            self.hero_build.pantry.clues_found & (1u8 << c.id) == 0
                && c.floor_level == p.floor_level
                && near(c.x_mm, c.z_mm, 3_400)
                && self.clear_reach(c.x_mm, c.z_mm)
        }) {
            return Some(Clue(i));
        }
        if ground {
            let nodes = self
                .scene
                .resource_nodes
                .iter()
                .enumerate()
                .filter_map(|(i, n)| {
                    (!self.node_harvested.get(i).copied().unwrap_or(true)
                        && near(n.x_mm, n.z_mm, 3400)
                        && self.clear_reach(n.x_mm, n.z_mm))
                    .then_some((i, (n.x_mm, n.z_mm)))
                });
            if let Some(i) = nearest(nodes, at, 3_400) {
                return Some(Harvest(i));
            }
        }
        if self.has_nearby_inn_bed(room) {
            return Some(Inn);
        }
        if !ground {
            return None;
        }
        if room.is_none()
            && let Some(stop) = RoadStop::at(at.0, at.1)
        {
            return Some(Road(stop));
        }
        if let Some(kind) = self
            .mountain_trials
            .challenge_at(at.0, at.1, p.elevation_mm)
        {
            return Some(Trial(kind));
        }
        if self.active_region == WorldRegionId::QuanzhouPort
            && p.z_mm <= -168_000
            && self.maritime_voyage.active.is_none()
        {
            return Some(Voyage(MaritimeRouteId::from_u8(
                self.maritime_voyage.next_route_cursor,
            )));
        }
        if let Some(i) = self
            .scene
            .wayposts
            .iter()
            .position(|wp| near(wp.x_mm, wp.z_mm, 3400))
        {
            return Some(Post(i));
        }
        if let Some(id) = self.empire_transit.nearest_convoy_in_region(
            self.scene.region_at(at.0, at.1),
            at.0,
            at.1,
            9_500,
        ) {
            return Some(Convoy(id));
        }
        // A closed gate explains a blocked path. Never let this replace
        // the preview of a reachable action.
        let unlocked = self.unlocked_gate_mask();
        self.scene.maze_gates.iter().find_map(|g| {
            let eligible = if g.building_id == 250 {
                room.is_none() && p.elevation_mm < 2200
            } else {
                room == Some(g.building_id)
            };
            (unlocked & (1u8 << (g.id & 7)) == 0
                && eligible
                && near((g.min_x + g.max_x) / 2, (g.min_z + g.max_z) / 2, 3200))
            .then_some(LockedGate(g.id))
        })
    }

    /// Legacy text used by the track logger and keyboard clients.
    pub fn nearby_interact_prompt(&self) -> Option<(bool, String)> {
        if self.counter.phase != confection::Sale::Ready {
            return self.counter_prompt();
        }
        self.street_cue().map(StreetCue::keyboard)
    }

    /// Preview one street action including price, refusal or destination.
    /// During a sale, use `counter_report` for the live conversation.
    pub fn street_cue(&self) -> Option<StreetCue> {
        if self.counter.phase != confection::Sale::Ready {
            return None;
        }
        if let Some(cue) = self.counter_invitation() {
            return Some(cue);
        }
        use Interaction::*;
        let price = |label: &str, cost: u32| {
            if self.hero_build.copper_wen < cost {
                StreetCue::Refused(format!(
                    "{label} · 需{cost}文，还差{}文",
                    cost - self.hero_build.copper_wen
                ))
            } else {
                StreetCue::Press(format!("{label} · {cost}文"))
            }
        };
        let action = match self.interaction()? {
            Ferry => return Some(StreetCue::Crossing(self.festivals.west_pier)),
            Tomb(t) => return Some(self.describe_tomb(t)),
            Chest(i) => {
                let label = self.scene.chests[i].label_zh;
                if self.is_chest_vault_sealed(i) {
                    return Some(StreetCue::Refused(format!(
                        "封印未破 · 须斩首领方可启【{label}】"
                    )));
                }
                format!("开启 · {label}")
            }
            Lever(i) => format!("扳动机关 · {}", self.scene.maze_levers[i].label_zh),
            Beacon(i) => {
                let b = &self.scene.signal_beacons[i];
                let verb = if b.is_bell {
                    "敲响古钟"
                } else {
                    "点燃狼烟"
                };
                format!("{verb} · {}", b.label_zh)
            }
            Clue(i) => format!("勘察证物 · {}", self.scene.clue_nodes[i].title_zh),
            Harvest(i) => {
                let m = MaterialKind::from_u8(self.scene.resource_nodes[i].material_u8);
                format!("采集 · {}（{}）", m.label_zh(), m.category_zh())
            }
            Inn => return Some(price("客栈投宿 · 安枕养神", LODGING)),
            Road(stop) => match stop {
                RoadStop::TeaShed => return Some(price("十里茶棚 · 用茶歇脚", stop.price())),
                RoadStop::VillageWell => "杏花村古井 · 免费汲水".into(),
            },
            Trial(kind) => format!("切磋 · {}", kind.name_zh()),
            Voyage(route) => {
                return Some(price(
                    &format!("租船 · {}", route.name_zh()),
                    route.charter_cost_wen(),
                ));
            }
            Post(i) => {
                let wp = &self.scene.wayposts[i];
                return Some(StreetCue::Press(format!(
                    "{} · 前往【{}】",
                    wp.name_zh,
                    wp.region.next().name_zh()
                )));
            }
            Convoy(id) => {
                let c = self.empire_transit.convoys.get(usize::from(id))?;
                format!("押运货物 · {}", c.name_zh)
            }
            LockedGate(id) => {
                return Some(StreetCue::Refused(match id {
                    2 => "玄铁城门紧锁 · 绕西崖扳动「瓮城绞盘掣」或踩「镇关踏石掣」".into(),
                    3 => "天堡秘库紧锁 · 踩「玉阶龙纹踏板」或扳「东崖机括掣」".into(),
                    _ => format!(
                        "玄铁闸门紧锁 · 须扳动南北双掣（{}/2）",
                        (self.maze_levers_pulled & 3).count_ones()
                    ),
                }));
            }
        };
        Some(StreetCue::Press(action))
    }

    pub(super) fn interact_once(&mut self, intent: &mut PlayerIntent) {
        if !std::mem::take(&mut intent.interact_pressed) || intent.travel_region.is_some() {
            return;
        }
        let Some(action) = self.interaction() else {
            return;
        };
        use Interaction::*;
        match action {
            Ferry => intent.festival_action = Some(1),
            Tomb(t) => {
                self.use_tomb_target(t);
            }
            Chest(i) => {
                self.open_chest(i);
            }
            Lever(i) => self.pull_lever(i),
            Beacon(i) => self.light_beacon(i),
            Clue(i) => self.inspect_clue(i),
            Harvest(i) => self.gather(i),
            Inn => {
                if !self.rest_at_inn() {
                    self.push_log(
                        format!("【投宿】需{LODGING}文，盘缠不足"),
                        [0.98, 0.62, 0.34],
                    );
                }
            }
            Road(stop) => {
                let Some(balance) = self.hero_build.copper_wen.checked_sub(stop.price()) else {
                    self.push_log(
                        format!("【十里茶棚】需{}文，盘缠不足", stop.price()),
                        [0.98, 0.62, 0.34],
                    );
                    return;
                };
                self.hero_build.copper_wen = balance;
                let (msg, col) = self.open_road.visit(stop);
                self.emit_audio(SimAudioKind::InnRestChime, 0., 0.78);
                self.push_log(msg, col);
            }
            Trial(kind) => {
                let (msg, rgb) = self.mountain_trials.start_trial(kind);
                let (bx, bz, by) = kind.home_mm();
                self.emit_audio(SimAudioKind::StarChartChime, 0.0, 0.90);
                self.emit_vfx(
                    SimVfxKind::QiEmpowerDome,
                    bx,
                    by + 200,
                    bz,
                    0,
                    4_600,
                    2,
                    true,
                    rgb,
                    [rgb[0] * 4.2, rgb[1] * 4.2, rgb[2] * 4.2],
                );
                self.push_log(msg, rgb);
            }
            Voyage(route) => {
                match self
                    .maritime_voyage
                    .launch_voyage(route, self.hero_build.copper_wen)
                {
                    Ok((cost, msg, rgb)) => {
                        self.hero_build.copper_wen =
                            self.hero_build.copper_wen.saturating_sub(cost);
                        self.emit_audio(SimAudioKind::CoinClink, 0.0, 0.85);
                        self.push_log(msg, rgb);
                    }
                    Err((msg, rgb)) => {
                        self.push_log(msg, rgb);
                    }
                }
            }
            Post(i) => self.travel_to_region(self.scene.wayposts[i].region.next()),
            Convoy(id) => {
                intent.convoy_action.get_or_insert((id, 0));
            }
            LockedGate(_) => {}
        }
    }
}

#[derive(Clone, Copy)]
enum TombUse {
    Enter(TombSiteId),
    Drop(usize),
    Cache(usize),
    Puzzle(usize),
    Seal,
    Mirror(u8),
    Reset,
    Leave,
    Wall(usize),
}

// For a segment and a box there are three separating axes: X, Z
// and the normal to the segment. Test the latter only after the cheap
// range checks. Integer cross products do not skip a thin partition.
fn intersects((x, z): Point, (a, b): Point, (left, top): Point, (right, bottom): Point) -> bool {
    if x.max(a) < left || x.min(a) > right || z.max(b) < top || z.min(b) > bottom {
        return false;
    }
    let dx = i64::from(a) - i64::from(x);
    let dz = i64::from(b) - i64::from(z);
    let nx = i64::from(left) + i64::from(right) - 2 * i64::from(x);
    let nz = i64::from(top) + i64::from(bottom) - 2 * i64::from(z);
    (dx * nz - dz * nx).abs()
        <= dx.abs() * (i64::from(bottom) - i64::from(top))
            + dz.abs() * (i64::from(right) - i64::from(left))
}

type Point = (i32, i32);
fn d2((x, z): Point, (a, b): Point) -> i64 {
    (i64::from(x) - i64::from(a)).pow(2) + (i64::from(z) - i64::from(b)).pow(2)
}
fn nearby((x, z): Point) -> impl Fn(i32, i32, i32) -> bool {
    move |a, b, r| d2((x, z), (a, b)) <= i64::from(r).pow(2)
}

impl SimWorld {
    fn tomb_use(&self) -> Option<TombUse> {
        use TombUse::*;
        let near = nearby((self.player.x_mm, self.player.z_mm));
        let tomb = &self.active_tomb;
        if !tomb.active_inside {
            return TombSiteId::ALL
                .into_iter()
                .find(|site| {
                    let m = site.meta();
                    near(m.entrance_x_mm, m.entrance_z_mm, 3800)
                })
                .map(Enter);
        }
        let level = &tomb.layout;
        // Ranges overlap. A seal directly underfoot must win against a
        // plate further away and vice versa. For equal distances prefer
        // the first eligible object below. A breakable wall is a hint
        // only, so it cannot prevent use of any of these objects.
        let at = (self.player.x_mm, self.player.z_mm);
        let mut best = None;
        let mut offer = |x, z, r: i32, target| {
            let d = d2(at, (x, z));
            if d <= i64::from(r).pow(2) && best.is_none_or(|(dist, _)| d < dist) {
                best = Some((d, target));
            }
        };
        for (i, a) in tomb.loot_drops.iter().enumerate() {
            if !a.collected {
                offer(a.x_mm, a.z_mm, 3200, Drop(i));
            }
        }
        for (i, c) in level.chests.iter().enumerate() {
            if !c.opened {
                offer(c.x_mm, c.z_mm, 3000, Cache(i));
            }
        }
        let light = &level.light_puzzle;
        if light.seal_unlocked && !light.relic_vault_claimed {
            offer(light.seal_x_mm, light.seal_z_mm, 3200, Seal);
        }
        let mut wall = None;
        for (i, p) in level.puzzles.iter().enumerate() {
            if p.solved {
                continue;
            }
            if p.kind == TombPuzzleKind::CrackedSecretWall {
                if near(p.x_mm, p.z_mm, 3200) {
                    wall.get_or_insert(Wall(i));
                }
            } else {
                offer(p.x_mm, p.z_mm, 3200, Puzzle(i));
            }
        }
        for m in &light.mirrors {
            offer(m.x_mm, m.z_mm, 2200, Mirror(m.id));
        }
        // The irreversible reset should not pre-empt a coincident exit.
        offer(
            level.entry_spawn_x_mm,
            level.origin_z_mm - 1800,
            2800,
            Leave,
        );
        offer(
            level.reset_shrine_x_mm,
            level.reset_shrine_z_mm,
            2800,
            Reset,
        );
        best.map(|(_, action)| action).or(wall)
    }

    pub fn nearby_tomb_prompt(&self) -> Option<(bool, String)> {
        Some(self.describe_tomb(self.tomb_use()?).keyboard())
    }

    fn describe_tomb(&self, target: TombUse) -> StreetCue {
        use TombUse::*;
        let level = &self.active_tomb.layout;
        let action = match target {
            Enter(site) => {
                let m = site.meta();
                format!("潜入隐秘古墓 · {}（{}）", m.name_zh, m.subtitle_zh)
            }
            Drop(i) => {
                let d = &self.active_tomb.loot_drops[i];
                let bp = d.drop_rate_bps;
                format!(
                    "拾取 T{} 秘宝 · {}（爆率{}.{:02}%）",
                    d.tier,
                    d.label_zh,
                    bp / 100,
                    bp % 100
                )
            }
            Cache(i) => format!("开启古墓宝箱 · {}", level.chests[i].label_zh),
            Puzzle(i) => {
                let p = &level.puzzles[i];
                if p.kind == TombPuzzleKind::OilBrazier {
                    return StreetCue::Light(format!("点燃 · {}", p.label_zh));
                } else {
                    format!("触发机关 · {}", p.label_zh)
                }
            }
            Seal => "开启镜阵秘藏".into(),
            Mirror(_) => "转动铜镜".into(),
            Reset => format!(
                "归墟石龛 · 重置地宫至第 {} 轮",
                level.run_index.saturating_add(2)
            ),
            Leave => "沿石阶返回地面".into(),
            Wall(i) => {
                return StreetCue::Notice(format!("挥刃击碎 · {}", level.puzzles[i].label_zh));
            }
        };
        StreetCue::Press(action)
    }

    pub fn try_interact_tomb_dungeon(&mut self) -> bool {
        self.tomb_use()
            .is_some_and(|target| self.use_tomb_target(target))
    }

    fn use_tomb_target(&mut self, target: TombUse) -> bool {
        use TombUse::*;
        match target {
            Enter(site) => self.enter_tomb_site(site),
            Drop(i) => {
                self.collect_tomb_loot_drop(i);
                true
            }
            Cache(i) => {
                self.open_tomb_cache(i);
                true
            }
            Puzzle(i) => {
                let p = &self.active_tomb.layout.puzzles[i];
                self.solve_tomb_puzzle(i, p.kind, p.label_zh, p.x_mm, p.z_mm);
                true
            }
            Mirror(id) => {
                self.apply_tomb_mirror_action(id);
                true
            }
            Seal => {
                self.apply_tomb_mirror_action(11);
                true
            }
            Reset => self.reset_active_tomb_dungeon(),
            Leave => self.exit_tomb_dungeon(),
            Wall(_) => false,
        }
    }
}
