//! Interactive **Tianlong Babu (`天龙八部`) × Tale of Wuxia: The Pre-Sequel (`侠客风云传前传`)**
//! Ink-Wash Xuan-Paper Scroll Art Menu (`侠客行卷`), 100% Controller-First (`Start / LB / RB / D-Pad / RS / A / X / Y / B`)
//! with full mouse hover & click parity.
//!
//! Layout closely honors the beloved original *Tianlong Babu* character/equipment/skill/bag ethos
//! dressed in *Tale of Wuxia: The Pre-Sequel*'s warm Song ink-wash scroll craftsmanship:
//! - **Left/Center Stage (`484 px`) — Live Animated 3D Character Preview + Flanking Radiant Icon Paperdoll + Hover Exposition**:
//!   - **Center (`266×310 px`)**: Dedicated `RenderTarget::Image` 3D Studio Camera (`CharacterPreviewCamera`,
//!     `is_active = drawer.open` -> zero cost during gameplay!) rendering our **actual live animated
//!     27-joint + 10-FACS HM08 Hero** standing on an antique Song bronze-celadon rotating pedestal with
//!     warm 3-point museum studio lighting & pulsing golden Bagua halo (`RS` / auto-turntable rotation!).
//!   - **Left & Right Wings (`4 + 4` Radiant Artistic Icon Tiles)**: Each slot renders its custom painted
//!     `96×96` Song-ink/cloisonné `ImageNode` (`ui_icons.rs`) inside an animated pulsing rarity border
//!     with star pips and **3 live colored circular `灵玉` Gem Socket Pips (`● ● ●`)**.
//!   - **Bottom Radiant Hover / Focus Exposition Card (`悬停 · 装备与词条详览`)**: Dynamically updates on
//!     mouse hover OR controller D-Pad focus to display a large `64×64` glowing artistic icon, item
//!     provenance, affixes, **detailed 3-gem breakdown**, **Suite Set Synergy (`套装共鸣`)**, and **special traits**!
//! - **Right Half (`608 px`) — Authentic *Tianlong Babu* Right-Side Status Data & Cultivation Management (Tab 1)
//!   OR Radiant Artistic-Icon Gallery (Tabs 2–6: Skills / Bag / Gems / Curios / Life)**:
//!   - On `人物·装备`: Classic *Tianlong Babu* status sheet (Vitality bars, *Tale of Wuxia* Four Dimensions
//!     `臂力/根骨/悟性/身法`, combat attributes, **4-Element `冰/火/玄/毒`** bars, **4 Menpai Heart-Methods**,
//!     and clickable artisan management seals!).
//!   - On `武学·心法` / `行囊·百宝` / `灵玉·镶嵌` / `奇珍·博物` / `行旅·百业`: 8-row radiant artistic icon
//!     gallery with custom painted skill/gem/gear/curio/elixir emblems, live stat diffs, and hover inspection!

use crate::{SimRes, actors::HeroRigController, ui_icons::WuxiaIconAtlas};
use bevy::{
    camera::{ClearColorConfig, RenderTarget},
    core_pipeline::tonemapping::Tonemapping,
    prelude::*,
    render::render_resource::TextureFormat,
    text::{FontSize, FontSource},
    window::PrimaryWindow,
};
use jianghu_core::{
    ELEM_STAT_CAP_BPS, EQUIP_SLOT_COUNT, ElemAxis, JadeInlay, MAX_JADE_SOCKETS, MaterialKind,
    RecipeId, STRONGHOLD_PROVENANCE,
};
use jianghu_sim::deck::{OFFERINGS_PER_PAGE, PAGE_TITLES};

const VISIBLE_ROWS: usize = 8;
const STUDIO_ORIGIN: Vec3 = Vec3::new(0.0, -140.0, 0.0);

pub const TAB_DISPLAY_ORDER: [DrawerTab; 9] = [
    DrawerTab::Equipped,
    DrawerTab::Skills,
    DrawerTab::Stash,
    DrawerTab::Gems,
    DrawerTab::Curios,
    DrawerTab::Gastronomy,
    DrawerTab::Life,
    DrawerTab::Surveys,
    DrawerTab::Biopic,
];

fn tab_label(tab: DrawerTab, locale: jianghu_core::UiLocale) -> &'static str {
    if locale == jianghu_core::UiLocale::En {
        return match tab {
            DrawerTab::Equipped => "Hero",
            DrawerTab::Skills => "Arts",
            DrawerTab::Stash => "Bag",
            DrawerTab::Gems => "Gems",
            DrawerTab::Curios => "Relics",
            DrawerTab::Gastronomy => "Cuisine",
            DrawerTab::Life => "Trade",
            DrawerTab::Surveys => "Survey",
            DrawerTab::Biopic => "Biopic",
        };
    }
    match tab {
        DrawerTab::Equipped => "人物·装备",
        DrawerTab::Skills => "武学·心法",
        DrawerTab::Stash => "行囊·百宝",
        DrawerTab::Gems => "灵玉·镶嵌",
        DrawerTab::Curios => "奇珍·博物",
        DrawerTab::Gastronomy => "庖厨·珍馐",
        DrawerTab::Life => "行旅·百业",
        DrawerTab::Surveys => "实测·志略",
        DrawerTab::Biopic => "味圣·行纪",
    }
}

fn tab_seal_char(tab: DrawerTab) -> &'static str {
    match tab {
        DrawerTab::Equipped => "侠",
        DrawerTab::Skills => "功",
        DrawerTab::Stash => "囊",
        DrawerTab::Gems => "玉",
        DrawerTab::Curios => "珍",
        DrawerTab::Gastronomy => "膳",
        DrawerTab::Life => "行",
        DrawerTab::Surveys => "志",
        DrawerTab::Biopic => "圣",
    }
}

fn jade_gem_color(kind: JadeInlay) -> Color {
    match kind {
        JadeInlay::Empty => Color::srgba(0.16, 0.14, 0.12, 0.72),
        JadeInlay::ColdSpring => Color::srgb(0.32, 0.84, 0.98),
        JadeInlay::CinnabarCore => Color::srgb(0.96, 0.30, 0.22),
        JadeInlay::AzureThunder => Color::srgb(0.94, 0.76, 0.28),
        JadeInlay::BambooVenom => Color::srgb(0.28, 0.90, 0.54),
        JadeInlay::ArmorPierce => Color::srgb(0.98, 0.62, 0.22),
        JadeInlay::VitalAmber => Color::srgb(0.94, 0.22, 0.40),
        JadeInlay::SwiftFeather => Color::srgb(0.42, 0.94, 0.84),
        JadeInlay::CalmMirror => Color::srgb(0.82, 0.66, 0.98),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum DrawerTab {
    #[default]
    Equipped = 0,
    Stash = 1,
    Gems = 2,
    Curios = 3,
    Life = 4,
    Skills = 5,
    Gastronomy = 6,
    Surveys = 7,
    Biopic = 8,
}

impl DrawerTab {
    pub fn next_visual(self) -> Self {
        let idx = TAB_DISPLAY_ORDER
            .iter()
            .position(|&t| t == self)
            .unwrap_or(0);
        TAB_DISPLAY_ORDER[(idx + 1) % TAB_DISPLAY_ORDER.len()]
    }

    pub fn prev_visual(self) -> Self {
        let idx = TAB_DISPLAY_ORDER
            .iter()
            .position(|&t| t == self)
            .unwrap_or(0);
        TAB_DISPLAY_ORDER[(idx + TAB_DISPLAY_ORDER.len() - 1) % TAB_DISPLAY_ORDER.len()]
    }
}

#[derive(Resource)]
pub struct CharacterDrawerState {
    pub open: bool,
    pub tab: DrawerTab,
    pub selected_slot: usize,
    pub focused_row: usize,
    pub hovered_slot: Option<usize>,
    pub hovered_row: Option<usize>,
    pub preview_yaw: f32,
    pub save_slot: u8,
}

impl Default for CharacterDrawerState {
    fn default() -> Self {
        Self {
            open: false,
            tab: DrawerTab::Equipped,
            selected_slot: 0,
            focused_row: 0,
            hovered_slot: None,
            hovered_row: None,
            preview_yaw: -0.24,
            save_slot: 1,
        }
    }
}

/// Live 3D studio render target for the center animated Hero preview inside the Equipment menu.
#[derive(Resource, Clone)]
pub struct CharacterPreviewTarget {
    pub image: Handle<Image>,
    pub anim_linked: bool,
}

#[derive(Component)]
pub struct CharacterPreviewCamera;
#[derive(Component)]
pub struct CharacterPreviewTurntable;
#[derive(Component)]
pub struct CharacterPreviewHaloRing;

/// Click- or controller-generated deterministic actions queued cleanly for the next `SimWorld::step`.
#[derive(Resource, Default, Clone, Copy)]
pub struct PendingUiIntent {
    pub cycle_uniform: bool,
    pub cycle_meridian: bool,
    pub cycle_menpai: bool,
    pub reforge_slot: Option<u8>,
    pub fuse_jades: bool,
    pub salvage_focused_stash: bool,
    pub equip_stash_idx: Option<u8>,
    pub swap_inlay: Option<(u8, u8, u8)>,
    pub reset_raids: bool,
    pub save_snapshot: bool,
    pub load_snapshot: bool,
    pub cycle_save_slot: bool,
    pub cook_recipe: Option<u8>,
    pub sell_material: Option<u8>,
    pub ore_forge_slot: Option<u8>,
    pub travel_region: Option<u8>,
    pub map_open: bool,
    pub cook_song_dish: Option<(u8, u8)>,
    pub biopic_action: Option<u8>,
    pub cycle_locale: bool,
}

#[derive(Component)]
pub struct DrawerRoot;
#[derive(Component)]
pub struct DrawerSealText;
#[derive(Component)]
pub struct DrawerIdentityText;
#[derive(Component)]
pub struct DrawerPowerText;
#[derive(Component)]
pub struct DrawerSummaryStatsText;
#[derive(Component)]
pub struct DrawerAttrText;
#[derive(Component)]
pub struct DrawerElemNums(pub usize);
#[derive(Component)]
pub struct DrawerElemBar(pub usize);
#[derive(Component)]
pub struct DrawerManualTitle(pub usize);
#[derive(Component)]
pub struct DrawerManualMeta(pub usize);
#[derive(Component)]
pub struct DrawerManualBar(pub usize);
#[derive(Component)]
pub struct DrawerSatchelText;
#[derive(Component)]
pub struct DrawerStatsPanel;
#[derive(Component)]
pub struct DrawerGalleryPanel;
#[derive(Component)]
pub struct DrawerPaperdollCard(pub usize);
#[derive(Component)]
pub struct DrawerPaperdollIconFrame(pub usize);
#[derive(Component)]
pub struct DrawerPaperdollSlotText(pub usize);
#[derive(Component)]
pub struct DrawerPaperdollGemPip(pub usize, pub usize);
#[derive(Component)]
pub struct DrawerPreviewSkillOverlay;
#[derive(Component)]
pub struct DrawerPreviewSkillImg;
#[derive(Component)]
pub struct DrawerInspectFrame;
#[derive(Component)]
pub struct DrawerInspectIcon;
#[derive(Component)]
pub struct DrawerInspectTitle;
#[derive(Component)]
pub struct DrawerInspectBody;
#[derive(Component)]
pub struct DrawerInspectGems;
#[derive(Component)]
pub struct DrawerInspectSynergy;
#[derive(Component)]
pub struct DrawerTabBtn(pub DrawerTab);
#[derive(Component)]
pub struct DrawerTabText(pub DrawerTab);
#[derive(Component)]
pub struct DrawerActionBtn(pub u8); // 0=uniform, 1=meridian, 2=reforge, 3=fuse, 4=reset, 5=save, 6=load, 7=slot, 8=salvage, 9=menpai, 10=ore_forge, 11=locale
#[derive(Component)]
pub struct DrawerSaveSlotText;
#[derive(Component)]
pub struct DrawerLocaleBtnText;
#[derive(Component)]
pub struct DrawerHeaderTitle;
#[derive(Component)]
pub struct DrawerHeaderSub;
#[derive(Component)]
pub struct DrawerRightSub;
#[derive(Component)]
pub struct DrawerRowBtn(pub usize);
#[derive(Component)]
pub struct DrawerRowIcon(pub usize);
#[derive(Component)]
pub struct DrawerRowTitle(pub usize);
#[derive(Component)]
pub struct DrawerRowMeta(pub usize);

fn font_px(font: &Handle<Font>, px: f32) -> TextFont {
    TextFont {
        font: FontSource::Handle(font.clone()),
        font_size: FontSize::Px(px),
        ..default()
    }
}

/// Spawns the isolated Song Ink-Lotus 3D Character Portrait Studio at `y = -140 m` + `512×640` live
/// `RenderTarget::Image` camera (inactive whenever the menu is closed for zero gameplay overhead!).
pub fn spawn_character_preview_studio(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    hero_glb: Handle<WorldAsset>,
    backdrop_tex: Handle<Image>,
) -> CharacterPreviewTarget {
    let preview_img = images.add(Image::new_target_texture(
        512,
        640,
        TextureFormat::Rgba8UnormSrgb,
        None,
    ));
    let target = CharacterPreviewTarget {
        image: preview_img.clone(),
        anim_linked: false,
    };
    commands.insert_resource(target.clone());

    // Dedicated portrait camera (order = -2 so it renders into `preview_img` BEFORE UI pass!)
    commands.spawn((
        CharacterPreviewCamera,
        Camera3d::default(),
        Camera {
            order: -2,
            clear_color: ClearColorConfig::Custom(Color::srgba(0.058, 0.048, 0.040, 1.0)),
            is_active: false,
            ..default()
        },
        RenderTarget::Image(preview_img.into()),
        Msaa::Off,
        Tonemapping::AgX,
        bevy::camera::Exposure { ev100: 9.2 },
        Projection::Perspective(PerspectiveProjection {
            fov: 32.0_f32.to_radians(),
            near: 0.15,
            far: 24.0,
            ..default()
        }),
        Transform::from_translation(STUDIO_ORIGIN + Vec3::new(0.0, 1.06, 3.92))
            .looking_at(STUDIO_ORIGIN + Vec3::new(0.0, 0.96, 0.0), Vec3::Y),
    ));

    // Warm 3-point museum studio lighting (illuminates face, jade crown & SongJin brocade cleanly!)
    commands.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.94, 0.84),
            intensity: 64_000.0,
            range: 14.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_translation(STUDIO_ORIGIN + Vec3::new(1.5, 2.2, 2.6)),
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb(0.42, 0.84, 0.80),
            intensity: 34_000.0,
            range: 14.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_translation(STUDIO_ORIGIN + Vec3::new(-1.8, 1.9, -1.6)),
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb(0.98, 0.84, 0.68),
            intensity: 28_000.0,
            range: 12.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_translation(STUDIO_ORIGIN + Vec3::new(-1.4, 1.3, 2.4)),
    ));

    // M43 Painted *Qianli Jiangshan* (`千里江山图`) Song mineral ink-wash mountain scroll studio backdrop
    // (unlit Rectangle facing +Z so overworld sun never washes it out and UVs map right-side-up!)
    let wall_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(backdrop_tex),
        unlit: true,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Rectangle::new(3.8, 3.8))),
        MeshMaterial3d(wall_mat),
        Transform::from_translation(STUDIO_ORIGIN + Vec3::new(0.0, 1.06, -1.9)),
    ));

    // Carved Imperial Obsidian-Jade Revolving Pedestal (unlit dark slate so overworld DirectionalLight
    // NEVER blows it out to flat cream!) + Subtle Gleaming Gilded Bronze Rim!
    let ped_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.11, 0.145, 0.155),
        unlit: true,
        ..default()
    });
    let ped_ring_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.21, 0.215),
        unlit: true,
        ..default()
    });
    let gold_rim_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.86, 0.70, 0.34),
        unlit: true,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.76, 0.14))),
        MeshMaterial3d(ped_mat),
        Transform::from_translation(STUDIO_ORIGIN + Vec3::new(0.0, -0.08, 0.0)),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.56, 0.02))),
        MeshMaterial3d(ped_ring_mat),
        Transform::from_translation(STUDIO_ORIGIN + Vec3::new(0.0, -0.004, 0.0)),
    ));
    commands.spawn((
        CharacterPreviewHaloRing,
        // NOTE: Bevy `Torus::new(inner_radius, outer_radius)` — slender 2 cm gilded rim around the 76 cm obsidian pedestal!
        Mesh3d(meshes.add(Torus::new(0.71, 0.75))),
        MeshMaterial3d(gold_rim_mat),
        Transform::from_translation(STUDIO_ORIGIN + Vec3::new(0.0, -0.005, 0.0)),
    ));

    // Live Animated 27-Joint + 10-FACS HM08 Hero Standing Cleanly ON TOP of the Obsidian Pedestal!
    commands.spawn((
        CharacterPreviewTurntable,
        WorldAssetRoot(hero_glb),
        Transform::from_translation(STUDIO_ORIGIN + Vec3::new(0.0, 0.012, 0.0))
            .with_rotation(Quat::from_rotation_y(-0.24))
            .with_scale(Vec3::splat(1.0)),
        Visibility::Visible,
    ));

    target
}

/// Drives the live 3D studio preview camera, turntable rotation, smooth HM08 martial breathing animation,
/// and pulsing golden Bagua pedestal halo ONLY while `drawer.open == true`!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_character_preview_studio(
    mut commands: Commands,
    time: Res<Time>,
    gamepads: Query<&Gamepad>,
    mut drawer: ResMut<CharacterDrawerState>,
    mut preview: ResMut<CharacterPreviewTarget>,
    rig_ctrl: Res<HeroRigController>,
    children_q: Query<&Children>,
    mut cam_q: Query<&mut Camera, With<CharacterPreviewCamera>>,
    mut tt_q: Query<
        (Entity, &mut Transform),
        (
            With<CharacterPreviewTurntable>,
            Without<CharacterPreviewHaloRing>,
        ),
    >,
    mut halo_q: Query<
        &mut Transform,
        (
            With<CharacterPreviewHaloRing>,
            Without<CharacterPreviewTurntable>,
        ),
    >,
    mut anim_q: Query<(
        Entity,
        &mut AnimationPlayer,
        Option<&mut AnimationTransitions>,
    )>,
) {
    if let Ok(mut cam) = cam_q.single_mut() {
        cam.is_active = drawer.open;
    }
    if !drawer.open {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    // Gentle museum turntable orbit + Right Stick (`RS`) manual rotation!
    let mut rs_x = 0.0f32;
    if let Some(gp) = gamepads.iter().next() {
        let rx = gp.get(GamepadAxis::RightStickX).unwrap_or(0.0);
        if rx.abs() > 0.12 {
            rs_x = rx;
        }
    }
    drawer.preview_yaw += dt * (if rs_x.abs() > 0.0 { rs_x * 2.2 } else { 0.34 });

    let Ok((tt_ent, mut tt_tf)) = tt_q.single_mut() else {
        return;
    };
    tt_tf.rotation = Quat::from_rotation_y(drawer.preview_yaw);

    if let Ok(mut h_tf) = halo_q.single_mut() {
        h_tf.rotation = Quat::from_rotation_y(-time.elapsed_secs() * 0.55);
    }

    // Lazily bind the HM08 `HeroRigController` AnimationGraph to the preview turntable's AnimationPlayer
    if !preview.anim_linked {
        let mut stack = vec![tt_ent];
        while let Some(e) = stack.pop() {
            if let Ok((ae, mut player, trans_opt)) = anim_q.get_mut(e) {
                commands
                    .entity(ae)
                    .insert(AnimationGraphHandle(rig_ctrl.graph.clone()));
                // Play serene upright martial breathing stance smoothly on loop (feet cleanly planted on pedestal!)
                let clip_node = rig_ctrl.nodes[0]; // Idle_Breathing
                if let Some(mut tr) = trans_opt {
                    tr.play(&mut player, clip_node, std::time::Duration::ZERO)
                        .repeat();
                } else {
                    player.play(clip_node).repeat();
                }
                preview.anim_linked = true;
                break;
            }
            if let Ok(kids) = children_q.get(e) {
                stack.extend(kids.iter());
            }
        }
    }
}

/// Computes the responsive `[C]` Character Drawer panel width inside a virtual viewport width,
/// ensuring comfortable left/right breathing room on every display aspect (`16:10`/`3:2`/`4:3`/`720p`).
#[cfg(test)]
#[inline]
pub(crate) fn drawer_panel_width(virtual_w: f32) -> f32 {
    (virtual_w * 0.96).min(1240.0)
}

#[allow(clippy::too_many_lines)]
pub fn spawn_character_drawer(
    commands: &mut Commands,
    asset_server: &AssetServer,
    images: &mut Assets<Image>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    hero_glb: Handle<WorldAsset>,
    icons: &WuxiaIconAtlas,
) {
    commands.insert_resource(CharacterDrawerState::default());
    commands.insert_resource(PendingUiIntent::default());
    let preview = spawn_character_preview_studio(
        commands,
        images,
        meshes,
        materials,
        hero_glb,
        icons.portrait_backdrop.clone(),
    );

    let font: Handle<Font> = asset_server.load("fonts/noto_serif_sc_song.ttf");
    let ui_font: Handle<Font> = asset_server.load("fonts/noto_sans_sc_ui.otf");
    let ivory = Color::srgb(0.96, 0.92, 0.84);
    let parchment = Color::srgb(0.88, 0.82, 0.70);
    let gold = Color::srgb(0.90, 0.76, 0.44);
    let muted = Color::srgb(0.68, 0.63, 0.56);
    let rule = Color::srgba(0.86, 0.72, 0.44, 0.34);
    let rule_soft = Color::srgba(0.86, 0.72, 0.44, 0.16);
    let cinnabar = Color::srgb(0.76, 0.19, 0.14);
    let lacquer_roller = Color::srgba(0.068, 0.052, 0.042, 0.84);
    let card_paper = Color::srgba(0.135, 0.114, 0.094, 0.72);
    let badge_bg = Color::srgba(0.17, 0.14, 0.11, 0.80);

    commands
        .spawn((
            DrawerRoot,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.032, 0.025, 0.020, 0.44)),
            GlobalZIndex(90),
            Visibility::Hidden,
        ))
        .with_children(|backdrop| {
            backdrop
                .spawn((
                    Node {
                        width: Val::Percent(96.0),
                        max_width: Val::Px(1240.0),
                        max_height: Val::Percent(94.0),
                        flex_direction: FlexDirection::Column,
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    // M51: Woven Northern Song obsidian-silk damask (`玄墨宋锦团花云纹`) backdrop
                    ImageNode::new(icons.drawer_silk_backdrop.clone()),
                    BorderColor::all(Color::srgba(0.88, 0.74, 0.44, 0.74)),
                ))
                .with_children(|scroll| {
                    // 1. TOP EBONY SCROLL ROLLER HEADER (`侠客行卷` + [LB] 9 Tabs [RB] + Locale & Save Bar)
                    scroll
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::axes(Val::Px(14.0), Val::Px(9.0)),
                                border: UiRect::bottom(Val::Px(1.5)),
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(lacquer_roller),
                            BorderColor::all(Color::srgba(0.88, 0.74, 0.44, 0.50)),
                        ))
                        .with_children(|hdr| {
                            hdr.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(8.0),
                                ..default()
                            })
                            .with_children(|left| {
                                left.spawn((
                                    Node {
                                        width: Val::Px(26.0),
                                        height: Val::Px(26.0),
                                        border: UiRect::all(Val::Px(1.0)),
                                        border_radius: BorderRadius::all(Val::Px(2.5)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BackgroundColor(cinnabar),
                                    BorderColor::all(Color::srgba(0.98, 0.85, 0.56, 0.85)),
                                ))
                                .with_children(|seal| {
                                    seal.spawn((
                                        DrawerSealText,
                                        Text::new("侠"),
                                        font_px(&font, 13.5),
                                        TextColor(ivory),
                                    ));
                                });
                                left.spawn(Node {
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(1.0),
                                    ..default()
                                })
                                .with_children(|tt| {
                                    tt.spawn((
                                        DrawerHeaderTitle,
                                        Text::new("侠客行卷 · 人物与秘藏"),
                                        font_px(&font, 14.5),
                                        TextColor(ivory),
                                        TextLayout::new(Justify::Left, LineBreak::NoWrap),
                                    ));
                                    tt.spawn((
                                        DrawerHeaderSub,
                                        Text::new("双层宋刻·现代无衬线字体 · F11 中/EN 切换"),
                                        font_px(&ui_font, 9.6),
                                        TextColor(muted),
                                        TextLayout::new(Justify::Left, LineBreak::NoWrap),
                                    ));
                                });
                            });

                            // Controller [LB] + 9 Tabs + [RB]
                            hdr.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(3.5),
                                ..default()
                            })
                            .with_children(|tabbar| {
                                tabbar
                                    .spawn((
                                        Node {
                                            padding: UiRect::axes(Val::Px(5.0), Val::Px(2.5)),
                                            border: UiRect::all(Val::Px(1.0)),
                                            border_radius: BorderRadius::all(Val::Px(2.5)),
                                            ..default()
                                        },
                                        BackgroundColor(badge_bg),
                                        BorderColor::all(Color::srgba(0.88, 0.74, 0.44, 0.58)),
                                    ))
                                    .with_children(|b| {
                                        b.spawn((Text::new("LB"), font_px(&ui_font, 9.5), TextColor(gold)));
                                    });
                                for tab in TAB_DISPLAY_ORDER {
                                    tabbar
                                        .spawn((
                                            DrawerTabBtn(tab),
                                            Node {
                                                padding: UiRect::axes(Val::Px(5.5), Val::Px(4.0)),
                                                border: UiRect::bottom(Val::Px(2.0)),
                                                border_radius: BorderRadius::top(Val::Px(2.5)),
                                                ..default()
                                            },
                                            BackgroundColor(Color::NONE),
                                            BorderColor::all(Color::NONE),
                                        ))
                                        .with_children(|tb| {
                                            tb.spawn((
                                                DrawerTabText(tab),
                                                Text::new(tab_label(tab, jianghu_core::UiLocale::Zh)),
                                                font_px(&ui_font, 10.2),
                                                TextColor(parchment),
                                                TextLayout::new(Justify::Center, LineBreak::NoWrap),
                                            ));
                                        });
                                }
                                tabbar
                                    .spawn((
                                        Node {
                                            padding: UiRect::axes(Val::Px(5.0), Val::Px(2.5)),
                                            border: UiRect::all(Val::Px(1.0)),
                                            border_radius: BorderRadius::all(Val::Px(2.5)),
                                            ..default()
                                        },
                                        BackgroundColor(badge_bg),
                                        BorderColor::all(Color::srgba(0.88, 0.74, 0.44, 0.58)),
                                    ))
                                    .with_children(|b| {
                                        b.spawn((Text::new("RB"), font_px(&ui_font, 9.5), TextColor(gold)));
                                    });
                            });

                            // Quick Locale ([F11] 中/EN) + Save/Slot Utilities
                            hdr.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(4.0),
                                ..default()
                            })
                            .with_children(|acts| {
                                for (code, lbl) in [
                                    (11u8, "中"),
                                    (7, "档一"),
                                    (5, "F5存"),
                                    (6, "读档"),
                                    (4, "重置"),
                                ] {
                                    acts.spawn((
                                        DrawerActionBtn(code),
                                        Node {
                                            padding: UiRect::axes(Val::Px(5.5), Val::Px(3.0)),
                                            border: UiRect::all(Val::Px(1.0)),
                                            border_radius: BorderRadius::all(Val::Px(2.0)),
                                            ..default()
                                        },
                                        BackgroundColor(if code == 11 {
                                            Color::srgba(0.14, 0.32, 0.30, 0.94)
                                        } else {
                                            badge_bg
                                        }),
                                        BorderColor::all(Color::srgba(0.85, 0.72, 0.46, 0.44)),
                                    ))
                                    .with_children(|b| {
                                        let mut t = b.spawn((
                                            Text::new(lbl),
                                            font_px(&ui_font, 9.8),
                                            TextColor(if code == 11 { ivory } else { gold }),
                                            TextLayout::new(Justify::Center, LineBreak::NoWrap),
                                        ));
                                        if code == 7 {
                                            t.insert(DrawerSaveSlotText);
                                        } else if code == 11 {
                                            t.insert(DrawerLocaleBtnText);
                                        }
                                    });
                                }
                            });
                        });

                    // 2. MAIN SCROLL BODY: LEFT PAPERDOLL + 3D PREVIEW + HOVER CARD (496px) | RIGHT STATS / GALLERY (flex)
                    scroll
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(18.0), Val::Px(14.0)),
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(16.0),
                            align_items: AlignItems::Stretch,
                            ..default()
                        })
                        .with_children(|body| {
                            // --- LEFT HALF: Classic Tianlong Babu Paperdoll + Live 3D Hero Preview + Hover Exposition ---
                            body.spawn(Node {
                                width: Val::Px(492.0),
                                min_width: Val::Px(420.0),
                                flex_shrink: 1.0,
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(10.0),
                                ..default()
                            })
                            .with_children(|left_half| {
                                // 2a. Upper 3-Column Paperdoll Stage (`左四器 · 中央3D动态实景侠像 · 右四器`)
                                left_half
                                    .spawn(Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Px(332.0),
                                        flex_direction: FlexDirection::Row,
                                        column_gap: Val::Px(10.0),
                                        align_items: AlignItems::Stretch,
                                        ..default()
                                    })
                                    .with_children(|pd| {
                                        let spawn_icon_wing =
                                            |parent: &mut ChildSpawnerCommands, slots: [usize; 4]| {
                                                parent
                                                    .spawn(Node {
                                                        width: Val::Px(96.0),
                                                        flex_direction: FlexDirection::Column,
                                                        justify_content:
                                                            JustifyContent::SpaceBetween,
                                                        row_gap: Val::Px(5.0),
                                                        ..default()
                                                    })
                                                    .with_children(|wing| {
                                                        for slot_idx in slots {
                                                            wing.spawn((
                                                                DrawerPaperdollCard(slot_idx),
                                                                Node {
                                                                    width: Val::Percent(100.0),
                                                                    padding: UiRect::axes(
                                                                        Val::Px(5.0),
                                                                        Val::Px(4.0),
                                                                    ),
                                                                    border: UiRect::all(Val::Px(
                                                                        1.2,
                                                                    )),
                                                                    border_radius:
                                                                        BorderRadius::all(
                                                                            Val::Px(3.0),
                                                                        ),
                                                                    flex_direction:
                                                                        FlexDirection::Column,
                                                                    align_items: AlignItems::Center,
                                                                    row_gap: Val::Px(2.5),
                                                                    ..default()
                                                                },
                                                                BackgroundColor(card_paper),
                                                                BorderColor::all(rule),
                                                            ))
                                                            .with_children(|card| {
                                                                // Radiant Artistic Icon Box (`44×44` painted emblem!)
                                                                card.spawn((
                                                                    DrawerPaperdollIconFrame(
                                                                        slot_idx,
                                                                    ),
                                                                    Node {
                                                                        width: Val::Px(44.0),
                                                                        height: Val::Px(44.0),
                                                                        border: UiRect::all(
                                                                            Val::Px(1.6),
                                                                        ),
                                                                        border_radius:
                                                                            BorderRadius::all(
                                                                                Val::Px(3.0),
                                                                            ),
                                                                        overflow: Overflow::clip(),
                                                                        ..default()
                                                                    },
                                                                    BorderColor::all(gold),
                                                                ))
                                                                .with_children(|ib| {
                                                                    ib.spawn((
                                                                        ImageNode::new(
                                                                            icons.equip[slot_idx]
                                                                                .clone(),
                                                                        ),
                                                                        Node {
                                                                            width: Val::Percent(
                                                                                100.0,
                                                                            ),
                                                                            height: Val::Percent(
                                                                                100.0,
                                                                            ),
                                                                            ..default()
                                                                        },
                                                                    ));
                                                                });
                                                                // Compact Slot + Star Tag (`兵刃 5★`)
                                                                card.spawn((
                                                                    DrawerPaperdollSlotText(
                                                                        slot_idx,
                                                                    ),
                                                                    Text::new(""),
                                                                    font_px(&font, 8.4),
                                                                    TextColor(ivory),
                                                                ));
                                                                // 3 Glowing Circular Tianlong Babu Gem Sockets (`● ● ●`)
                                                                card.spawn(Node {
                                                                    flex_direction:
                                                                        FlexDirection::Row,
                                                                    column_gap: Val::Px(4.0),
                                                                    ..default()
                                                                })
                                                                .with_children(|socks| {
                                                                    for s in 0..MAX_JADE_SOCKETS {
                                                                        socks.spawn((
                                                                            DrawerPaperdollGemPip(
                                                                                slot_idx, s,
                                                                            ),
                                                                            Node {
                                                                                width: Val::Px(7.5),
                                                                                height: Val::Px(
                                                                                    7.5,
                                                                                ),
                                                                                border: UiRect::all(
                                                                                    Val::Px(0.9),
                                                                                ),
                                                                                border_radius:
                                                                                    BorderRadius::all(
                                                                                        Val::Px(
                                                                                            4.0,
                                                                                        ),
                                                                                    ),
                                                                                ..default()
                                                                            },
                                                                            BackgroundColor(
                                                                                Color::srgba(
                                                                                    0.16, 0.14,
                                                                                    0.12, 0.8,
                                                                                ),
                                                                            ),
                                                                            BorderColor::all(
                                                                                Color::srgba(
                                                                                    0.86, 0.72,
                                                                                    0.44, 0.55,
                                                                                ),
                                                                            ),
                                                                        ));
                                                                    }
                                                                });
                                                            });
                                                        }
                                                    });
                                            };

                                        // Left Wing: Weapon, Robe, Headgear, Bracers
                                        spawn_icon_wing(pd, [0, 1, 2, 3]);

                                        // CENTER STAGE: LIVE 3D ANIMATED ROTATING HM08 HERO STUDIO PREVIEW!
                                        pd.spawn((
                                            Node {
                                                flex_grow: 1.0,
                                                border: UiRect::all(Val::Px(1.5)),
                                                border_radius: BorderRadius::all(Val::Px(4.0)),
                                                overflow: Overflow::clip(),
                                                position_type: PositionType::Relative,
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgba(
                                                0.058, 0.048, 0.040, 1.0,
                                            )),
                                            BorderColor::all(Color::srgba(0.90, 0.76, 0.44, 0.68)),
                                        ))
                                        .with_children(|stage| {
                                            // Real-time 3D RenderTarget::Image of our animated rotating Hero!
                                            stage.spawn((
                                                ImageNode::new(preview.image.clone()),
                                                Node {
                                                    width: Val::Percent(100.0),
                                                    height: Val::Percent(100.0),
                                                    ..default()
                                                },
                                            ));
                                            // Top Overlay Plaque: Hero Identity + Live Combat Power (`战力评分`)
                                            stage
                                                .spawn((
                                                    Node {
                                                        position_type: PositionType::Absolute,
                                                        top: Val::Px(6.0),
                                                        left: Val::Px(8.0),
                                                        right: Val::Px(8.0),
                                                        padding: UiRect::axes(
                                                            Val::Px(8.0),
                                                            Val::Px(4.0),
                                                        ),
                                                        border: UiRect::bottom(Val::Px(1.0)),
                                                        border_radius: BorderRadius::all(Val::Px(
                                                            2.5,
                                                        )),
                                                        flex_direction: FlexDirection::Row,
                                                        justify_content:
                                                            JustifyContent::SpaceBetween,
                                                        align_items: AlignItems::Center,
                                                        ..default()
                                                    },
                                                    BackgroundColor(Color::srgba(
                                                        0.06, 0.05, 0.04, 0.72,
                                                    )),
                                                    BorderColor::all(Color::srgba(
                                                        0.88, 0.74, 0.44, 0.42,
                                                    )),
                                                ))
                                                .with_children(|top| {
                                                    top.spawn((
                                                        DrawerIdentityText,
                                                        Text::new("行者 · 丐帮"),
                                                        font_px(&ui_font, 10.6),
                                                        TextColor(ivory),
                                                    ));
                                                    top.spawn((
                                                        DrawerPowerText,
                                                        Text::new("战力 —"),
                                                        font_px(&ui_font, 10.6),
                                                        TextColor(gold),
                                                    ));
                                                });

                                            // Floating Animated Artistic Skill Emblem Overlay (visible on `武学·心法` tab!)
                                            stage
                                                .spawn((
                                                    DrawerPreviewSkillOverlay,
                                                    Node {
                                                        position_type: PositionType::Absolute,
                                                        right: Val::Px(8.0),
                                                        bottom: Val::Px(28.0),
                                                        width: Val::Px(74.0),
                                                        height: Val::Px(74.0),
                                                        border: UiRect::all(Val::Px(2.0)),
                                                        border_radius: BorderRadius::all(Val::Px(
                                                            38.0,
                                                        )),
                                                        overflow: Overflow::clip(),
                                                        ..default()
                                                    },
                                                    BorderColor::all(gold),
                                                    Visibility::Hidden,
                                                ))
                                                .with_children(|sk| {
                                                    sk.spawn((
                                                        DrawerPreviewSkillImg,
                                                        ImageNode::new(icons.skills[4].clone()),
                                                        Node {
                                                            width: Val::Percent(100.0),
                                                            height: Val::Percent(100.0),
                                                            ..default()
                                                        },
                                                    ));
                                                });

                                            // Bottom Turntable Hint Bar
                                            stage
                                                .spawn((
                                                    Node {
                                                        position_type: PositionType::Absolute,
                                                        bottom: Val::Px(4.0),
                                                        left: Val::Px(8.0),
                                                        right: Val::Px(8.0),
                                                        padding: UiRect::axes(
                                                            Val::Px(6.0),
                                                            Val::Px(2.5),
                                                        ),
                                                        border_radius: BorderRadius::all(Val::Px(
                                                            2.0,
                                                        )),
                                                        justify_content: JustifyContent::Center,
                                                        ..default()
                                                    },
                                                    BackgroundColor(Color::srgba(
                                                        0.06, 0.05, 0.04, 0.68,
                                                    )),
                                                ))
                                                .with_children(|bot| {
                                                    bot.spawn((
                                                        Text::new(
                                                            "实景 3D 动态端详 · [RS] 旋转 · 悬停八器览详",
                                                        ),
                                                        font_px(&ui_font, 9.6),
                                                        TextColor(parchment),
                                                    ));
                                                });
                                        });

                                        // Right Wing: Belt, Boots, Pendant, Codex
                                        spawn_icon_wing(pd, [4, 5, 6, 7]);
                                    });

                                // 2b. RADIANT HOVER / FOCUS INDIVIDUAL ITEM EXPOSITION CARD (`悬停 · 详览浮窗`)
                                left_half
                                    .spawn((
                                        DrawerInspectFrame,
                                        Node {
                                            width: Val::Percent(100.0),
                                            min_height: Val::Px(170.0),
                                            padding: UiRect::axes(Val::Px(12.0), Val::Px(10.0)),
                                            border: UiRect {
                                                left: Val::Px(3.5),
                                                top: Val::Px(1.2),
                                                right: Val::Px(1.2),
                                                bottom: Val::Px(1.2),
                                            },
                                            border_radius: BorderRadius::all(Val::Px(3.5)),
                                            flex_direction: FlexDirection::Column,
                                            row_gap: Val::Px(6.0),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(0.115, 0.096, 0.078, 0.94)),
                                        BorderColor::all(Color::srgba(0.92, 0.78, 0.44, 0.68)),
                                    ))
                                    .with_children(|insp| {
                                        // Top row: Large Radiant Artistic Icon (60×60) + Title / Affixes
                                        insp.spawn(Node {
                                            width: Val::Percent(100.0),
                                            flex_direction: FlexDirection::Row,
                                            column_gap: Val::Px(12.0),
                                            align_items: AlignItems::Center,
                                            ..default()
                                        })
                                        .with_children(|top| {
                                            top.spawn((
                                                Node {
                                                    width: Val::Px(60.0),
                                                    height: Val::Px(60.0),
                                                    border: UiRect::all(Val::Px(1.8)),
                                                    border_radius: BorderRadius::all(Val::Px(3.5)),
                                                    overflow: Overflow::clip(),
                                                    ..default()
                                                },
                                                BorderColor::all(gold),
                                            ))
                                            .with_children(|ic| {
                                                ic.spawn((
                                                    DrawerInspectIcon,
                                                    ImageNode::new(icons.equip[0].clone()),
                                                    Node {
                                                        width: Val::Percent(100.0),
                                                        height: Val::Percent(100.0),
                                                        ..default()
                                                    },
                                                ));
                                            });
                                            top.spawn(Node {
                                                flex_grow: 1.0,
                                                flex_direction: FlexDirection::Column,
                                                row_gap: Val::Px(3.0),
                                                ..default()
                                            })
                                            .with_children(|tx| {
                                                tx.spawn((
                                                    DrawerInspectTitle,
                                                    Text::new(""),
                                                    font_px(&font, 12.2),
                                                    TextColor(gold),
                                                ));
                                                tx.spawn((
                                                    DrawerInspectBody,
                                                    Text::new(""),
                                                    font_px(&ui_font, 10.4),
                                                    TextColor(ivory),
                                                ));
                                            });
                                        });
                                        // Divider
                                        insp.spawn((
                                            Node {
                                                width: Val::Percent(100.0),
                                                height: Val::Px(1.0),
                                                ..default()
                                            },
                                            BackgroundColor(rule_soft),
                                        ));
                                        // Detailed 3-Gem Socket Exposition
                                        insp.spawn((
                                            DrawerInspectGems,
                                            Text::new(""),
                                            font_px(&ui_font, 10.2),
                                            TextColor(Color::srgb(0.62, 0.90, 0.88)),
                                        ));
                                        // Suite Set Synergy & Special Traits Exposition
                                        insp.spawn((
                                            DrawerInspectSynergy,
                                            Text::new(""),
                                            font_px(&ui_font, 10.0),
                                            TextColor(parchment),
                                        ));
                                    });
                            });

                            // Vertical Bamboo-Gold Divider
                            body.spawn((
                                Node {
                                    width: Val::Px(1.0),
                                    ..default()
                                },
                                BackgroundColor(rule),
                            ));

                            // --- RIGHT HALF: Container switching between TLBB Status & Management (Tab 1) vs Radiant Icon Gallery (Tabs 2-6) ---
                            body.spawn(Node {
                                flex_grow: 1.0,
                                flex_direction: FlexDirection::Column,
                                ..default()
                            })
                            .with_children(|right_root| {
                                // RIGHT PANEL A: Authentic Tianlong Babu Right-Side Status Data & Cultivation Management (Tab 1 `人物·装备`)
                                right_root
                                    .spawn((
                                        DrawerStatsPanel,
                                        Node {
                                            width: Val::Percent(100.0),
                                            flex_direction: FlexDirection::Column,
                                            row_gap: Val::Px(10.0),
                                            ..default()
                                        },
                                    ))
                                    .with_children(|st_panel| {
                                        // Section 1: Character Core Status & Four Dimensions (`侠客四维 · 天龙属性`)
                                        st_panel
                                            .spawn((
                                                Node {
                                                    width: Val::Percent(100.0),
                                                    padding: UiRect::axes(
                                                        Val::Px(12.0),
                                                        Val::Px(10.0),
                                                    ),
                                                    border: UiRect::all(Val::Px(1.0)),
                                                    border_radius: BorderRadius::all(Val::Px(3.0)),
                                                    flex_direction: FlexDirection::Column,
                                                    row_gap: Val::Px(6.0),
                                                    ..default()
                                                },
                                                BackgroundColor(card_paper),
                                                BorderColor::all(rule_soft),
                                            ))
                                            .with_children(|sec1| {
                                                sec1.spawn((
                                                    Text::new("人物修为 · 侠客四维与战斗属性"),
                                                    font_px(&font, 11.4),
                                                    TextColor(gold),
                                                ));
                                                sec1.spawn((
                                                    DrawerSummaryStatsText,
                                                    Text::new(""),
                                                    font_px(&ui_font, 10.6),
                                                    TextColor(ivory),
                                                ));
                                                sec1.spawn((
                                                    DrawerAttrText,
                                                    Text::new(""),
                                                    font_px(&ui_font, 10.2),
                                                    TextColor(parchment),
                                                ));
                                            });

                                        // Section 2: Classic Tianlong Babu 4-Element Matrix (`冰 · 火 · 玄 · 毒`)
                                        st_panel
                                            .spawn((
                                                Node {
                                                    width: Val::Percent(100.0),
                                                    padding: UiRect::axes(
                                                        Val::Px(12.0),
                                                        Val::Px(10.0),
                                                    ),
                                                    border: UiRect::all(Val::Px(1.0)),
                                                    border_radius: BorderRadius::all(Val::Px(3.0)),
                                                    flex_direction: FlexDirection::Column,
                                                    row_gap: Val::Px(6.5),
                                                    ..default()
                                                },
                                                BackgroundColor(card_paper),
                                                BorderColor::all(rule_soft),
                                            ))
                                            .with_children(|el| {
                                                el.spawn((
                                                    Text::new("天龙四象属性（冰 · 火 · 玄 · 毒 · 秘境上限 65%）"),
                                                    font_px(&font, 10.2),
                                                    TextColor(gold),
                                                ));
                                                for axis in ElemAxis::ALL {
                                                    let idx = axis as usize;
                                                    let rgb = axis.color_rgb();
                                                    let col = Color::srgb(rgb[0], rgb[1], rgb[2]);
                                                    el.spawn(Node {
                                                        width: Val::Percent(100.0),
                                                        flex_direction: FlexDirection::Column,
                                                        row_gap: Val::Px(2.5),
                                                        ..default()
                                                    })
                                                    .with_children(|er| {
                                                        er.spawn(Node {
                                                            width: Val::Percent(100.0),
                                                            flex_direction: FlexDirection::Row,
                                                            justify_content:
                                                                JustifyContent::SpaceBetween,
                                                            ..default()
                                                        })
                                                        .with_children(|top| {
                                                            top.spawn((
                                                                Text::new(axis.label_zh()),
                                                                font_px(&ui_font, 10.6),
                                                                TextColor(ivory),
                                                            ));
                                                            top.spawn((
                                                                DrawerElemNums(idx),
                                                                Text::new(""),
                                                                font_px(&ui_font, 10.0),
                                                                TextColor(parchment),
                                                            ));
                                                        });
                                                        er.spawn((
                                                            Node {
                                                                width: Val::Percent(100.0),
                                                                height: Val::Px(4.0),
                                                                border_radius: BorderRadius::all(
                                                                    Val::Px(2.0),
                                                                ),
                                                                overflow: Overflow::clip(),
                                                                ..default()
                                                            },
                                                            BackgroundColor(Color::srgba(
                                                                0.0, 0.0, 0.0, 0.48,
                                                            )),
                                                        ))
                                                        .with_children(|tr| {
                                                            tr.spawn((
                                                                DrawerElemBar(idx),
                                                                Node {
                                                                    width: Val::Percent(25.0),
                                                                    height: Val::Percent(100.0),
                                                                    ..default()
                                                                },
                                                                BackgroundColor(col),
                                                            ));
                                                        });
                                                    });
                                                }
                                            });

                                        // Section 3: 4 Menpai Heart-Methods (`门派心法 · 实战悟道`)
                                        st_panel
                                            .spawn((
                                                Node {
                                                    width: Val::Percent(100.0),
                                                    padding: UiRect::axes(
                                                        Val::Px(12.0),
                                                        Val::Px(10.0),
                                                    ),
                                                    border: UiRect::all(Val::Px(1.0)),
                                                    border_radius: BorderRadius::all(Val::Px(3.0)),
                                                    flex_direction: FlexDirection::Column,
                                                    row_gap: Val::Px(6.5),
                                                    ..default()
                                                },
                                                BackgroundColor(card_paper),
                                                BorderColor::all(rule_soft),
                                            ))
                                            .with_children(|ml| {
                                                ml.spawn((
                                                    Text::new("门派心法修炼（实战自动悟道晋重）"),
                                                    font_px(&font, 10.2),
                                                    TextColor(gold),
                                                ));
                                                for idx in 0..4usize {
                                                    ml.spawn(Node {
                                                        width: Val::Percent(100.0),
                                                        flex_direction: FlexDirection::Column,
                                                        row_gap: Val::Px(2.5),
                                                        ..default()
                                                    })
                                                    .with_children(|mnode| {
                                                        mnode
                                                            .spawn(Node {
                                                                width: Val::Percent(100.0),
                                                                flex_direction: FlexDirection::Row,
                                                                justify_content:
                                                                    JustifyContent::SpaceBetween,
                                                                ..default()
                                                            })
                                                            .with_children(|head| {
                                                                head.spawn((
                                                                    DrawerManualTitle(idx),
                                                                    Text::new(""),
                                                                    font_px(&ui_font, 10.6),
                                                                    TextColor(ivory),
                                                                ));
                                                                head.spawn((
                                                                    DrawerManualMeta(idx),
                                                                    Text::new(""),
                                                                    font_px(&ui_font, 9.8),
                                                                    TextColor(gold),
                                                                ));
                                                            });
                                                        mnode
                                                            .spawn((
                                                                Node {
                                                                    width: Val::Percent(100.0),
                                                                    height: Val::Px(3.4),
                                                                    ..default()
                                                                },
                                                                BackgroundColor(Color::srgba(
                                                                    0.0, 0.0, 0.0, 0.48,
                                                                )),
                                                            ))
                                                            .with_children(|tr| {
                                                                tr.spawn((
                                                                    DrawerManualBar(idx),
                                                                    Node {
                                                                        width: Val::Percent(40.0),
                                                                        height: Val::Percent(100.0),
                                                                        ..default()
                                                                    },
                                                                    BackgroundColor(gold),
                                                                ));
                                                            });
                                                    });
                                                }
                                            });

                                        // Section 4: Artisan Cultivation & Equipment Management Seals (`工坊与修为管理`)
                                        st_panel
                                            .spawn((
                                                Node {
                                                    width: Val::Percent(100.0),
                                                    padding: UiRect::axes(
                                                        Val::Px(12.0),
                                                        Val::Px(9.0),
                                                    ),
                                                    border: UiRect::all(Val::Px(1.0)),
                                                    border_radius: BorderRadius::all(Val::Px(3.0)),
                                                    flex_direction: FlexDirection::Column,
                                                    row_gap: Val::Px(7.0),
                                                    ..default()
                                                },
                                                BackgroundColor(Color::srgba(
                                                    0.11, 0.092, 0.076, 0.90,
                                                )),
                                                BorderColor::all(rule_soft),
                                            ))
                                            .with_children(|mgmt| {
                                                mgmt.spawn(Node {
                                                    width: Val::Percent(100.0),
                                                    flex_direction: FlexDirection::Row,
                                                    justify_content: JustifyContent::SpaceBetween,
                                                    column_gap: Val::Px(6.0),
                                                    ..default()
                                                })
                                                .with_children(|btns| {
                                                    for (code, lbl) in [
                                                        (0u8, "U · 易装换袍"),
                                                        (1, "B · 经脉调息"),
                                                        (2, "装备 G · 重铸"),
                                                        (3, "灵玉 H · 合玉"),
                                                        (10, "装备 O · 锻兵"),
                                                        (9, "P · 切换门派"),
                                                    ] {
                                                        btns.spawn((
                                                            DrawerActionBtn(code),
                                                            Node {
                                                                flex_grow: 1.0,
                                                                padding: UiRect::axes(
                                                                    Val::Px(6.0),
                                                                    Val::Px(5.5),
                                                                ),
                                                                border: UiRect::all(Val::Px(1.0)),
                                                                border_radius: BorderRadius::all(
                                                                    Val::Px(2.5),
                                                                ),
                                                                justify_content:
                                                                    JustifyContent::Center,
                                                                align_items: AlignItems::Center,
                                                                ..default()
                                                            },
                                                            BackgroundColor(badge_bg),
                                                            BorderColor::all(Color::srgba(
                                                                0.88, 0.74, 0.44, 0.48,
                                                            )),
                                                        ))
                                                        .with_children(|b| {
                                                            b.spawn((
                                                                Text::new(lbl),
                                                                font_px(&ui_font, 9.8),
                                                                TextColor(gold),
                                                            ));
                                                        });
                                                    }
                                                });
                                                mgmt.spawn((
                                                    DrawerSatchelText,
                                                    Text::new(""),
                                                    font_px(&ui_font, 9.8),
                                                    TextColor(parchment),
                                                ));
                                            });
                                    });

                                // RIGHT PANEL B: Radiant Artistic-Icon Gallery (Tabs 2–6: 武学·心法 / 行囊·百宝 / 灵玉·镶嵌 / 奇珍·博物 / 行旅·百业)
                                right_root
                                    .spawn((
                                        DrawerGalleryPanel,
                                        Node {
                                            width: Val::Percent(100.0),
                                            display: Display::None,
                                            flex_direction: FlexDirection::Column,
                                            row_gap: Val::Px(6.0),
                                            ..default()
                                        },
                                    ))
                                    .with_children(|c3| {
                                        c3.spawn(Node {
                                            width: Val::Percent(100.0),
                                            flex_direction: FlexDirection::Row,
                                            justify_content: JustifyContent::SpaceBetween,
                                            align_items: AlignItems::Center,
                                            margin: UiRect::bottom(Val::Px(2.0)),
                                            ..default()
                                        })
                                        .with_children(|th| {
                                            th.spawn((
                                                DrawerRightSub,
                                                Text::new(""),
                                                font_px(&font, 11.8),
                                                TextColor(gold),
                                            ));
                                            th.spawn((
                                                Text::new("悬停详览 · [F11] 中/EN"),
                                                font_px(&ui_font, 9.8),
                                                TextColor(muted),
                                                TextLayout::new(Justify::Right, LineBreak::NoWrap),
                                            ));
                                        });

                                        for idx in 0..VISIBLE_ROWS {
                                            c3.spawn((
                                                DrawerRowBtn(idx),
                                                Node {
                                                    width: Val::Percent(100.0),
                                                    min_height: Val::Px(54.0),
                                                    padding: UiRect::axes(
                                                        Val::Px(9.0),
                                                        Val::Px(5.5),
                                                    ),
                                                    border: UiRect {
                                                        left: Val::Px(3.0),
                                                        top: Val::Px(1.0),
                                                        right: Val::Px(1.0),
                                                        bottom: Val::Px(1.0),
                                                    },
                                                    border_radius: BorderRadius::all(Val::Px(3.0)),
                                                    flex_direction: FlexDirection::Row,
                                                    align_items: AlignItems::Center,
                                                    column_gap: Val::Px(10.0),
                                                    ..default()
                                                },
                                                BackgroundColor(card_paper),
                                                BorderColor::all(rule_soft),
                                            ))
                                            .with_children(|row| {
                                                // Painted Artistic Icon (`40×40`) for EVERY Skill / Bag / Gem / Curio / Life Card!
                                                row.spawn((
                                                    Node {
                                                        width: Val::Px(40.0),
                                                        height: Val::Px(40.0),
                                                        border: UiRect::all(Val::Px(1.2)),
                                                        border_radius: BorderRadius::all(Val::Px(
                                                            3.0,
                                                        )),
                                                        overflow: Overflow::clip(),
                                                        ..default()
                                                    },
                                                    BorderColor::all(Color::srgba(
                                                        0.88, 0.74, 0.44, 0.56,
                                                    )),
                                                ))
                                                .with_children(|ic| {
                                                    ic.spawn((
                                                        DrawerRowIcon(idx),
                                                        ImageNode::new(icons.skills[idx].clone()),
                                                        Node {
                                                            width: Val::Percent(100.0),
                                                            height: Val::Percent(100.0),
                                                            ..default()
                                                        },
                                                    ));
                                                });
                                                row.spawn(Node {
                                                    flex_grow: 1.0,
                                                    flex_direction: FlexDirection::Column,
                                                    row_gap: Val::Px(2.0),
                                                    ..default()
                                                })
                                                .with_children(|tx| {
                                                    tx.spawn((
                                                        DrawerRowTitle(idx),
                                                        Text::new(""),
                                                        font_px(&ui_font, 11.2),
                                                        TextColor(ivory),
                                                    ));
                                                    tx.spawn((
                                                        DrawerRowMeta(idx),
                                                        Text::new(""),
                                                        font_px(&ui_font, 9.8),
                                                        TextColor(parchment),
                                                    ));
                                                });
                                            });
                                        }
                                    });
                            });
                        });

                    // 3. BOTTOM LACQUER SCROLL ROLLER: 100% CONTROLLER-FIRST LEGEND
                    scroll
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::axes(Val::Px(20.0), Val::Px(7.5)),
                                border: UiRect::top(Val::Px(1.5)),
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(lacquer_roller),
                            BorderColor::all(Color::srgba(0.88, 0.74, 0.44, 0.50)),
                        ))
                        .with_children(|ftr| {
                            ftr.spawn((
                                Text::new(
                                    "[LB/RB] 切换卷轴  ·  [十字键] 八器择格  ·  [RS] 旋转3D侠像  ·  [A] 执行/续写行纪  ·  [X] 重铸/升玉  ·  [F11] 中/EN切换  ·  [B/C] 归鞘",
                                ),
                                font_px(&ui_font, 9.8),
                                TextColor(parchment),
                            ));
                            ftr.spawn((
                                Text::new("魂献三页 · 法环御器 · 味圣行纪"),
                                font_px(&ui_font, 9.8),
                                TextColor(gold),
                            ));
                        });
                });
        });
}

/// Processes live mouse HOVER (updating the Radiant Exposition Card immediately!) AND clicks inside the menu.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn handle_character_drawer_clicks(
    mouse: Res<ButtonInput<MouseButton>>,
    win_q: Query<&Window, With<PrimaryWindow>>,
    sim_res: Res<SimRes>,
    mut drawer: ResMut<CharacterDrawerState>,
    mut pending: ResMut<PendingUiIntent>,
    tab_q: Query<(&ComputedNode, &UiGlobalTransform, &DrawerTabBtn)>,
    act_q: Query<(&ComputedNode, &UiGlobalTransform, &DrawerActionBtn)>,
    pd_q: Query<(&ComputedNode, &UiGlobalTransform, &DrawerPaperdollCard)>,
    row_q: Query<(&ComputedNode, &UiGlobalTransform, &DrawerRowBtn)>,
) {
    if !drawer.open || pending.map_open {
        drawer.hovered_slot = None;
        drawer.hovered_row = None;
        return;
    }
    let Ok(win) = win_q.single() else {
        return;
    };
    let Some(cursor) = win.cursor_position() else {
        return;
    };
    let phys_cursor = cursor * win.scale_factor();

    // Live Hover tracking for instant *Tianlong Babu* item/gem/skill exposition!
    drawer.hovered_slot = None;
    for (node, tf, card) in &pd_q {
        if node.contains_point(*tf, phys_cursor) {
            drawer.hovered_slot = Some(card.0.min(EQUIP_SLOT_COUNT - 1));
            break;
        }
    }
    drawer.hovered_row = None;
    if drawer.tab != DrawerTab::Equipped {
        for (node, tf, btn) in &row_q {
            if node.contains_point(*tf, phys_cursor) {
                drawer.hovered_row = Some(btn.0);
                break;
            }
        }
    }

    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }

    for (node, tf, btn) in &tab_q {
        if node.contains_point(*tf, phys_cursor) {
            drawer.tab = btn.0;
            drawer.focused_row = 0;
            return;
        }
    }
    for (node, tf, card) in &pd_q {
        if node.contains_point(*tf, phys_cursor) {
            drawer.selected_slot = card.0.min(EQUIP_SLOT_COUNT - 1);
            return;
        }
    }
    for (node, tf, btn) in &act_q {
        if node.contains_point(*tf, phys_cursor) {
            match btn.0 {
                0 => pending.cycle_uniform = true,
                1 => pending.cycle_meridian = true,
                2 => pending.reforge_slot = Some(drawer.selected_slot as u8),
                3 => pending.fuse_jades = true,
                4 => pending.reset_raids = true,
                5 => pending.save_snapshot = true,
                6 => pending.load_snapshot = true,
                7 => pending.cycle_save_slot = true,
                8 => pending.salvage_focused_stash = true,
                9 => pending.cycle_menpai = true,
                10 => pending.ore_forge_slot = Some(drawer.selected_slot as u8),
                11 => pending.cycle_locale = true,
                _ => {}
            }
            return;
        }
    }
    if drawer.tab != DrawerTab::Equipped {
        for (node, tf, btn) in &row_q {
            if !node.contains_point(*tf, phys_cursor) {
                continue;
            }
            drawer.focused_row = btn.0;
            trigger_drawer_row_action(&sim_res.0, &mut drawer, &mut pending, btn.0);
            return;
        }
    }
}

/// Executes the primary contextual action (`[A]` or Left-Click) on row `row_idx` of the active tab.
pub fn trigger_drawer_row_action(
    sim: &jianghu_sim::SimWorld,
    drawer: &mut CharacterDrawerState,
    pending: &mut PendingUiIntent,
    row_idx: usize,
) {
    let build = &sim.hero_build;
    match drawer.tab {
        DrawerTab::Equipped if row_idx < EQUIP_SLOT_COUNT => {
            drawer.selected_slot = row_idx;
        }
        DrawerTab::Skills => {
            if row_idx == 0 {
                pending.cycle_menpai = true;
            } else {
                pending.cycle_meridian = true;
            }
        }
        DrawerTab::Stash if row_idx < build.stash_gear.len() => {
            let real_idx = build.stash_gear.len() - 1 - row_idx;
            pending.equip_stash_idx = Some(real_idx as u8);
        }
        DrawerTab::Gems if row_idx < build.spare_jades.len() => {
            let real_idx = build.spare_jades.len() - 1 - row_idx;
            let slot = drawer.selected_slot.min(EQUIP_SLOT_COUNT - 1);
            let sock = build.gear[slot]
                .sockets
                .iter()
                .position(|g| g.is_empty())
                .unwrap_or(0)
                .min(MAX_JADE_SOCKETS - 1);
            pending.swap_inlay = Some((slot as u8, sock as u8, real_idx as u8));
        }
        DrawerTab::Gastronomy => {
            // 8 flagship Northern Song dishes spanning all 6 categories (`珍馐/面食/小食/细点/美酒/香饮`)!
            const FEATURED_DISHES: [u8; 8] = [0, 1, 8, 10, 14, 20, 30, 31];
            let did = FEATURED_DISHES[row_idx.min(7)];
            let vessel = jianghu_sim::SONG_MENU[did as usize].ideal_vessel as u8;
            pending.cook_song_dish = Some((did, vessel));
        }
        DrawerTab::Life => match row_idx {
            1 => pending.travel_region = Some(sim.active_region.next() as u8),
            2 | 3 => {
                let mat = pick_top_arbitrage_material(
                    &build.pantry,
                    sim.active_region as u8,
                    sim.daily_market_flux_bps,
                    row_idx - 2,
                );
                if let Some(m) = mat {
                    pending.sell_material = Some(m as u8);
                }
            }
            4 => pending.cook_recipe = Some(RecipeId::SteamedCarp as u8),
            5 => pending.cook_recipe = Some(RecipeId::ReishiElixir as u8),
            6 => pending.cook_recipe = Some(RecipeId::GinsengHotpot as u8),
            7 => pending.ore_forge_slot = Some(drawer.selected_slot as u8),
            _ => {}
        },
        DrawerTab::Biopic => {
            let bio = &sim.biopic;
            let code = match row_idx {
                0 => 255, // Auto-Advance Next Biopic Chapter
                1 => 0,   // Train Brigade & 10 Instrumental Means
                2 => {
                    let nf = (0..8u8)
                        .find(|&f| (bio.frontiers_conquered_mask & (1 << f)) == 0)
                        .unwrap_or(0);
                    1 + nf
                }
                3 => {
                    let nv = (0..4u8)
                        .find(|&v| (bio.vaults_raided_mask & (1 << v)) == 0)
                        .unwrap_or(0);
                    10 + nv
                }
                4 => 20, // Romance, Marriage & Power Web
                5 => 21, // Decadent Banquet Trial
                _ => 22, // Bergson Creative Evolution Synthesis
            };
            pending.biopic_action = Some(code);
        }
        _ => {}
    }
}

fn pick_top_arbitrage_material(
    pantry: &jianghu_core::HeroPantry,
    region_u8: u8,
    flux_bps: u16,
    rank: usize,
) -> Option<MaterialKind> {
    let mut items: Vec<(u32, MaterialKind)> = MaterialKind::ALL
        .iter()
        .copied()
        .filter(|&k| pantry.counts[k as usize] > 0)
        .map(|k| (k.regional_price_wen(region_u8, flux_bps), k))
        .collect();
    items.sort_by_key(|b| std::cmp::Reverse(b.0));
    items.get(rank).map(|&(_, k)| k)
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct PaperdollCtx<'w> {
    time: Res<'w, Time>,
    sim_res: Res<'w, SimRes>,
    locale: Res<'w, crate::hud::ActiveUiLocale>,
    drawer: Res<'w, CharacterDrawerState>,
    icons: Res<'w, WuxiaIconAtlas>,
}

/// Updates the 8 Radiant Equipment Paperdoll Icon Tiles, pulsing rarity borders, 24 live colored
/// Gem Socket Pips, animated skill-emblem overlay, and the Radiant Hover/Focus Exposition Card!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_character_paperdoll(
    ctx: PaperdollCtx,
    mut card_q: Query<
        (&DrawerPaperdollCard, &mut BackgroundColor, &mut BorderColor),
        (
            Without<DrawerPaperdollGemPip>,
            Without<DrawerPaperdollIconFrame>,
            Without<DrawerInspectFrame>,
            Without<DrawerPreviewSkillOverlay>,
        ),
    >,
    mut icon_frame_q: Query<
        (&DrawerPaperdollIconFrame, &mut BorderColor),
        (
            Without<DrawerPaperdollCard>,
            Without<DrawerPaperdollGemPip>,
            Without<DrawerInspectFrame>,
            Without<DrawerPreviewSkillOverlay>,
        ),
    >,
    mut slot_q: Query<
        (&DrawerPaperdollSlotText, &mut Text, &mut TextColor),
        (
            Without<DrawerInspectTitle>,
            Without<DrawerInspectBody>,
            Without<DrawerInspectGems>,
            Without<DrawerInspectSynergy>,
        ),
    >,
    mut pip_q: Query<
        (
            &DrawerPaperdollGemPip,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        (
            Without<DrawerPaperdollCard>,
            Without<DrawerPaperdollIconFrame>,
            Without<DrawerInspectFrame>,
            Without<DrawerPreviewSkillOverlay>,
        ),
    >,
    mut sk_ov_q: Query<
        (&mut Visibility, &mut BorderColor),
        (
            With<DrawerPreviewSkillOverlay>,
            Without<DrawerPaperdollCard>,
            Without<DrawerPaperdollIconFrame>,
            Without<DrawerPaperdollGemPip>,
            Without<DrawerInspectFrame>,
        ),
    >,
    mut sk_img_q: Query<&mut ImageNode, (With<DrawerPreviewSkillImg>, Without<DrawerInspectIcon>)>,
    mut insp_frame_q: Query<
        &mut BorderColor,
        (
            With<DrawerInspectFrame>,
            Without<DrawerPaperdollCard>,
            Without<DrawerPaperdollIconFrame>,
            Without<DrawerPaperdollGemPip>,
            Without<DrawerPreviewSkillOverlay>,
        ),
    >,
    mut insp_icon_q: Query<
        &mut ImageNode,
        (With<DrawerInspectIcon>, Without<DrawerPreviewSkillImg>),
    >,
    mut insp_title_q: Query<
        (&mut Text, &mut TextColor),
        (
            With<DrawerInspectTitle>,
            Without<DrawerPaperdollSlotText>,
            Without<DrawerInspectBody>,
            Without<DrawerInspectGems>,
            Without<DrawerInspectSynergy>,
        ),
    >,
    mut insp_body_q: Query<
        &mut Text,
        (
            With<DrawerInspectBody>,
            Without<DrawerPaperdollSlotText>,
            Without<DrawerInspectTitle>,
            Without<DrawerInspectGems>,
            Without<DrawerInspectSynergy>,
        ),
    >,
    mut insp_gems_q: Query<
        &mut Text,
        (
            With<DrawerInspectGems>,
            Without<DrawerPaperdollSlotText>,
            Without<DrawerInspectTitle>,
            Without<DrawerInspectBody>,
            Without<DrawerInspectSynergy>,
        ),
    >,
    mut insp_syn_q: Query<
        &mut Text,
        (
            With<DrawerInspectSynergy>,
            Without<DrawerPaperdollSlotText>,
            Without<DrawerInspectTitle>,
            Without<DrawerInspectBody>,
            Without<DrawerInspectGems>,
        ),
    >,
) {
    let PaperdollCtx {
        time,
        sim_res,
        locale,
        drawer,
        icons,
    } = ctx;
    if !drawer.open {
        return;
    }
    let sim = &sim_res.0;
    let build = &sim.hero_build;
    let t_sec = time.elapsed_secs();
    let active_slot = drawer
        .hovered_slot
        .unwrap_or(drawer.selected_slot)
        .min(EQUIP_SLOT_COUNT - 1);

    // 1. Radiant animated Paperdoll tiles + pulsing rarity glow
    for (card, mut bg, mut border) in &mut card_q {
        let g = &build.gear[card.0];
        let rgb = g.rarity.color_rgb();
        let focused = card.0 == active_slot;
        let pulse = 0.5 + 0.5 * (t_sec * 3.4 + card.0 as f32 * 0.7).sin();
        bg.0 = if focused {
            Color::srgba(0.24, 0.19, 0.13, 0.96)
        } else {
            Color::srgba(0.13, 0.11, 0.09, 0.90)
        };
        *border = if focused {
            BorderColor::all(Color::srgba(0.99, 0.85, 0.42, 0.85 + 0.15 * pulse))
        } else {
            BorderColor::all(Color::srgba(rgb[0], rgb[1], rgb[2], 0.38 + 0.24 * pulse))
        };
    }
    for (fr, mut border) in &mut icon_frame_q {
        let g = &build.gear[fr.0];
        let rgb = g.rarity.color_rgb();
        let pulse = 0.5 + 0.5 * (t_sec * 4.0 + fr.0 as f32 * 0.9).sin();
        *border = BorderColor::all(Color::srgba(
            (rgb[0] + 0.18 * pulse).min(1.0),
            (rgb[1] + 0.16 * pulse).min(1.0),
            (rgb[2] + 0.12 * pulse).min(1.0),
            0.88,
        ));
    }
    for (st, mut txt, mut col) in &mut slot_q {
        let g = &build.gear[st.0];
        let rgb = g.rarity.color_rgb();
        txt.0 = format!("{} {}★", g.slot.label_zh(), g.stars);
        col.0 = Color::srgb(
            (rgb[0] * 0.68 + 0.32).min(1.0),
            (rgb[1] * 0.68 + 0.32).min(1.0),
            (rgb[2] * 0.68 + 0.32).min(1.0),
        );
    }
    for (pip, mut bg, mut border) in &mut pip_q {
        let gem = build.gear[pip.0].sockets[pip.1];
        bg.0 = jade_gem_color(gem.kind);
        *border = if gem.is_empty() {
            BorderColor::all(Color::srgba(0.75, 0.64, 0.44, 0.34))
        } else {
            BorderColor::all(Color::srgba(0.99, 0.90, 0.58, 0.96))
        };
    }

    // 2. Animated Artistic Skill / Gastronomy Emblem Overlay on the 3D Hero Stage
    let focus_row = drawer
        .hovered_row
        .unwrap_or(drawer.focused_row)
        .min(VISIBLE_ROWS - 1);
    if let Ok((mut vis, mut border)) = sk_ov_q.single_mut() {
        if matches!(drawer.tab, DrawerTab::Skills | DrawerTab::Gastronomy) {
            *vis = Visibility::Inherited;
            let pulse = 0.5 + 0.5 * (t_sec * 4.2).sin();
            *border = BorderColor::all(Color::srgba(0.98, 0.82, 0.36, 0.72 + 0.28 * pulse));
        } else {
            *vis = Visibility::Hidden;
        }
    }
    if let Ok(mut img) = sk_img_q.single_mut() {
        if drawer.tab == DrawerTab::Skills {
            img.image = icons.skills[focus_row % icons.skills.len()].clone();
        } else if drawer.tab == DrawerTab::Gastronomy {
            const FEATURED_CATS: [usize; 8] = [0, 0, 1, 1, 2, 3, 4, 5];
            img.image = icons.gastro[FEATURED_CATS[focus_row.min(7)]].clone();
        }
    }

    // 3. Radiant Hover / Focus Individual Item Exposition Card (1M+ ItemDna + Supply Chain + Gems + Suite Synergy + Gastronomy!)
    let (insp_handle, insp_col, title_str, body_str, gems_str, syn_str) = if drawer
        .hovered_slot
        .is_some()
        || drawer.tab == DrawerTab::Equipped
    {
        let g = &build.gear[active_slot];
        let ax = ElemAxis::from_u8(g.affixes.elem_axis);
        let rgb = g.rarity.color_rgb();
        let dna_desc = g.dna.describe();
        let trace = sim.trade_supply.trace_item_supply(g.dna);
        let sock_desc: Vec<String> = g
            .sockets
            .iter()
            .enumerate()
            .map(|(si, j)| {
                if j.is_empty() {
                    format!("{}孔:○空槽", si + 1)
                } else {
                    format!("{}孔:●{}", si + 1, j.label_short())
                }
            })
            .collect();
        let suit_zh = build.suit_summary_zh();
        let suit_cnt = build.active_set_bonuses().len();
        (
            icons.equip[active_slot].clone(),
            Color::srgb(rgb[0], rgb[1], rgb[2]),
            format!(
                "［{}］{}  {}  （{} · {}）",
                g.rarity.label_zh(),
                g.name_zh,
                "★".repeat(g.stars as usize),
                dna_desc.engraving_zh,
                dna_desc.catalog_code,
            ),
            format!(
                "传承:{} · 材质:{}/{} · 气血+{} {}攻+{:.1}% 减抗+{:.1}% 会心+{:.1}%",
                dna_desc.lineage_zh,
                dna_desc.material_zh,
                dna_desc.temper_zh,
                g.affixes.hp_flat,
                ax.label_zh(),
                g.affixes.elem_atk_bps as f32 / 100.0,
                g.affixes.shred_bps as f32 / 100.0,
                g.affixes.crit_bps as f32 / 100.0,
            ),
            format!(
                "三孔灵玉: {}  |  物源溯源: {}",
                sock_desc.join(" "),
                trace.chain_summary_zh
            ),
            format!(
                "套装共鸣: {}({}条) · 6,710万图谱库 · 料价 {}文({:.2}×)",
                suit_zh,
                suit_cnt,
                trace.dynamic_material_price_wen,
                f32::from(trace.price_index_bps) / 10_000.0,
            ),
        )
    } else if drawer.tab == DrawerTab::Biopic {
        let bio = &sim.biopic;
        let loc = locale.0;
        let latest_ep = bio.epiphanies.last();
        let title_s = match loc {
            jianghu_core::UiLocale::En => format!(
                "Culinary Master Biopic · {} (Divine {}% · Conatus {}%)",
                bio.current_act.title_en(),
                bio.divine_guidance_bps / 100,
                bio.conatus_power_bps / 100,
            ),
            jianghu_core::UiLocale::Bilingual => format!(
                "《味圣行纪》{} · {} ({}%)",
                bio.current_act.title_zh(),
                bio.current_act.title_en(),
                bio.conatus_power_bps / 100,
            ),
            jianghu_core::UiLocale::Zh => format!(
                "《味圣行纪 · 庖丁化境》{} · 天启{}% · 努力(Conatus){}%",
                bio.current_act.title_zh(),
                bio.divine_guidance_bps / 100,
                bio.conatus_power_bps / 100,
            ),
        };
        let body_s = match loc {
            jianghu_core::UiLocale::En => bio.last_chronicle_en.clone(),
            jianghu_core::UiLocale::Bilingual => {
                format!("{} | {}", bio.last_chronicle_zh, bio.last_chronicle_en)
            }
            jianghu_core::UiLocale::Zh => bio.last_chronicle_zh.clone(),
        };
        let cone_s = match loc {
            jianghu_core::UiLocale::En => format!(
                "Bergson Memory Cone: {} layers · Durée {}bps · Spinoza Affect: {} · Envy {}%",
                bio.memory_cone.len(),
                bio.duree_depth_bps,
                bio.dominant_affect.label_en(),
                bio.rival_envy_pressure / 100,
            ),
            _ => format!(
                "柏格森记忆圆锥: {}层 · 绵延(Durée){}bps · 斯宾诺莎情动:{} · 嫉火{}%",
                bio.memory_cone.len(),
                bio.duree_depth_bps,
                bio.dominant_affect.label_zh(),
                bio.rival_envy_pressure / 100,
            ),
        };
        let ep_s = if let Some(ep) = latest_ep {
            match loc {
                jianghu_core::UiLocale::En => format!(
                    "Creative Evolution Dish: {} [#{:08x}] · Joy {}bps",
                    ep.title_en, ep.epiphany_hash as u32, ep.conatus_joy_bps
                ),
                _ => format!(
                    "创造进化绝味: {} [#{:08x}] · 欢悦 {}bps",
                    ep.title_zh, ep.epiphany_hash as u32, ep.conatus_joy_bps
                ),
            }
        } else {
            bio.current_act.cinema_motif(loc)
        };
        (
            icons.biopic[focus_row % icons.biopic.len()].clone(),
            Color::srgb(0.98, 0.80, 0.36),
            title_s,
            body_s,
            cone_s,
            ep_s,
        )
    } else if drawer.tab == DrawerTab::Life {
        let n = sim.desiring_residents.len().max(1);
        let valid = sim
            .desiring_decisions
            .iter()
            .filter(|d| d.commonsense_valid)
            .count();
        let mean_con = sim
            .desiring_residents
            .iter()
            .map(|r| u32::from(r.conatus_bps))
            .sum::<u32>()
            / (n as u32 * 100);
        let mean_dig = sim
            .desiring_residents
            .iter()
            .map(|r| u32::from(r.couture_dignity_bps))
            .sum::<u32>()
            / (n as u32 * 100);
        let mut drv_counts = [0u16; jianghu_sim::PsychicDriverKind::COUNT];
        for d in &sim.desiring_decisions {
            drv_counts[d.driver as usize] += 1;
        }
        let (top_i, top_c) = drv_counts
            .iter()
            .enumerate()
            .max_by_key(|&(_, &c)| c)
            .map_or((5, 0), |(i, &c)| (i, c));
        let top_drv = match top_i {
            0 => jianghu_sim::PsychicDriverKind::LeibnizLockeSontag,
            1 => jianghu_sim::PsychicDriverKind::LacanZizekObjetA,
            2 => jianghu_sim::PsychicDriverKind::BergsonMemoryCone,
            3 => jianghu_sim::PsychicDriverKind::FreudSublimation,
            4 => jianghu_sim::PsychicDriverKind::FoucaultCareOfSelf,
            5 => jianghu_sim::PsychicDriverKind::SpinozaHegelConatus,
            _ => jianghu_sim::PsychicDriverKind::NietzscheExistential,
        };
        let ont = &sim.ontology_supply;
        match locale.0 {
            jianghu_core::UiLocale::En => (
                icons.biopic[7].clone(),
                Color::srgb(0.46, 0.92, 0.80),
                format!("M45 Living ({valid}/{n}) & M48 6-Layer Ontology Supply (0 Bullwhip)"),
                format!(
                    "13-Thinker Desiring: Mean Conatus {mean_con}% · Couture Dignity {mean_dig}% · Lead Driver: {} ({top_c}/{n}).",
                    top_drv.name_en(),
                ),
                format!(
                    "M48 Supply DAG: 12 Corridors -> 24 Raws -> 10 Stations -> 24 Substrates -> 48 Supplies | In-Transit: {} · Delivered: {} · Crafted: {} · Bullwhip: {}",
                    ont.in_transit.len(),
                    ont.total_shipments_delivered,
                    ont.total_crafted_finished,
                    ont.total_bullwhip_overshoots,
                ),
                format!(
                    "Trade Balance {:+} Wen · Commercial Tax {} Wen · Weather: {}",
                    sim.trade_supply.trade_balance_wen(),
                    sim.trade_supply.commercial_tax_treasury_wen,
                    sim.life_sim.weather.label_zh(),
                ),
            ),
            jianghu_core::UiLocale::Bilingual => (
                icons.biopic[7].clone(),
                Color::srgb(0.46, 0.92, 0.80),
                format!("【自驱民生 M45 ({valid}/{n}) × 百工本体 M48 · Living & Supply DAG】"),
                format!(
                    "十三哲欲望函数：均努力 Conatus {mean_con}% · 国风雅韵 Dignity {mean_dig}% · 主导驱力 {} ({}/{top_c}人)。",
                    top_drv.name_zh(),
                    top_drv.name_en(),
                ),
                format!(
                    "六层本体补给网：12道→24原材→10工坊→24半成品→48品类 | 在途 {}批 · 交付 {} · 成器 {} · 牛鞭越限 {}",
                    ont.in_transit.len(),
                    ont.total_shipments_delivered,
                    ont.total_crafted_finished,
                    ont.total_bullwhip_overshoots,
                ),
                format!(
                    "商贸顺差 {:+}文 · 熙宁商税 {}文 · 市井风闻：{}",
                    sim.trade_supply.trade_balance_wen(),
                    sim.trade_supply.commercial_tax_treasury_wen,
                    sim.life_sim.latest_gossip_zh,
                ),
            ),
            jianghu_core::UiLocale::Zh => (
                icons.biopic[7].clone(),
                Color::srgb(0.46, 0.92, 0.80),
                format!("【自驱民生 ({valid}/{n}合常理) × 六层物产本体 · 零牛鞭补给网】"),
                format!(
                    "十三哲欲望函数：均努力(Conatus) {mean_con}% · 国风雅韵 {mean_dig}% · 当下主导驱力【{}】({top_c}人)。",
                    top_drv.name_zh(),
                ),
                format!(
                    "六层本体网络：12商道→24原材→10工坊→24中材→48成品 | 在途 {}批 · 累计交付 {} · 造器 {} · 牛鞭越限 {}",
                    ont.in_transit.len(),
                    ont.total_shipments_delivered,
                    ont.total_crafted_finished,
                    ont.total_bullwhip_overshoots,
                ),
                format!(
                    "商贸顺差 {:+}文 · 熙宁商税 {}文 · 市井风闻：{}",
                    sim.trade_supply.trade_balance_wen(),
                    sim.trade_supply.commercial_tax_treasury_wen,
                    sim.life_sim.latest_gossip_zh,
                ),
            ),
        }
    } else if drawer.tab == DrawerTab::Surveys {
        let pack = jianghu_core::UnifiedSurveyPack::canonical();
        let cal = sim.survey_runtime.evaluate_calibration(
            &sim.gastronomy,
            &sim.life_sim,
            &sim.trade_supply,
            &sim.society,
        );
        let prov = pack
            .provenance_sources
            .get(focus_row.min(5))
            .map(|p| p.citation.as_str())
            .unwrap_or("M40 六维实测与史志总库");
        let chk = cal.checks.get(focus_row.min(5));
        (
            icons.misc[focus_row % icons.misc.len()].clone(),
            Color::srgb(0.46, 0.90, 0.84),
            format!(
                "【M40 现实实测与史志总库】第{}维 · {} ({}/6 PASS · {:.0}分)",
                focus_row.min(5) + 1,
                chk.map_or("全境校核", |c| c.name_zh),
                sim.survey_runtime.pillars_passed,
                cal.overall_score,
            ),
            format!("文献与数据溯源：{}", prov),
            format!(
                "实测观测：{}",
                chk.map_or("23路总户1588.9万 · 商税885万贯", |c| c
                    .observed_zh
                    .as_str())
            ),
            format!(
                "对标基准：{} · DEM校验 #{}",
                chk.map_or("实测达标", |c| c.benchmark_zh.as_str()),
                &pack.dem_raster.sha256[..12],
            ),
        )
    } else if drawer.tab == DrawerTab::Gastronomy {
        const FEATURED_DISHES: [u8; 8] = [0, 1, 8, 10, 14, 20, 30, 31];
        let did = FEATURED_DISHES[focus_row.min(7)];
        let spec = &jianghu_sim::SONG_MENU[did as usize];
        let cat_i = spec.category as usize;
        let gastro = &sim.gastronomy;
        let last_c = gastro.crafted_creations.first();
        let sensory_str = if let Some(c) = last_c {
            format!(
                "最近出品【{}·{}】{}分 (色{} 香{} 味{} 形{} 器{})",
                c.spec().name_zh,
                c.grade.label_zh(),
                c.composite_score,
                c.sensory_scores[0],
                c.sensory_scores[1],
                c.sensory_scores[2],
                c.sensory_scores[3],
                c.sensory_scores[4],
            )
        } else {
            "五味评鉴：按 [A] 立即按五阶火候烹制品鉴".to_owned()
        };
        (
            icons.gastro[cat_i.min(5)].clone(),
            Color::srgb(0.98, 0.80, 0.42),
            format!(
                "【{} · {}】{}  （典出 {} · 现存{}份）",
                spec.category.label_zh(),
                spec.method.label_zh(),
                spec.name_zh,
                spec.source_zh,
                gastro.dish_stock[did as usize],
            ),
            format!(
                "刀工:{} · 盛器:{} · 五味(酸{}苦{}甘{}辛{}咸{}) · {}",
                spec.knife.label_zh(),
                spec.ideal_vessel.label_zh(),
                spec.five_flavors[0],
                spec.five_flavors[1],
                spec.five_flavors[2],
                spec.five_flavors[3],
                spec.five_flavors[4],
                spec.flavor_note_zh,
            ),
            sensory_str,
            format!(
                "时令食俗:{} · 冰窖存冰{}块 · 朱漆食盒外卖已送{}单 · 庖厨造诣{}品",
                gastro.active_event.title_zh(),
                gastro.ice_cellar_blocks,
                gastro.takeout_boxes_delivered,
                gastro.player_culinary_rank,
            ),
        )
    } else if drawer.tab == DrawerTab::Skills {
        let ic = icons.skills[focus_row % icons.skills.len()].clone();
        let gold_c = Color::srgb(0.96, 0.82, 0.42);
        let (t, b, g, s) = match focus_row {
            0 => (
                format!("【宗门心法】{} · 实战悟道总纲", build.menpai.name_zh()),
                format!(
                    "主兵刃 {} · 当前经脉 {} · [A] 切换四大名门",
                    build.weapon_class.name_zh(),
                    build.stance.name_zh()
                ),
                "心法联动: 冰/火/玄/毒四属性伤害随实战重数递进".to_owned(),
                "手柄绝技: [D-Pad ↑] 切换门派绝学 · [LT+↑] 瞬发 · [LB+RB] 满怒终极绝学".to_owned(),
            ),
            1..=3 => {
                let p = focus_row - 1;
                let base = p * OFFERINGS_PER_PAGE;
                let s0 = &sim.deck.skills[base];
                let s1 = &sim.deck.skills[base + 1];
                let s2 = &sim.deck.skills[base + 2];
                (
                    format!("【魂献供物卷】{}", PAGE_TITLES[p].0),
                    format!(
                        "[X]{}(威{})  [Y]{}(威{})  [B]{}(威{})",
                        s0.display_name,
                        s0.base_power,
                        s1.display_name,
                        s1.base_power,
                        s2.display_name,
                        s2.base_power
                    ),
                    format!(
                        "蓄劲破招: 长按 [RT] 蓄至墨鸣霸体 · 断招窗({}t)切技增怒",
                        s0.cancel_tick
                    ),
                    "魂献快切: 轻按 [LB/RB] 翻页 · 按住 [RB/LB] + X/Y/B 跨页无缝瞬发".to_owned(),
                )
            }
            4 => (
                "【丐帮绝学】天下无狗 · 飞龙在天".to_owned(),
                "三道苍青金龙破土怒啸扫荡八方，双龙化阵环身自动护体灼敌".to_owned(),
                "属性增益: 毒/火双象联动 · 大范围破甲击飞 · 摧毁场景器物".to_owned(),
                "施放方式: 法环十字槽 [↑] 切至本绝学后瞬发，或键盘 [4]/[5]".to_owned(),
            ),
            5 => (
                "【大理天龙】六脉神剑 · 中冲剑 · 少商剑".to_owned(),
                "走位连射无形剑气 + 16米中冲重炮穿透 + 少商控场寒脉震荡".to_owned(),
                "属性增益: 冰/玄双象穿透 · 高频移动射击手感 · 融爆连携".to_owned(),
                "施放方式: 法环十字槽 [↑] 或键盘 [6]/[7]/[8]".to_owned(),
            ),
            6 => (
                "【武当星宿】北斗神兽天象阵 · 苍龙破九霄".to_owned(),
                "天穹映现北斗七星阵图，召唤上古瑞兽法相并降下十四柄天剑".to_owned(),
                "属性增益: 玄雷天象全屏压制 · 配合梯云纵三段踏檐破窗".to_owned(),
                "施放方式: 法环十字槽 [↑] 或键盘 [9]/[0]".to_owned(),
            ),
            _ => (
                "【名门秘传】逍遥凌波 · 少林达摩 · 峨眉冰魄".to_owned(),
                "汇集宋代诸大名门镇派绝学，兼备控场、金钟护体与范围寒莲".to_owned(),
                "御器联动: [→] 瞬换六大兵刃 · [←] 瞬切经脉 · [↓] 速服丹药佳肴".to_owned(),
                "提示: 穿戴对应套装触发 2/4/6 件共鸣大幅强化绝学威力".to_owned(),
            ),
        };
        (ic, gold_c, t, b, g, s)
    } else if drawer.tab == DrawerTab::Stash && focus_row < build.stash_gear.len() {
        let g = &build.stash_gear[build.stash_gear.len() - 1 - focus_row];
        let rgb = g.rarity.color_rgb();
        let ax = ElemAxis::from_u8(g.affixes.elem_axis);
        (
            icons.equip[g.slot as usize].clone(),
            Color::srgb(rgb[0], rgb[1], rgb[2]),
            format!(
                "［{} · 藏器］{}  {}",
                g.rarity.label_zh(),
                g.name_zh,
                "★".repeat(g.stars as usize)
            ),
            format!(
                "部位:{} · 出处:{} · 气血+{} · {}攻+{:.1}% · 减抗+{:.1}%",
                g.slot.label_zh(),
                g.maker_zh,
                g.affixes.hp_flat,
                ax.label_zh(),
                g.affixes.elem_atk_bps as f32 / 100.0,
                g.affixes.shred_bps as f32 / 100.0
            ),
            "换装规则: 原装备已镶嵌之三孔灵玉将 100% 无损继承转移".to_owned(),
            format!(
                "操作指引: 按 [A] 立即换装 · 按 [X] 熔炼拆解为精粹与铜钱（盘缠 {}文）",
                build.copper_wen
            ),
        )
    } else if drawer.tab == DrawerTab::Gems && focus_row < build.spare_jades.len() {
        let gem = build.spare_jades[build.spare_jades.len() - 1 - focus_row];
        let col = jade_gem_color(gem.kind);
        (
            icons.gems[(gem.kind as usize).min(8)].clone(),
            col,
            format!(
                "【灵玉珍宝】{}  （第{}阶璀璨晶体）",
                gem.label_short(),
                gem.tier
            ),
            format!(
                "聚焦目标槽位: 【{}】 · 零氪无损随时摘取替换",
                build.gear[active_slot].slot.label_zh()
            ),
            "合成规则: 同名同阶灵玉 ×3 可零损耗三合晋阶（I 阶 → VI 阶）".to_owned(),
            "操作指引: 按 [A] 立即镶入聚焦装备 · 按 [X] 或 [H] 触发三合升玉".to_owned(),
        )
    } else {
        let ic = if drawer.tab == DrawerTab::Curios {
            icons.misc[0].clone()
        } else {
            icons.misc[1].clone()
        };
        let cb = build.curio_set_bonus();
        (
            ic,
            Color::srgb(0.96, 0.82, 0.44),
            format!(
                "【博物行旅】{} · 盘缠 {}文",
                sim.active_region.name_zh(),
                build.copper_wen
            ),
            format!(
                "奇珍共鸣: {} ({}/6) · 气血+{} · 全攻+{:.1}%",
                cb.tier_name_zh,
                cb.unique_provenances,
                cb.hp_flat,
                cb.elem_atk_bps as f32 / 100.0
            ),
            format!(
                "商贸盈利: {}文 · 炊烟佳肴: {}道 · 客栈安枕: {}夜",
                build.pantry.trade_profit_wen,
                build.pantry.dishes_cooked,
                build.pantry.lodging_nights
            ),
            "操作指引: 悬停左侧八器图标可随时查验穿戴装备、宝石与套装共鸣".to_owned(),
        )
    };

    if let Ok(mut b) = insp_frame_q.single_mut() {
        *b = BorderColor::all(insp_col);
    }
    if let Ok(mut im) = insp_icon_q.single_mut() {
        im.image = insp_handle;
    }
    if let Ok((mut t, mut c)) = insp_title_q.single_mut() {
        t.0 = title_str;
        c.0 = insp_col;
    }
    if let Ok(mut t) = insp_body_q.single_mut() {
        t.0 = body_str;
    }
    if let Ok(mut t) = insp_gems_q.single_mut() {
        t.0 = gems_str;
    }
    if let Ok(mut t) = insp_syn_q.single_mut() {
        t.0 = syn_str;
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_character_drawer_left(
    sim_res: Res<SimRes>,
    drawer: Res<CharacterDrawerState>,
    mut root_q: Query<&mut Visibility, With<DrawerRoot>>,
    mut stats_panel_q: Query<
        &mut Node,
        (
            With<DrawerStatsPanel>,
            Without<DrawerGalleryPanel>,
            Without<DrawerElemBar>,
            Without<DrawerManualBar>,
        ),
    >,
    mut gallery_panel_q: Query<
        &mut Node,
        (
            With<DrawerGalleryPanel>,
            Without<DrawerStatsPanel>,
            Without<DrawerElemBar>,
            Without<DrawerManualBar>,
        ),
    >,
    mut seal_q: Query<
        &mut Text,
        (
            With<DrawerSealText>,
            Without<DrawerIdentityText>,
            Without<DrawerPowerText>,
            Without<DrawerSummaryStatsText>,
            Without<DrawerAttrText>,
            Without<DrawerElemNums>,
            Without<DrawerManualTitle>,
            Without<DrawerManualMeta>,
            Without<DrawerSatchelText>,
        ),
    >,
    mut id_q: Query<
        &mut Text,
        (
            With<DrawerIdentityText>,
            Without<DrawerSealText>,
            Without<DrawerPowerText>,
            Without<DrawerSummaryStatsText>,
            Without<DrawerAttrText>,
            Without<DrawerElemNums>,
            Without<DrawerManualTitle>,
            Without<DrawerManualMeta>,
            Without<DrawerSatchelText>,
        ),
    >,
    mut pwr_q: Query<
        &mut Text,
        (
            With<DrawerPowerText>,
            Without<DrawerSealText>,
            Without<DrawerIdentityText>,
            Without<DrawerSummaryStatsText>,
            Without<DrawerAttrText>,
            Without<DrawerElemNums>,
            Without<DrawerManualTitle>,
            Without<DrawerManualMeta>,
            Without<DrawerSatchelText>,
        ),
    >,
    mut sum_q: Query<
        &mut Text,
        (
            With<DrawerSummaryStatsText>,
            Without<DrawerSealText>,
            Without<DrawerIdentityText>,
            Without<DrawerPowerText>,
            Without<DrawerAttrText>,
            Without<DrawerElemNums>,
            Without<DrawerManualTitle>,
            Without<DrawerManualMeta>,
            Without<DrawerSatchelText>,
        ),
    >,
    mut attr_q: Query<
        &mut Text,
        (
            With<DrawerAttrText>,
            Without<DrawerSealText>,
            Without<DrawerIdentityText>,
            Without<DrawerPowerText>,
            Without<DrawerSummaryStatsText>,
            Without<DrawerElemNums>,
            Without<DrawerManualTitle>,
            Without<DrawerManualMeta>,
            Without<DrawerSatchelText>,
        ),
    >,
    mut elem_txt_q: Query<
        (&DrawerElemNums, &mut Text),
        (
            Without<DrawerSealText>,
            Without<DrawerIdentityText>,
            Without<DrawerPowerText>,
            Without<DrawerSummaryStatsText>,
            Without<DrawerAttrText>,
            Without<DrawerManualTitle>,
            Without<DrawerManualMeta>,
            Without<DrawerSatchelText>,
        ),
    >,
    mut elem_bar_q: Query<
        (&DrawerElemBar, &mut Node),
        (
            Without<DrawerManualBar>,
            Without<DrawerStatsPanel>,
            Without<DrawerGalleryPanel>,
        ),
    >,
    mut man_title_q: Query<
        (&DrawerManualTitle, &mut Text),
        (
            Without<DrawerSealText>,
            Without<DrawerIdentityText>,
            Without<DrawerPowerText>,
            Without<DrawerSummaryStatsText>,
            Without<DrawerAttrText>,
            Without<DrawerElemNums>,
            Without<DrawerManualMeta>,
            Without<DrawerSatchelText>,
        ),
    >,
    mut man_meta_q: Query<
        (&DrawerManualMeta, &mut Text),
        (
            Without<DrawerSealText>,
            Without<DrawerIdentityText>,
            Without<DrawerPowerText>,
            Without<DrawerSummaryStatsText>,
            Without<DrawerAttrText>,
            Without<DrawerElemNums>,
            Without<DrawerManualTitle>,
            Without<DrawerSatchelText>,
        ),
    >,
    mut man_bar_q: Query<
        (&DrawerManualBar, &mut Node, &mut BackgroundColor),
        (
            Without<DrawerElemBar>,
            Without<DrawerStatsPanel>,
            Without<DrawerGalleryPanel>,
        ),
    >,
    mut satchel_q: Query<
        &mut Text,
        (
            With<DrawerSatchelText>,
            Without<DrawerSealText>,
            Without<DrawerIdentityText>,
            Without<DrawerPowerText>,
            Without<DrawerSummaryStatsText>,
            Without<DrawerAttrText>,
            Without<DrawerElemNums>,
            Without<DrawerManualTitle>,
            Without<DrawerManualMeta>,
        ),
    >,
) {
    let Ok(mut vis) = root_q.single_mut() else {
        return;
    };
    if !drawer.open {
        *vis = Visibility::Hidden;
        return;
    }
    *vis = Visibility::Visible;

    // Toggle Right Half cleanly between TLBB Status & Management (Tab 1) vs Radiant Icon Gallery (Tabs 2–6)!
    let show_stats = drawer.tab == DrawerTab::Equipped;
    if let Ok(mut n) = stats_panel_q.single_mut() {
        n.display = if show_stats {
            Display::Flex
        } else {
            Display::None
        };
    }
    if let Ok(mut n) = gallery_panel_q.single_mut() {
        n.display = if show_stats {
            Display::None
        } else {
            Display::Flex
        };
    }

    let sim = &sim_res.0;
    let build = &sim.hero_build;
    let st = &sim.computed_stats;

    if let Ok(mut s) = seal_q.single_mut() {
        s.0 = tab_seal_char(drawer.tab).to_owned();
    }
    if let Ok(mut t) = id_q.single_mut() {
        t.0 = format!(
            "行者 · {} · {}",
            build.menpai.name_zh(),
            build.weapon_class.name_zh()
        );
    }
    let elem_sum: i32 = st.elem.iter().map(|e| e.atk_bps + e.shred_bps).sum();
    let score =
        st.max_hp + (st.max_qi_x10 / 2) + (elem_sum / 8) + (st.gear_stars_total as i32 * 45);
    if let Ok(mut t) = pwr_q.single_mut() {
        t.0 = format!("战力 {score} · {}★", st.gear_stars_total);
    }
    if let Ok(mut t) = sum_q.single_mut() {
        t.0 = format!(
            "气血 {}/{}   ·   内力 {}/{}   ·   战力评分 {}   ·   衣冠 {} · {}",
            sim.player.hp,
            st.max_hp,
            sim.player.qi_x10 / 10,
            st.max_qi_x10 / 10,
            score,
            build.uniform.name_zh(),
            build.stance.name_zh(),
        );
    }
    if let Ok(mut t) = attr_q.single_mut() {
        // Classic Tale of Wuxia Four Dimensions (`臂力/根骨/悟性/身法`) + Tianlong Babu combat stats!
        let bili = 68 + (st.gear_stars_total as i32) * 2;
        let gengu = 64 + st.max_hp / 28;
        let wuxing = 72 + build.manuals.iter().map(|m| m.rank as i32).sum::<i32>() * 2;
        let shenfa = 70 + (st.crit_bps / 120);
        t.0 = format!(
            "【侠客四维】臂力 {bili}  ·  根骨 {gengu}  ·  悟性 {wuxing}  ·  身法 {shenfa}\n【战斗造诣】会心 {:.1}%  ·  调息减免 {:.1}%  ·  总星 {}★  ·  {}",
            st.crit_bps as f32 / 100.0,
            st.cdr_bps as f32 / 100.0,
            st.gear_stars_total,
            build.suit_summary_zh(),
        );
    }
    for (tag, mut t) in &mut elem_txt_q {
        let ch = st.elem[tag.0];
        t.0 = format!(
            "属性攻击 +{:.0}%   ·   减抗 +{:.0}%   ·   抗性 +{:.0}%",
            ch.atk_bps as f32 / 100.0,
            ch.shred_bps as f32 / 100.0,
            ch.res_bps as f32 / 100.0
        );
    }
    for (tag, mut node) in &mut elem_bar_q {
        let ch = st.elem[tag.0];
        let pct = (ch.atk_bps as f32 / ELEM_STAT_CAP_BPS as f32 * 100.0).clamp(6.0, 100.0);
        node.width = Val::Percent(pct);
    }
    for (tag, mut t) in &mut man_title_q {
        t.0 = build.manuals[tag.0].name_zh.to_owned();
    }
    for (tag, mut t) in &mut man_meta_q {
        let m = &build.manuals[tag.0];
        t.0 = format!("{} · 第{}重", m.school_zh, m.rank);
    }
    for (tag, mut node, mut bg) in &mut man_bar_q {
        let m = &build.manuals[tag.0];
        let need = m.insight_to_next().max(1);
        let pct = (m.insight as f32 / need as f32 * 100.0).clamp(6.0, 100.0);
        node.width = Val::Percent(pct);
        let rgb = m.axis.color_rgb();
        bg.0 = Color::srgb(rgb[0], rgb[1], rgb[2]);
    }
    if let Ok(mut t) = satchel_q.single_mut() {
        let opened = sim.chest_opened.iter().filter(|&&o| o).count();
        let total = sim.chest_opened.len();
        let liang = build.copper_wen / 1000;
        let wen = build.copper_wen % 1000;
        t.0 = format!(
            "行囊盘缠 {}两{}文  ·  藏器 {}件  ·  灵玉 {}枚  ·  奇珍 {}件  ·  宝箱 {}/{}  ·  破关 {}次",
            liang,
            wen,
            build.stash_gear.len(),
            build.spare_jades.len(),
            build.treasures.len(),
            opened,
            total,
            sim.raid_clears,
        );
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn update_character_drawer_right(
    sim_res: Res<SimRes>,
    locale: Res<crate::hud::ActiveUiLocale>,
    drawer: Res<CharacterDrawerState>,
    icons: Res<WuxiaIconAtlas>,
    mut tab_btn_q: Query<
        (&DrawerTabBtn, &mut BackgroundColor, &mut BorderColor),
        Without<DrawerRowBtn>,
    >,
    mut tab_txt_q: Query<
        (&DrawerTabText, &mut Text, &mut TextColor),
        (
            Without<DrawerRowTitle>,
            Without<DrawerRowMeta>,
            Without<DrawerRightSub>,
            Without<DrawerSaveSlotText>,
            Without<DrawerLocaleBtnText>,
            Without<DrawerHeaderTitle>,
            Without<DrawerHeaderSub>,
        ),
    >,
    mut sub_q: Query<
        &mut Text,
        (
            With<DrawerRightSub>,
            Without<DrawerRowTitle>,
            Without<DrawerRowMeta>,
            Without<DrawerSaveSlotText>,
            Without<DrawerTabText>,
            Without<DrawerLocaleBtnText>,
            Without<DrawerHeaderTitle>,
            Without<DrawerHeaderSub>,
        ),
    >,
    mut row_btn_q: Query<
        (&DrawerRowBtn, &mut BackgroundColor, &mut BorderColor),
        Without<DrawerTabBtn>,
    >,
    mut row_icon_q: Query<(&DrawerRowIcon, &mut ImageNode)>,
    mut row_t_q: Query<
        (&DrawerRowTitle, &mut Text, &mut TextColor),
        (
            Without<DrawerRightSub>,
            Without<DrawerRowMeta>,
            Without<DrawerTabText>,
            Without<DrawerSaveSlotText>,
            Without<DrawerLocaleBtnText>,
            Without<DrawerHeaderTitle>,
            Without<DrawerHeaderSub>,
        ),
    >,
    mut row_m_q: Query<
        (&DrawerRowMeta, &mut Text),
        (
            Without<DrawerRightSub>,
            Without<DrawerRowTitle>,
            Without<DrawerSaveSlotText>,
            Without<DrawerTabText>,
            Without<DrawerLocaleBtnText>,
            Without<DrawerHeaderTitle>,
            Without<DrawerHeaderSub>,
        ),
    >,
    mut slot_lbl_q: Query<
        &mut Text,
        (
            With<DrawerSaveSlotText>,
            Without<DrawerRightSub>,
            Without<DrawerRowTitle>,
            Without<DrawerRowMeta>,
            Without<DrawerTabText>,
            Without<DrawerLocaleBtnText>,
            Without<DrawerHeaderTitle>,
            Without<DrawerHeaderSub>,
        ),
    >,
    mut loc_lbl_q: Query<
        (
            &mut Text,
            Option<&DrawerLocaleBtnText>,
            Option<&DrawerHeaderTitle>,
            Option<&DrawerHeaderSub>,
        ),
        (
            Without<DrawerRightSub>,
            Without<DrawerRowTitle>,
            Without<DrawerRowMeta>,
            Without<DrawerTabText>,
            Without<DrawerSaveSlotText>,
        ),
    >,
) {
    if !drawer.open {
        return;
    }
    let sim = &sim_res.0;
    let build = &sim.hero_build;
    let sel_slot = drawer.selected_slot.min(EQUIP_SLOT_COUNT - 1);
    let focus_row = drawer
        .hovered_row
        .unwrap_or(drawer.focused_row)
        .min(VISIBLE_ROWS - 1);

    if let Ok(mut sl) = slot_lbl_q.single_mut() {
        sl.0 = match (drawer.save_slot, locale.0) {
            (2, jianghu_core::UiLocale::En) => "Slot 2".to_owned(),
            (3, jianghu_core::UiLocale::En) => "Slot 3".to_owned(),
            (_, jianghu_core::UiLocale::En) => "Slot 1".to_owned(),
            (2, _) => "档二".to_owned(),
            (3, _) => "档三".to_owned(),
            _ => "档一".to_owned(),
        };
    }
    for (mut txt, is_loc, is_ht, is_hs) in &mut loc_lbl_q {
        if is_loc.is_some() {
            txt.0 = locale.0.badge().to_owned();
        } else if is_ht.is_some() {
            txt.0 = match locale.0 {
                jianghu_core::UiLocale::Zh => "侠客行卷 · 人物与秘藏".to_owned(),
                jianghu_core::UiLocale::Bilingual => "侠客行卷 · Hero & Codex Scroll".to_owned(),
                jianghu_core::UiLocale::En => "Jianghu Art-Scroll · Hero & Codex".to_owned(),
            };
        } else if is_hs.is_some() {
            txt.0 = match locale.0 {
                jianghu_core::UiLocale::Zh => {
                    "F5 存 · F6 换档 · Ctrl+L 读角色与秘境 · 世界继续".to_owned()
                }
                jianghu_core::UiLocale::Bilingual => {
                    "F5 存 · F6 档 · Ctrl+L 读 · Hero & raids only".to_owned()
                }
                jianghu_core::UiLocale::En => {
                    "Hero & raids only · F5 Save · F6 Slot · Ctrl+L Load".to_owned()
                }
            };
        }
    }

    for (btn, mut bg, mut border) in &mut tab_btn_q {
        if btn.0 == drawer.tab {
            bg.0 = Color::srgba(0.24, 0.18, 0.12, 0.92);
            *border = BorderColor::all(Color::srgba(0.96, 0.82, 0.44, 0.96));
        } else {
            bg.0 = Color::NONE;
            *border = BorderColor::all(Color::NONE);
        }
    }
    for (tt, mut txt, mut col) in &mut tab_txt_q {
        txt.0 = tab_label(tt.0, locale.0).to_owned();
        col.0 = if tt.0 == drawer.tab {
            Color::srgb(0.99, 0.95, 0.86)
        } else {
            Color::srgb(0.68, 0.63, 0.56)
        };
    }

    if drawer.tab == DrawerTab::Equipped {
        return;
    }

    if let Ok(mut s) = sub_q.single_mut() {
        s.0 = match drawer.tab {
            DrawerTab::Skills => format!(
                "【{}武学录】 魂献三页供物 × 法环四大绝学 · [A] 切换门派",
                build.menpai.name_zh()
            ),
            DrawerTab::Stash => format!(
                "【行囊藏器 · {}件】 [A] 无损换装 · [X] 熔炼拆解",
                build.stash_gear.len()
            ),
            DrawerTab::Gems => format!(
                "【灵玉匣 · {}枚】 [A] 无损镶入【{}】 · [X] 三合升玉",
                build.spare_jades.len(),
                build.gear[sel_slot].slot.label_zh()
            ),
            DrawerTab::Curios => {
                let cb = build.curio_set_bonus();
                format!(
                    "【博物奇珍】 {} {}/6",
                    cb.tier_name_zh, cb.unique_provenances
                )
            }
            DrawerTab::Gastronomy => format!(
                "【北宋庖厨 · 36品珍馐】 {} · 存菜{}份 · 冰窖{}块 · [A] 五阶烹制",
                sim.gastronomy.active_event.title_zh(),
                sim.gastronomy.total_dish_portions(),
                sim.gastronomy.ice_cellar_blocks,
            ),
            DrawerTab::Life => {
                let n = sim.desiring_residents.len().max(1);
                let mean_con = sim
                    .desiring_residents
                    .iter()
                    .map(|r| u32::from(r.conatus_bps))
                    .sum::<u32>()
                    / (n as u32 * 100);
                let ont = &sim.ontology_supply;
                match locale.0 {
                    jianghu_core::UiLocale::En => format!(
                        "LIVING & ONTOLOGY · {} Citizens ({mean_con}%) · 12->48 DAG (Craft {}, Bullwhip {})",
                        sim.desiring_residents.len(),
                        ont.total_crafted_finished,
                        ont.total_bullwhip_overshoots,
                    ),
                    jianghu_core::UiLocale::Bilingual => format!(
                        "【百业民生 · M45×M48】{}活民(均努力{mean_con}%) · 12道48品(造器{}·牛鞭{}) · 顺差{:+}文",
                        sim.desiring_residents.len(),
                        ont.total_crafted_finished,
                        ont.total_bullwhip_overshoots,
                        sim.trade_supply.trade_balance_wen(),
                    ),
                    jianghu_core::UiLocale::Zh => format!(
                        "【百业民生 · 自驱×本体】{}活民(均努力{mean_con}%) · 12道48品(造器{}·牛鞭{}) · 顺差{:+}文",
                        sim.desiring_residents.len(),
                        ont.total_crafted_finished,
                        ont.total_bullwhip_overshoots,
                        sim.trade_supply.trade_balance_wen(),
                    ),
                }
            }
            DrawerTab::Surveys => {
                let cal = sim.survey_runtime.evaluate_calibration(
                    &sim.gastronomy,
                    &sim.life_sim,
                    &sim.trade_supply,
                    &sim.society,
                );
                format!(
                    "【六维现实实测 · 史志校核】 {}/6 达标 ({:.1}分) · 斗米{}文 · 和雇{}文/日 · SRTM 256²",
                    sim.survey_runtime.pillars_passed,
                    cal.overall_score,
                    sim.survey_runtime.current_rice_dou_wen,
                    sim.survey_runtime.current_day_wage_wen,
                )
            }
            DrawerTab::Biopic => {
                let bio = &sim.biopic;
                match locale.0 {
                    jianghu_core::UiLocale::En => format!(
                        "CULINARY BIOPIC · {} · {}/8 Frontiers · {}/4 Vaults · [A] Next",
                        bio.current_act.title_en(),
                        bio.frontiers_conquered_count(),
                        bio.vaults_raided_count(),
                    ),
                    jianghu_core::UiLocale::Bilingual => format!(
                        "【味圣行纪 · Biopic】{} · 八极{}/8 · 窃库{}/4 · 创味{}道 · [A] 续写",
                        bio.current_act.title_zh(),
                        bio.frontiers_conquered_count(),
                        bio.vaults_raided_count(),
                        bio.epiphanies.len(),
                    ),
                    jianghu_core::UiLocale::Zh => format!(
                        "【味圣行纪 · 柏格森×斯宾诺莎】{} · 八极{}/8 · 窃府{}/4 · 绝味{}道 · [A] 续写",
                        bio.current_act.title_zh(),
                        bio.frontiers_conquered_count(),
                        bio.vaults_raided_count(),
                        bio.epiphanies.len(),
                    ),
                }
            }
            DrawerTab::Equipped => String::new(),
        };
    }

    for (rb, mut bg, mut border) in &mut row_btn_q {
        let focused = rb.0 == focus_row;
        bg.0 = if focused {
            Color::srgba(0.24, 0.19, 0.13, 0.96)
        } else {
            Color::srgba(0.135, 0.114, 0.094, 0.86)
        };
        *border = if focused {
            BorderColor::all(Color::srgba(0.96, 0.82, 0.44, 0.94))
        } else {
            BorderColor::all(Color::srgba(0.84, 0.70, 0.44, 0.18))
        };
    }

    let make_row = |idx: usize| -> (Handle<Image>, String, String, Color) {
        let muted_c = Color::srgb(0.54, 0.50, 0.44);
        let gold_c = Color::srgb(0.96, 0.82, 0.44);
        match drawer.tab {
            DrawerTab::Skills => {
                let ic = icons.skills[idx % icons.skills.len()].clone();
                match idx {
                    0 => (
                        ic,
                        format!(
                            "【当前宗门】{}  ·  主兵刃 {}  ·  经脉 {}",
                            build.menpai.name_zh(),
                            build.weapon_class.name_zh(),
                            build.stance.name_zh()
                        ),
                        "按 [A] 切换丐帮 / 大理天龙 / 武当 / 逍遥 · [D-Pad ↑] 切换绝学".to_owned(),
                        gold_c,
                    ),
                    1..=3 => {
                        let page = idx - 1;
                        let base = page * OFFERINGS_PER_PAGE;
                        let names: Vec<String> = (0..OFFERINGS_PER_PAGE)
                            .map(|s| {
                                let sk = &sim.deck.skills[base + s];
                                format!(
                                    "[{}]{}({}气)",
                                    ["X", "Y", "B"][s],
                                    sk.display_name,
                                    sk.qi_cost
                                )
                            })
                            .collect();
                        let bind = match page {
                            0 => "当前主页 · 轻按 X/Y/B 择诀 + RT 蓄力释放",
                            1 => "魂献快切 · 按住 [RB] + X/Y/B 跨页瞬发",
                            _ => "魂献快切 · 按住 [LB] + X/Y/B 跨页瞬发",
                        };
                        (
                            ic,
                            format!("供物卷 {} · {}", PAGE_TITLES[page].0, names.join("  ")),
                            bind.to_owned(),
                            Color::srgb(0.46, 0.90, 0.82),
                        )
                    }
                    4 => (
                        ic,
                        "【绝学 · 丐帮】天下无狗 · 飞龙在天".to_owned(),
                        "三龙破土怒啸扫荡 + 双龙环身护体炮台 · [↑] / 4·5键".to_owned(),
                        Color::srgb(0.98, 0.78, 0.32),
                    ),
                    5 => (
                        ic,
                        "【绝学 · 大理天龙】六脉神剑 · 中冲剑 · 少商剑".to_owned(),
                        "走位连射无形剑气 + 16米重炮穿透 + 寒脉控场 · [↑] / 6·7·8键".to_owned(),
                        Color::srgb(0.42, 0.84, 0.98),
                    ),
                    6 => (
                        ic,
                        "【绝学 · 武当星宿】北斗神兽天象阵 · 苍龙破九霄".to_owned(),
                        "七星天象垂落万剑归宗 + 轻功梯云纵踏檐破窗 · [↑] / 9·0键".to_owned(),
                        Color::srgb(0.76, 0.68, 0.98),
                    ),
                    _ => (
                        ic,
                        "【绝学 · 逍遥少林峨眉】凌波洛神 · 达摩金钟 · 冰魄广寒".to_owned(),
                        "法环十字御器: [→] 换兵刃 · [←] 换经脉 · [↓] 速服丹药佳肴".to_owned(),
                        Color::srgb(0.48, 0.90, 0.66),
                    ),
                }
            }
            DrawerTab::Stash => {
                let len = build.stash_gear.len();
                if idx >= len {
                    return (
                        icons.misc[2].clone(),
                        "［空囊格］秘境宝箱与头目掉落自动收入此栏".to_owned(),
                        "探索伏牛山寨 / 昭陵地宫开启宝箱获高星神兵珍器".to_owned(),
                        muted_c,
                    );
                }
                let g = &build.stash_gear[len - 1 - idx];
                let cur = &build.gear[g.slot as usize];
                let diff_hp = g.affixes.hp_flat - cur.affixes.hp_flat;
                let diff_atk = g.affixes.elem_atk_bps - cur.affixes.elem_atk_bps;
                let diff_crit = g.affixes.crit_bps - cur.affixes.crit_bps;
                let fmt_i = |lbl: &str, v: i32| {
                    if v >= 0 {
                        format!("{lbl}+{v}")
                    } else {
                        format!("{lbl}{v}")
                    }
                };
                let fmt_p = |lbl: &str, bps: i32| {
                    if bps >= 0 {
                        format!("{lbl}+{:.1}%", bps as f32 / 100.0)
                    } else {
                        format!("{lbl}{:.1}%", bps as f32 / 100.0)
                    }
                };
                let ax = ElemAxis::from_u8(g.affixes.elem_axis);
                let rgb = g.rarity.color_rgb();
                (
                    icons.equip[g.slot as usize].clone(),
                    format!(
                        "［{}］{}  {}  {}",
                        g.rarity.label_zh(),
                        g.slot.label_zh(),
                        g.name_zh,
                        "★".repeat(g.stars as usize)
                    ),
                    format!(
                        "{} · {}攻+{:.1}% | 对比: {} {} {} · [A] 穿戴",
                        g.maker_zh,
                        ax.label_zh(),
                        g.affixes.elem_atk_bps as f32 / 100.0,
                        fmt_i("血", diff_hp),
                        fmt_p("攻", diff_atk),
                        fmt_p("暴", diff_crit)
                    ),
                    Color::srgb(rgb[0], rgb[1], rgb[2]),
                )
            }
            DrawerTab::Gems => {
                let len = build.spare_jades.len();
                if idx >= len {
                    return (
                        icons.gems[0].clone(),
                        "［空玉格］暂无更多闲置灵玉".to_owned(),
                        "击败强敌或熔炼旧装备可获 I–VI 阶璀璨灵玉".to_owned(),
                        muted_c,
                    );
                }
                let gem = build.spare_jades[len - 1 - idx];
                let col = jade_gem_color(gem.kind);
                (
                    icons.gems[(gem.kind as usize).min(8)].clone(),
                    format!("灵玉 · {}  （第{}阶璀璨晶体）", gem.label_short(), gem.tier),
                    format!(
                        "[A] 无损镶入【{}】空槽 · 同名同阶×3 按 [X] 三合升玉",
                        build.gear[sel_slot].slot.label_zh()
                    ),
                    col,
                )
            }
            DrawerTab::Curios => {
                if idx == 0 {
                    let cb = build.curio_set_bonus();
                    let mask = build.curio_provenance_mask();
                    let have: Vec<&str> = STRONGHOLD_PROVENANCE
                        .iter()
                        .enumerate()
                        .filter(|(b, _)| (mask & (1u8 << b)) != 0)
                        .map(|(_, &(s, _))| s)
                        .collect();
                    return (
                        icons.misc[0].clone(),
                        format!(
                            "【博物集 · {} {}/6】 气血+{} 全攻+{:.1}% 暴+{:.1}%",
                            cb.tier_name_zh,
                            cb.unique_provenances,
                            cb.hp_flat,
                            cb.elem_atk_bps as f32 / 100.0,
                            cb.crit_bps as f32 / 100.0
                        ),
                        format!("已录秘境: {}", have.join(" · ")),
                        gold_c,
                    );
                }
                let ri = idx - 1;
                if ri >= build.treasures.len() {
                    return (icons.misc[0].clone(), String::new(), String::new(), muted_c);
                }
                let r = &build.treasures[build.treasures.len() - 1 - ri];
                let rgb = r.rarity.color_rgb();
                (
                    icons.misc[0].clone(),
                    format!("［{}］{}", r.rarity.label_zh(), r.name_zh),
                    format!(
                        "出土/缴获: {} · 鉴赏估值 {} 文",
                        r.provenance_zh, r.value_wen
                    ),
                    Color::srgb(rgb[0], rgb[1], rgb[2]),
                )
            }
            DrawerTab::Gastronomy => {
                // 8 Flagship Northern Song Gastronomy creations spanning all 6 categories!
                const FEATURED_DISHES: [u8; 8] = [0, 1, 8, 10, 14, 20, 30, 31];
                let did = FEATURED_DISHES[idx.min(7)];
                let spec = &jianghu_sim::SONG_MENU[did as usize];
                let stock = sim.gastronomy.dish_stock[did as usize];
                let (i0, _) = spec.ingredients[0];
                let (i1, _) = spec.ingredients[1];
                let (i2, _) = spec.ingredients[2];
                let can_make = sim.gastronomy.raw_stock[i0 as usize] > 0
                    && sim.gastronomy.raw_stock[i1 as usize] > 0
                    && sim.gastronomy.raw_stock[i2 as usize] > 0;
                let cat_col = match spec.category {
                    jianghu_sim::CulinaryCategory::SignatureDish => Color::srgb(0.98, 0.78, 0.34),
                    jianghu_sim::CulinaryCategory::NoodleStaple => Color::srgb(0.94, 0.86, 0.62),
                    jianghu_sim::CulinaryCategory::StreetSnack => Color::srgb(0.98, 0.60, 0.32),
                    jianghu_sim::CulinaryCategory::SongDessert => Color::srgb(0.96, 0.68, 0.78),
                    jianghu_sim::CulinaryCategory::FineLiquor => Color::srgb(0.92, 0.66, 0.28),
                    jianghu_sim::CulinaryCategory::TeaBeverage => Color::srgb(0.42, 0.92, 0.76),
                };
                (
                    icons.gastro[(spec.category as usize).min(5)].clone(),
                    format!(
                        "［{}］{}  ·  {}  （{}文 · 存{}份）",
                        spec.category.short_zh(),
                        spec.name_zh,
                        spec.ideal_vessel.label_zh(),
                        spec.base_price_wen,
                        stock,
                    ),
                    format!(
                        "{} · {}({}/{}/{}) · {}",
                        spec.method.label_zh(),
                        spec.source_zh,
                        i0.name_zh(),
                        i1.name_zh(),
                        i2.name_zh(),
                        if can_make {
                            "[A] 五阶亲烹"
                        } else {
                            "待晓市进货"
                        }
                    ),
                    cat_col,
                )
            }
            DrawerTab::Life => {
                let life = &sim.life_sim;
                let trade = &sim.trade_supply;
                let ont = &sim.ontology_supply;
                let en = locale.0 == jianghu_core::UiLocale::En;
                let bi = locale.0 == jianghu_core::UiLocale::Bilingual;
                let n = sim.desiring_residents.len().max(1);
                let valid = sim
                    .desiring_decisions
                    .iter()
                    .filter(|d| d.commonsense_valid)
                    .count();
                let mean_con = sim
                    .desiring_residents
                    .iter()
                    .map(|r| u32::from(r.conatus_bps))
                    .sum::<u32>()
                    / (n as u32 * 100);
                let mean_dig = sim
                    .desiring_residents
                    .iter()
                    .map(|r| u32::from(r.couture_dignity_bps))
                    .sum::<u32>()
                    / (n as u32 * 100);
                let mut drv_counts = [0u16; jianghu_sim::PsychicDriverKind::COUNT];
                for d in &sim.desiring_decisions {
                    drv_counts[d.driver as usize] += 1;
                }
                let (top_i, top_c) = drv_counts
                    .iter()
                    .enumerate()
                    .max_by_key(|&(_, &c)| c)
                    .map_or((5, 0), |(i, &c)| (i, c));
                let top_drv = match top_i {
                    0 => jianghu_sim::PsychicDriverKind::LeibnizLockeSontag,
                    1 => jianghu_sim::PsychicDriverKind::LacanZizekObjetA,
                    2 => jianghu_sim::PsychicDriverKind::BergsonMemoryCone,
                    3 => jianghu_sim::PsychicDriverKind::FreudSublimation,
                    4 => jianghu_sim::PsychicDriverKind::FoucaultCareOfSelf,
                    5 => jianghu_sim::PsychicDriverKind::SpinozaHegelConatus,
                    _ => jianghu_sim::PsychicDriverKind::NietzscheExistential,
                };
                match idx {
                    0 => (
                        icons.biopic[7].clone(),
                        if en {
                            format!(
                                "[M45 Autonomous Living] {valid}/{n} Grounded · Conatus {mean_con}% · Couture {mean_dig}%"
                            )
                        } else if bi {
                            format!(
                                "【自驱民生 · M45 Living】{valid}/{n}合常理 · 努力{mean_con}% · 雅韵{mean_dig}% · 主驱{}",
                                top_drv.name_en(),
                            )
                        } else {
                            format!(
                                "【十三哲自驱民生】{valid}/{n}活民合常理 · 均努力{mean_con}% · 国风雅韵{mean_dig}%"
                            )
                        },
                        if en {
                            format!(
                                "13-Thinker Lead Driver: {} ({top_c}/{n}) · 200B Zero-Heap POD · 0 Commonsense Breaches",
                                top_drv.name_en(),
                            )
                        } else {
                            format!(
                                "主导驱力：{} ({top_c}/{n}人) · 200B 零堆内存 POD · 反媚俗雅韵护栏激活",
                                top_drv.name_zh(),
                            )
                        },
                        Color::srgb(0.46, 0.94, 0.80),
                    ),
                    1 => (
                        icons.misc[3].clone(),
                        if en {
                            "[M48 6-Layer Ontology DAG] 12 Corr -> 24 Raw -> 10 Stn -> 24 Sub -> 48 SKUs"
                                .to_owned()
                        } else if bi {
                            format!(
                                "【六层物产本体 · M48 DAG】12道→24原→10坊→24中→48品 · 在途{} · 牛鞭{}",
                                ont.in_transit.len(),
                                ont.total_bullwhip_overshoots,
                            )
                        } else {
                            format!(
                                "【北宋六层物产本体网】12商道→24原材→10工坊→24中材→48品类 · 牛鞭越限{}",
                                ont.total_bullwhip_overshoots,
                            )
                        },
                        if en {
                            format!(
                                "Zero-Bullwhip Base-Stock · In-Transit: {} · Delivered: {} · Crafted: {} · Day {}",
                                ont.in_transit.len(),
                                ont.total_shipments_delivered,
                                ont.total_crafted_finished,
                                ont.day_cursor,
                            )
                        } else {
                            format!(
                                "零牛鞭Base-Stock · 在途{}批 · 累计交付{} · 造器{} · 质量守恒100% · 第{}日",
                                ont.in_transit.len(),
                                ont.total_shipments_delivered,
                                ont.total_crafted_finished,
                                ont.day_cursor,
                            )
                        },
                        gold_c,
                    ),
                    2 => (
                        icons.misc[2].clone(),
                        if en {
                            format!(
                                "[Song Commerce] Export {}w · Import {}w · Commercial Tax {}w",
                                trade.export_value_wen,
                                trade.import_value_wen,
                                trade.commercial_tax_treasury_wen,
                            )
                        } else {
                            format!(
                                "【进出口商贸】出口 {}文 · 进口 {}文 · 商税 {}文",
                                trade.export_value_wen,
                                trade.import_value_wen,
                                trade.commercial_tax_treasury_wen,
                            )
                        },
                        if en {
                            format!(
                                "Balance {:+} Wen · Live 4-Corridor Silk Road, Grand Canal & Mingzhou Maritime Trade",
                                trade.trade_balance_wen(),
                            )
                        } else {
                            trade.last_trade_headline_zh.clone()
                        },
                        Color::srgb(0.96, 0.82, 0.48),
                    ),
                    3 => (
                        icons.misc[0].clone(),
                        if en {
                            format!(
                                "[Town Pulse] Meals Bought {} · Takeout Boxes {} · Clinic Visits {}",
                                life.total_meals_bought_live,
                                sim.gastronomy.takeout_boxes_delivered,
                                life.total_clinic_treatments_live,
                            )
                        } else {
                            format!(
                                "【北宋民生实况】天气:{} · 购膳{}次 · 食盒外卖{}单 · 诊病{}次",
                                life.weather.label_zh(),
                                life.total_meals_bought_live,
                                sim.gastronomy.takeout_boxes_delivered,
                                life.total_clinic_treatments_live,
                            )
                        },
                        if en {
                            format!(
                                "Live 32 bound citizens patrolling bridge, tea stalls & apothecary · {} rumors",
                                life.total_rumors_spread,
                            )
                        } else {
                            format!("市井风闻：{}", life.latest_gossip_zh)
                        },
                        Color::srgb(0.42, 0.90, 0.84),
                    ),
                    4..=6 => {
                        let r_idx = idx - 4;
                        if let Some(res) = life.residents.get(r_idx) {
                            let des = sim.desiring_residents.get(r_idx);
                            let dec = sim.desiring_decisions.get(r_idx);
                            let con_p = des.map_or(72, |d| d.conatus_bps / 100);
                            let dig_p = des.map_or(76, |d| d.couture_dignity_bps / 100);
                            let drv_en = dec.map_or("Conatus", |d| d.driver.name_en());
                            let drv_zh = dec.map_or("自存互认", |d| d.driver.name_zh());
                            let hh_name = life
                                .households
                                .get(res.household_id as usize)
                                .map(|h| h.name_zh)
                                .unwrap_or("清河民户");
                            (
                                icons.gastro[(r_idx + 1) % 6].clone(),
                                if en {
                                    format!(
                                        "[Citizen #{}] {} · Conatus {}% · Dignity {}% · {}w",
                                        r_idx + 1,
                                        drv_en,
                                        con_p,
                                        dig_p,
                                        res.copper_wen,
                                    )
                                } else {
                                    format!(
                                        "【{} · {}】{} · 努力{}% · 雅韵{}% ({}文)",
                                        res.name_zh,
                                        res.role_zh,
                                        drv_zh,
                                        con_p,
                                        dig_p,
                                        res.copper_wen,
                                    )
                                },
                                if en {
                                    format!(
                                        "Craft {}% · Health {}% · Hunger {}% · Grounded M45 Decision",
                                        res.craft_skill_bps / 100,
                                        res.health_bps / 100,
                                        res.hunger_bps / 100,
                                    )
                                } else {
                                    format!(
                                        "{} · {} · 技艺{}% · 康{}%",
                                        hh_name,
                                        res.latest_diary_zh,
                                        res.craft_skill_bps / 100,
                                        res.health_bps / 100,
                                    )
                                },
                                Color::srgb(0.92, 0.86, 0.72),
                            )
                        } else {
                            (icons.misc[1].clone(), String::new(), String::new(), muted_c)
                        }
                    }
                    _ => {
                        let c0 = &trade.corridors[0];
                        let c1 = &trade.corridors[1];
                        (
                            icons.misc[3].clone(),
                            if en {
                                format!(
                                    "[Macro Corridors] Maritime({}) · Silk Road({}) · [A] Ore Master Forge",
                                    c0.shipments_completed, c1.shipments_completed,
                                )
                            } else {
                                format!(
                                    "【四大商路】{}({}) · {}({}) · [A] 精矿锻兵",
                                    c0.corridor.name_zh(),
                                    c0.shipments_completed,
                                    c1.corridor.name_zh(),
                                    c1.shipments_completed,
                                )
                            },
                            if en {
                                "Mingzhou Porcelain & Silk Exports | Hexi Jade, Horse & Tea Imports"
                                    .to_owned()
                            } else {
                                format!(
                                    "{} | {}",
                                    c0.corridor.exports_zh(),
                                    c1.corridor.exports_zh(),
                                )
                            },
                            Color::srgb(0.98, 0.66, 0.34),
                        )
                    }
                }
            }
            DrawerTab::Surveys => {
                let pack = jianghu_core::UnifiedSurveyPack::canonical();
                let cal = sim.survey_runtime.evaluate_calibration(
                    &sim.gastronomy,
                    &sim.life_sim,
                    &sim.trade_supply,
                    &sim.society,
                );
                if idx < 6 {
                    let c = &cal.checks[idx];
                    let col = if c.passed {
                        Color::srgb(0.46, 0.92, 0.78)
                    } else {
                        Color::srgb(0.96, 0.72, 0.34)
                    };
                    (
                        icons.misc[idx % icons.misc.len()].clone(),
                        format!("［第{}维 · {}分 PASS］{}", c.pillar, c.score, c.name_zh),
                        format!("实测：{} | 基准：{}", c.observed_zh, c.benchmark_zh),
                        col,
                    )
                } else if idx == 6 {
                    let kf = pack.circuit(1).unwrap();
                    let hz = pack.circuit(12).unwrap();
                    let cd = pack.circuit(18).unwrap();
                    (
                        icons.misc[2].clone(),
                        format!(
                            "【核心名城实测对照】开封({}m·{}万贯) · 杭州({}m·{}万贯) · 成都({}m·{}万贯)",
                            kf.srtm_elev_m,
                            kf.shangshui_guan_1077 / 10_000,
                            hz.srtm_elev_m,
                            hz.shangshui_guan_1077 / 10_000,
                            cd.srtm_elev_m,
                            cd.shangshui_guan_1077 / 10_000,
                        ),
                        format!(
                            "1080年《元丰九域志》全境23路总计 {} 户 (约7,627万口) · 元丰年铸钱506万贯",
                            pack.empire_totals_1080.total_households_1080,
                        ),
                        gold_c,
                    )
                } else {
                    let g1 = &pack.urban_and_architecture.yingzao_fashi_8_grades[0];
                    let g6 = &pack.urban_and_architecture.yingzao_fashi_8_grades[5];
                    (
                        icons.misc[3].clone(),
                        format!(
                            "【营造法式 × 平江图 × USGS】一等材{:.0}×{:.0}寸 · 六等材{:.0}×{:.0}寸 · 12类矿物光谱",
                            f32::from(g1.height_cun_x100) * 0.01,
                            f32::from(g1.width_cun_x100) * 0.01,
                            f32::from(g6.height_cun_x100) * 0.01,
                            f32::from(g6.width_cun_x100) * 0.01,
                        ),
                        "《平江图》359桥/61坊/264巷 + FOC 0-6500m 6带植物谱 · 按 [M] 启封实测SRTM青绿总图".to_owned(),
                        Color::srgb(0.96, 0.80, 0.44),
                    )
                }
            }
            DrawerTab::Biopic => {
                let bio = &sim.biopic;
                let en = locale.0 == jianghu_core::UiLocale::En;
                let bi = locale.0 == jianghu_core::UiLocale::Bilingual;
                match idx {
                    0 => (
                        icons.biopic[0].clone(),
                        if en {
                            format!(
                                "[Act {}/7] {} · Divine Palate {}% · Fame {}",
                                bio.current_act as u8 + 1,
                                bio.current_act.title_en(),
                                bio.divine_guidance_bps / 100,
                                bio.reputation_fame
                            )
                        } else if bi {
                            format!(
                                "【{} · {}】天启{}% · 声望{}",
                                bio.current_act.title_zh(),
                                bio.current_act.title_en(),
                                bio.divine_guidance_bps / 100,
                                bio.reputation_fame
                            )
                        } else {
                            format!(
                                "【七幕传记】{} · 天启味觉{}% · 江湖声望{}",
                                bio.current_act.title_zh(),
                                bio.divine_guidance_bps / 100,
                                bio.reputation_fame
                            )
                        },
                        if en {
                            format!(
                                "{} · [A] Auto-Advance Next Chapter",
                                bio.current_act.cinema_motif_en()
                            )
                        } else {
                            format!(
                                "{} · 按 [A] 自动续写下一幕",
                                bio.current_act.cinema_motif_zh()
                            )
                        },
                        gold_c,
                    ),
                    1 => (
                        icons.biopic[1].clone(),
                        if en {
                            format!(
                                "[10 Instrumental Means] Avg {}/1000 · Knife {} · Agi {} · Trade {} · Brigade {}",
                                bio.avg_instrumental_mastery(),
                                bio.instrumental_mastery[0],
                                bio.instrumental_mastery[5],
                                bio.instrumental_mastery[2],
                                bio.instrumental_mastery[9],
                            )
                        } else {
                            format!(
                                "【十艺皆器 · 均{}】武刀{} 轻身{} 商议{} 臂力{} 格物{} 资本{} 门徒{}",
                                bio.avg_instrumental_mastery(),
                                bio.instrumental_mastery[0],
                                bio.instrumental_mastery[5],
                                bio.instrumental_mastery[2],
                                bio.instrumental_mastery[4],
                                bio.instrumental_mastery[6],
                                bio.instrumental_mastery[8],
                                bio.instrumental_mastery[9],
                            )
                        },
                        if en {
                            "Martial, Social, Trade, Logistics, Strength, Agility, Intellect, Science, Capital, Followers -> [A] Train".to_owned()
                        } else {
                            "武道/交际/商议/行货/臂力/轻功/格物/火候/资本/门徒皆护至味 · [A] 砺艺"
                                .to_owned()
                        },
                        Color::srgb(0.96, 0.78, 0.42),
                    ),
                    2 => (
                        icons.biopic[2].clone(),
                        if en {
                            format!(
                                "[8 Extreme Frontiers {}/8] Rare Atoms: {} · Hermit Tricks: {}/8",
                                bio.frontiers_conquered_count(),
                                bio.total_rare_ingredients(),
                                bio.tricks_learned_count(),
                            )
                        } else {
                            format!(
                                "【八极寻珍 {}/8】采得原子奇材 {}份 · 隐士偏方 {}/8",
                                bio.frontiers_conquered_count(),
                                bio.total_rare_ingredients(),
                                bio.tricks_learned_count(),
                            )
                        },
                        if en {
                            "Desert · Wasteland · Glacier · Swamp · Rainforest · Volcano · Deep Ocean · Hermit Peaks · [A] Expedition".to_owned()
                        } else {
                            "大漠·荒原·冰川·沼泽·热带密林·火山·深海·幽谷绝峰 · [A] 赴下一极境采珍"
                                .to_owned()
                        },
                        Color::srgb(0.38, 0.90, 0.84),
                    ),
                    3 => (
                        icons.biopic[3].clone(),
                        if en {
                            format!(
                                "[Maniac Vault & Viceroy Heists {}/4] Legendary Cookers Liberated: {}/8",
                                bio.vaults_raided_count(),
                                bio.cookers_owned_count(),
                            )
                        } else {
                            format!(
                                "【窃鼎闯府 {}/4】夜闯节度使/权相秘库 · 夺传世厨器 {}/8",
                                bio.vaults_raided_count(),
                                bio.cookers_owned_count(),
                            )
                        },
                        if en {
                            "Salt-Viceroy Ice Vault · Chancellor Cellar · Windcliff Armory · Taihu Jade Pavilion · [A] Heist".to_owned()
                        } else {
                            "不窃金银只为宝镬老酵：盐铁冰窖/权相秘库/听风铁窖/太湖冰殿 · [A] 夜闯"
                                .to_owned()
                        },
                        Color::srgb(0.98, 0.48, 0.34),
                    ),
                    4 => (
                        icons.biopic[4].clone(),
                        if en {
                            format!(
                                "[Spinoza Power Web · 10 Cast] Spouse: {} · Affect: {} · Envy {}%",
                                if bio.married_to_spouse {
                                    "Married (Su Qingheng)"
                                } else {
                                    "Courting"
                                },
                                bio.dominant_affect.label_en(),
                                bio.rival_envy_pressure / 100,
                            )
                        } else {
                            format!(
                                "【情火权网 · 斯宾诺莎十人图】姻缘:{} · 情动:{} · 权贵嫉火{}%",
                                if bio.married_to_spouse {
                                    "与苏青蘅结发"
                                } else {
                                    "同灶相知"
                                },
                                bio.dominant_affect.label_zh(),
                                bio.rival_envy_pressure / 100,
                            )
                        },
                        if en {
                            "Mentor Zhou · Smith Lu · Spouse Su · Brigade · Salt Viceroy · Imperial Chief · Sonic Cult · [A] Vow".to_owned()
                        } else {
                            "友情/爱情/婚姻/师徒/嫉火(Invidia)/听味先锋教派动态博弈 · [A] 结发聚义"
                                .to_owned()
                        },
                        Color::srgb(0.98, 0.64, 0.74),
                    ),
                    5 => (
                        icons.biopic[5].clone(),
                        if en {
                            format!(
                                "[Decadent Banquet Trial] {} · Conatus Power {}%",
                                if bio.decadent_banquet_won {
                                    "VICTORY — Honest Charcoal Bowl Shattered Vanity"
                                } else {
                                    "PENDING — Imperial Court & Viceroy Ambush"
                                },
                                bio.conatus_power_bps / 100,
                            )
                        } else {
                            format!(
                                "【暗宴试炼 · The Menu × 食神】{} · 努力(Conatus){}%",
                                if bio.decadent_banquet_won {
                                    "已破浮华暗宴（满座落泪折服）"
                                } else {
                                    "待赴御膳总管浮华暗宴"
                                },
                                bio.conatus_power_bps / 100,
                            )
                        },
                        if en {
                            "Shatter elitist decadence & dissolve rival Invidia with one humble memory bowl · [A] Confront".to_owned()
                        } else {
                            "以一碗炭火记忆葱油饭击穿权贵浮华，化嫉火为敬畏 · [A] 赴宴破局"
                                .to_owned()
                        },
                        Color::srgb(0.98, 0.80, 0.34),
                    ),
                    6 => (
                        icons.biopic[6].clone(),
                        if en {
                            format!(
                                "[Bergson Matter & Memory Cone] {} Imprints · Durée {}bps · Hash #{:08x}",
                                bio.memory_cone.len(),
                                bio.duree_depth_bps,
                                bio.memory_cone_hash as u32,
                            )
                        } else {
                            format!(
                                "【柏格森物质与记忆圆锥】已凝{}层记忆 · 绵延(Durée){}bps · #{:08x}",
                                bio.memory_cone.len(),
                                bio.duree_depth_bps,
                                bio.memory_cone_hash as u32,
                            )
                        },
                        if en {
                            "Every lived trial contracts into sensory apex S — irreversible qualitative time · [A] Synthesize".to_owned()
                        } else {
                            "倒置圆锥 S-AB：人生全部经历收缩入舌尖一点，不可逆绵延塑味 · [A] 创味"
                                .to_owned()
                        },
                        Color::srgb(0.58, 0.82, 0.98),
                    ),
                    _ => {
                        let ep_cnt = bio.epiphanies.len();
                        let ep_desc = bio.epiphanies.last().map_or_else(
                            || {
                                if en {
                                    "Press [A] to contract Memory Cone into an unrepeatable 64-bit Epiphany Dish".to_owned()
                                } else {
                                    "按 [A] 收缩全部记忆圆锥 × 八极原子奇材 × 传世宝镬创制无穷新味".to_owned()
                                }
                            },
                            |ep| {
                                if en {
                                    format!("Latest: {} [#{:08x}]", ep.title_en, ep.epiphany_hash as u32)
                                } else {
                                    format!("最新绝味：{} [#{:08x}]", ep.title_zh, ep.epiphany_hash as u32)
                                }
                            },
                        );
                        (
                            icons.biopic[7].clone(),
                            if en {
                                format!(
                                    "[Creative Evolution Infinity · {} Dishes] Spinoza Amor Intellectualis",
                                    ep_cnt
                                )
                            } else {
                                format!(
                                    "【创造进化 · 无穷圣味 ({}道)】斯宾诺莎神即自然 × 理智之爱",
                                    ep_cnt
                                )
                            },
                            ep_desc,
                            Color::srgb(0.98, 0.88, 0.46),
                        )
                    }
                }
            }
            DrawerTab::Equipped => (
                icons.equip[0].clone(),
                String::new(),
                String::new(),
                muted_c,
            ),
        }
    };

    for (ri, mut im) in &mut row_icon_q {
        let (handle, _, _, _) = make_row(ri.0);
        im.image = handle;
    }
    for (rt, mut txt, mut col) in &mut row_t_q {
        let (_, title, _, c) = make_row(rt.0);
        txt.0 = title;
        col.0 = c;
    }
    for (rm, mut txt) in &mut row_m_q {
        let (_, _, meta, _) = make_row(rm.0);
        txt.0 = meta;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vis18_character_drawer_never_clips_horizontally_across_16_10_3_2_4_3_and_720p() {
        for (w, h) in [
            (1024.0_f32, 768.0_f32), // 4:3
            (1440.0, 960.0),         // 3:2
            (1280.0, 720.0),         // 16:9 720p
            (1280.0, 800.0),         // 16:10 Steam Deck
            (1680.0, 1050.0),        // 16:10
            (1920.0, 1200.0),        // 16:10 WUXGA
            (1920.0, 1080.0),        // 16:9 1080p
            (2560.0, 1600.0),        // 16:10 WQXGA
            (3840.0, 2160.0),        // 16:9 4K
        ] {
            let scale = crate::hud::presentation::design_scale(w, h);
            let virtual_w = w / scale;
            let drawer_w = drawer_panel_width(virtual_w);
            let margin_each_side = (virtual_w - drawer_w) * 0.5;
            assert!(
                drawer_w <= virtual_w - 32.0,
                "drawer ({drawer_w:.1}px) clips or crowds virtual width ({virtual_w:.1}px) at {w}x{h}"
            );
            assert!(
                margin_each_side >= 16.0,
                "insufficient horizontal margin ({margin_each_side:.1}px) at {w}x{h}"
            );
        }
    }
}
