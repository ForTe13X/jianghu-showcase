//! One frame of local garment simulation. Both creation and refresh go
//! through the same owner lookup, wetness, collision and reporting path.
use super::*;

#[derive(Resource, Clone, Copy, Debug, Default, serde::Serialize)]
pub(crate) struct CharacterClothTelemetry {
    pub active_cloth_actors: u32,
    pub total_verts: u32,
    pub solver_fold_tris: u32,
    pub min_margin_mm: Option<f32>,
    pub min_shell_mm: Option<f32>,
    pub hero_fitted: bool,
    pub wetness_01: f32,
    #[serde(skip)]
    pub cpu_us: f32,
}

impl CharacterClothTelemetry {
    fn add(&mut self, cloth: &CharacterGarmentCloth) {
        self.active_cloth_actors += 1;
        self.total_verts += cloth.total_verts() as u32;
        self.solver_fold_tris += cloth.last_solver_folds;
        let min = |current: Option<f32>, value: f32| Some(current.map_or(value, |v| v.min(value)));
        self.min_margin_mm = min(self.min_margin_mm, cloth.last_min_margin_mm);
        self.min_shell_mm = min(self.min_shell_mm, cloth.last_shell_margin_mm);
        self.hero_fitted |= cloth.actor_idx == -1 && cloth.anchor.is_some();
        self.wetness_01 = self.wetness_01.max(cloth.wet_params.wetness_01);
    }
}

struct Frame<'a> {
    sim: &'a jianghu_sim::SimWorld,
    hero: (Vec3, Quat),
    yoke: Option<Yoke>,
    dye: Option<Color>,
    dt: f32,
    gust: Vec3,
    slash: bool,
    cache: Option<&'a ZeroClipSceneCache>,
    nearby: Vec<Aabb3>,
    owners: [i32; MAX_CHARACTER_CLOTH_ACTORS],
    report: CharacterClothTelemetry,
}

impl Frame<'_> {
    fn solve(&mut self, cloth: &mut CharacterGarmentCloth) -> bool {
        let count = self.report.active_cloth_actors as usize;
        if count >= MAX_CHARACTER_CLOTH_ACTORS
            || self.owners[..count].contains(&cloth.actor_idx)
            || self.report.total_verts as usize + cloth.total_verts()
                > MAX_CHARACTER_CLOTH_TOTAL_VERTS
        {
            return false;
        }
        let sim = self.sim;
        let snap = sim.combat_physics_snapshot();
        let duelist = snap
            .duelists
            .iter()
            .take(snap.active_duelist_count as usize)
            .find(|d| d.active && d.agent_idx == cloth.actor_idx);
        let (root_pos, root_rot, anchor) = if cloth.actor_idx == -1 {
            if let Some(dye) = self.dye {
                cloth.dry_base_color = dye;
            }
            (self.hero.0, self.hero.1, self.yoke.as_ref())
        } else if let Some(ds) = duelist {
            let yaw = usize::try_from(cloth.actor_idx)
                .ok()
                .filter(|&i| i < sim.agents.tier0_count)
                .map_or(-(ds.facing_yaw_mrad as f32 * 0.001), |i| {
                    crate::actors::sim_yaw_rad(sim.agents.yaw_u16[i])
                });
            (
                Vec3::from_array(ds.pos_mm.map(|x| x as f32 * 0.001)),
                Quat::from_rotation_y(yaw + std::f32::consts::FRAC_PI_2),
                None,
            )
        } else {
            // A departing duelist leaves no valid target for its cloth.
            return false;
        };
        cloth.wet_params.wetness_01 = WetClothOpenPbrParams::wetness_from_sim(
            sim.weather.regime,
            sim.life_sim.weather,
            sim.weather.wetness_bps,
            duelist.map_or(0, |d| d.wetness_bps),
            self.slash,
        );
        let floor_y = sim
            .scene
            .ground_height_mm((root_pos.x * 1_000.0) as i32, (root_pos.z * 1_000.0) as i32)
            as f32
            * 0.001;
        // Reuse the eight-element broad-phase buffer across actors.
        self.nearby.clear();
        if let Some(cache) = self.cache {
            let px = root_pos.x;
            let py = root_pos.y + 0.85;
            let pz = root_pos.z;
            for aabb in &cache.scene.obstacle_aabbs {
                if px >= aabb.min.x - 0.65
                    && px <= aabb.max.x + 0.65
                    && py >= aabb.min.y - 0.85
                    && py <= aabb.max.y + 0.85
                    && pz >= aabb.min.z - 0.65
                    && pz <= aabb.max.z + 0.65
                {
                    self.nearby.push(*aabb);
                    if self.nearby.len() >= 8 {
                        break;
                    }
                }
            }
        }
        cloth.step_multilayer_ogc_runtime_anchored(
            root_pos,
            root_rot,
            anchor,
            floor_y,
            self.dt,
            sim.tick as f32 / 60.,
            self.gust,
            &self.nearby,
        );
        if !cloth.last_min_margin_mm.is_finite() {
            return false;
        }
        self.owners[count] = cloth.actor_idx;
        self.report.add(cloth);
        true
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_character_garment_cloth(
    mut commands: Commands,
    sim_res: Res<SimRes>,
    dt_step: Res<FrameSimDelta>,
    cues: Res<crate::frame_cues::FrameCues>,
    smoother: Option<Res<crate::actors::HeroMotionSmoother>>,
    bvh_cache: Option<Res<ZeroClipSceneCache>>,
    pbr: Option<Res<crate::textures::ProceduralTextures>>,
    actors: Option<Res<crate::actors::ActorMaterials>>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    mut telemetry: ResMut<CharacterClothTelemetry>,
    mut coat: CoatPose,
    hero_distal_q: Query<(&crate::actors::HeroBoneJoint, &GlobalTransform)>,
    mut cloth_q: Query<(
        &mut CharacterGarmentCloth,
        &Mesh3d,
        &MeshMaterial3d<StandardMaterial>,
        &mut Visibility,
    )>,
) {
    let sim = &sim_res.0;
    *telemetry = default();
    let Some((mut meshes, mut materials)) = meshes
        .zip(materials)
        .filter(|_| sim.combat_physics_v2_enabled)
    else {
        for (mut cloth, _, _, mut vis) in &mut cloth_q {
            cloth.last_min_margin_mm = f32::NAN;
            vis.set_if_neq(Visibility::Hidden);
        }
        return;
    };

    let t_start = std::time::Instant::now();
    let water_slash_active = cues
        .visuals()
        .iter()
        .any(|e| e.kind == CombatVfxEventKind::WaterSlashRibbon);
    let raw_gust = cues
        .visuals()
        .iter()
        .find(|e| {
            matches!(
                e.kind,
                CombatVfxEventKind::ClothWakeGust | CombatVfxEventKind::WaterSlashRibbon
            )
        })
        .map_or(Vec3::new(0.18, -0.22, 0.08), |e| {
            Vec3::new(
                e.dir_q16[0] as f32 / 65_536.0,
                e.dir_q16[1] as f32 / 65_536.0,
                e.dir_q16[2] as f32 / 65_536.0,
            ) * (1.55 + f32::from(e.intensity_bps) * 0.00010)
        });
    // Bound lift and lateral wake forces before wind reaches the cloth so idle/walking capes
    // drape naturally down the back rather than floating like a stiff horizontal board!
    let gust_xz = Vec2::new(raw_gust.x, raw_gust.z).clamp_length_max(1.85);
    let wake_gust = Vec3::new(gust_xz.x, raw_gust.y.clamp(-0.35, 0.22), gust_xz.y);

    let p = &sim.player;
    let hero_pos = Vec3::new(
        p.x_mm as f32 * 0.001,
        crate::actors::resolve_player_render_base_y_m(sim),
        p.z_mm as f32 * 0.001,
    );
    // Exact `PlayerSkinnedRig` world orientation: `PlayerRoot` uses `sim_yaw_quat(yaw_u16)`
    // (`+X` forward) and `PlayerSkinnedRig` (`+Z` forward, `-Z` back) carries `+FRAC_PI_2` around Y!
    let hero_yaw = smoother
        .as_deref()
        .filter(|s| s.initialized)
        .map_or(crate::actors::sim_yaw_rad(p.yaw_u16), |s| s.smoothed_yaw);
    let hero_rig_rot = Quat::from_rotation_y(hero_yaw + std::f32::consts::FRAC_PI_2);

    let dye = actors
        .as_deref()
        .and_then(|a| materials.get(&a.hero_cloak_mat))
        .map(|m| m.base_color);
    let mut frame = Frame {
        sim,
        hero: (hero_pos, hero_rig_rot),
        yoke: coat.sample(&meshes, hero_pos),
        dye,
        dt: dt_step.seconds.clamp(0., 0.05),
        gust: wake_gust,
        slash: water_slash_active,
        cache: bvh_cache.as_deref(),
        nearby: Vec::with_capacity(8),
        owners: [0; MAX_CHARACTER_CLOTH_ACTORS],
        report: default(),
    };
    if !cloth_q.iter().any(|(c, ..)| c.actor_idx == -1) {
        let dry = dye.unwrap_or(Color::srgb(0.78, 0.09, 0.09));
        let mut cloth = CharacterGarmentCloth::new(-1, hero_pos, hero_rig_rot, dry, 0.76);
        if frame.solve(&mut cloth) {
            let (base_color, perceptual_roughness) = cloth.wet_finish();
            let mh = meshes.add(cloth.build_render_mesh());
            let math = materials.add(StandardMaterial {
                base_color,
                base_color_texture: pbr.as_deref().map(|t| t.char_song_brocade.diffuse.clone()),
                normal_map_texture: pbr.as_deref().map(|t| t.char_song_brocade.normal.clone()),
                occlusion_texture: pbr.as_deref().map(|t| t.char_song_brocade.arm.clone()),
                perceptual_roughness,
                metallic: 0.0,
                reflectance: 0.16,
                double_sided: false,
                cull_mode: Some(bevy::render::render_resource::Face::Back),
                alpha_mode: AlphaMode::Opaque,
                ..default()
            });
            commands.spawn((
                cloth,
                Mesh3d(mh),
                MeshMaterial3d(math),
                Transform::IDENTITY,
                Visibility::Visible,
            ));
        }
    }

    let hero_live_distal: Option<[SdfObstacle; 4]> = {
        let mut fl = None;
        let mut fr = None;
        let mut sl = None;
        let mut sr = None;
        let mut foot_l = None;
        let mut foot_r = None;
        let mut thumb_l = None;
        let mut thumb_r = None;
        for (jb, gtf) in &hero_distal_q {
            let p = gtf.translation();
            if !p.is_finite() || p.distance_squared(hero_pos) > 9.0 {
                continue;
            }
            match jb.bone {
                "forearm_l" => fl = Some(p),
                "forearm_r" => fr = Some(p),
                "thumb_l" => thumb_l = Some(p),
                "thumb_r" => thumb_r = Some(p),
                "shin_l" => sl = Some(p),
                "shin_r" => sr = Some(p),
                "foot_l" => foot_l = Some(p),
                "foot_r" => foot_r = Some(p),
                _ => {}
            }
        }
        if let (Some(a0), Some(a1), Some(b0), Some(b1), Some(c0), Some(c1), Some(d0), Some(d1)) =
            (fl, thumb_l, fr, thumb_r, sl, foot_l, sr, foot_r)
        {
            Some(contact::live_distal_limb_obstacles(
                [[a0, a1], [b0, b1]],
                [[c0, c1], [d0, d1]],
            ))
        } else {
            None
        }
    };

    // Reserve the player slot regardless of Bevy archetype iteration order.
    for hero in [true, false] {
        for (mut cloth, mesh_h, mat_h, mut vis) in &mut cloth_q {
            if (cloth.actor_idx == -1) != hero {
                continue;
            }
            if !meshes.contains(mesh_h.id())
                || !materials.contains(mat_h.id())
                || !frame.solve(&mut cloth)
            {
                vis.set_if_neq(Visibility::Hidden);
                cloth.last_min_margin_mm = f32::NAN;
                continue;
            }
            if hero && let Some(ref distal) = hero_live_distal {
                cloth.resolve_live_distal_limbs(distal);
            }
            vis.set_if_neq(Visibility::Visible);
            if let Some(mut mesh) = meshes.get_mut(mesh_h.id()) {
                cloth.write_render_mesh(&mut mesh);
            }
            let finish = cloth.wet_finish();
            if materials
                .get(mat_h.id())
                .is_some_and(|m| (m.base_color, m.perceptual_roughness) != finish)
                && let Some(mut mat) = materials.get_mut(mat_h.id())
            {
                (mat.base_color, mat.perceptual_roughness) = finish;
            }
        }
    }
    frame.report.cpu_us = t_start.elapsed().as_secs_f32() * 1_000_000.;
    *telemetry = frame.report;
}
