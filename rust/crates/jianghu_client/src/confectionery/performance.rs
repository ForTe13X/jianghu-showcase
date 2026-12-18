//! Bind the two real armatures once. Sample animation first, pose the
//! upper body for the counter, then let Bevy propagate the result. Feet
//! and lower-body animation stay in the actor's locomotion space.
use super::{Beat, Sale, SimWorld, WorldRegionId, ease, point, shop};
use crate::{FrameSimDelta, SimRes};
use bevy::{prelude::*, transform::helper::TransformHelper};

mod service;
use service::{Reply, ServiceArm};

const HIPS: usize = 0;
const SPINE: usize = 1;
const CHEST: usize = 2;
const NECK: usize = 3;
const HEAD: usize = 4;
const EYES: [usize; 2] = [5, 6];
const CLAVICLE: usize = 7;
const UPPER: usize = 8;
const FOREARM: usize = 9;
const HAND: usize = 10;
const PADS: [usize; 2] = [11, 12];
// Rest vertices transformed by the inverse bind matrices of their
// single owning joints. Validate against the packaged meshes in tests.
// R_Fingers after the merchant's bind-space relaxation. A test below
// reconstructs it from the GLB through the live fitting function.
const SELLER_PAD: Vec3 = Vec3::new(-0.003_320_2, 0.085_330_8, 0.005_825);
const BUYER_PAD: Vec3 = Vec3::new(0.0240395, 0.0544733, 0.0394384);
const BUYER_THUMB: Vec3 = Vec3::new(-0.0061157, 0.0974495, 0.0045031);
const MOUTH: Vec3 = Vec3::new(0., -0.039, 0.102);
const OFF_CLAVICLE: usize = 13;
const OFF_UPPER: usize = 14;
const OFF_FOREARM: usize = 15;
const OFF_HAND: usize = 16;
const OFF_FINGERS: usize = 17;
const N: usize = 18;
const PARENT: [usize; N] = [
    0,
    HIPS,
    SPINE,
    CHEST,
    NECK,
    HEAD,
    HEAD,
    CHEST,
    CLAVICLE,
    UPPER,
    FOREARM,
    HAND,
    HAND,
    CHEST,
    OFF_CLAVICLE,
    OFF_UPPER,
    OFF_FOREARM,
    OFF_HAND,
];

#[derive(Component)]
pub(crate) struct Performer {
    pub(crate) seller: bool,
    pub(crate) nodes: Option<[Entity; N]>,
    last: Option<([Quat; N], [Quat; N])>,
    look: Option<(Vec2, Vec2)>,
    incline: f32,
    arm: ServiceArm,
    reply: Reply,
}

impl Performer {
    pub(crate) fn new(seller: bool) -> Self {
        Self {
            seller,
            nodes: None,
            last: None,
            look: None,
            incline: 0.,
            arm: ServiceArm::default(),
            reply: Reply::default(),
        }
    }

    fn bind(&mut self, root: Entity, kids: &Query<&Children>, names: &Query<&Name>) {
        let keys = if self.seller {
            [
                "Hips",
                "Spine",
                "Chest",
                "Neck",
                "Head",
                "Eye.L",
                "Eye.R",
                "R_Shoulder",
                "R_UpperArm",
                "R_Forearm",
                "R_Hand",
                "R_Fingers",
                "R_Thumb",
                "L_Shoulder",
                "L_UpperArm",
                "L_Forearm",
                "L_Hand",
                "L_Fingers",
            ]
        } else {
            [
                "Hips",
                "Spine",
                "Chest",
                "Neck",
                "Head",
                "Eye.L",
                "Eye.R",
                "L_Shoulder",
                "L_UpperArm",
                "L_Forearm",
                "L_Hand",
                "L_Fingers",
                "L_Thumb",
                "R_Shoulder",
                "R_UpperArm",
                "R_Forearm",
                "R_Hand",
                "R_Fingers",
            ]
        };
        let mut nodes = [Entity::PLACEHOLDER; N];
        for id in kids.iter_descendants(root) {
            if let Ok(label) = names.get(id)
                && let Some(i) = keys.iter().position(|k| *k == label.as_str())
            {
                nodes[i] = id;
            }
        }
        if !nodes.contains(&Entity::PLACEHOLDER) {
            self.nodes = Some(nodes);
        }
    }
}

struct Body {
    local: [Transform; N],
    world: [Transform; N],
}
impl Body {
    fn refresh(&mut self, i: usize) {
        self.world[i] = self.world[PARENT[i]].mul_transform(self.local[i]);
    }
    fn set(&mut self, i: usize, global: Quat) {
        self.local[i].rotation = (self.world[PARENT[i]].rotation.inverse() * global).normalize();
        self.refresh(i);
    }
    fn pos(&self, i: usize) -> Vec3 {
        self.world[i].translation
    }
    fn rot(&self, i: usize) -> Quat {
        self.world[i].rotation
    }
}

/// Plate axis, direction of travel and hands use measured fixture and
/// rest coordinates, not frame numbers, camera position or world time.
#[derive(Clone, Copy)]
struct Carry {
    point: Vec3,
    hand: Quat,
    offset: Vec3,
    reach: f32,
    tray: f32,
}

impl Carry {
    // Wrist-space centre after fitting the two fluted surfaces. The
    // earlier centre left the index just inside the fold at pickup.
    const GRASP: Vec3 = Vec3::new(0.057_968_7, 0.137_229_7, 0.052_203_6);
    fn palm_down() -> Quat {
        Quat::from_rotation_x(0.28) * Quat::from_mat3(&Mat3::from_cols(Vec3::Y, Vec3::Z, Vec3::X))
    }

    fn sell(b: Beat) -> Self {
        if let Some(r) = b.replate {
            // Wrist-space centre measured between the right index and
            // thumb after the flex. The pastry and the grip turn together.
            return Self {
                point: r.hand_centre(),
                hand: r.portion.rotation * super::reserve::Replate::grip(),
                offset: Vec3::new(-0.051_757_8, 0.122_526_5, 0.046_610_4),
                reach: r.reach,
                tray: 1.,
            };
        }
        let hand = Self::palm_down();
        // Body vertex 2311, fully weighted to R_Fingers after the
        // hand relaxation. Follow the raised lip with a rounded pad.
        let offset = Vec3::new(0., 0.101817, 0.)
            + crate::actors::presence::finger_rotation(false, 0.09) * SELLER_PAD;
        let release = ease(b.tick, 168., 189.);
        let clear = 1. - ease(b.tick, 17., f32::from(super::SLIDE_TICK)) + release;
        Self {
            point: b.edge() + Vec3::Y * (0.064 * clear)
                - Vec3::Z * (0.028 * clear + 0.040 * release),
            hand,
            offset,
            reach: b.chef,
            tray: 0.,
        }
    }
    fn buy(b: Beat, mouth: Vec3) -> Self {
        let collect = Vec3::new(-0.077, -0.021, 0.9968).normalize();
        let normal = Vec3::new(-0.963, -0.257, -0.080);
        let axis = collect.cross(normal).normalize();
        let grasp =
            Quat::from_mat3(&Mat3::from_cols(collect, axis.cross(collect), axis).transpose())
                .normalize();
        // Roll the little-finger side out. The thumb stays under the
        // pastry and the palm follows the elbow from below the jaw.
        let roll = Quat::from_axis_angle(Vec3::new(1., -1.6, 1.54).normalize(), 2.10);
        let carry = b.lift * (1. - ease(b.tick, 178., 219.));
        // Show the folded edge and bring it up under the lower lip.
        // Rotate the whole pinch about the centre of the pastry so that
        // neither pad slides and the cut runs through the contact point.
        let taste = b.tick - f32::from(super::GIVE_TICK);
        let tilt = ease(taste, 25., 55.) * (1. - ease(taste, 70., 110.));
        let turn = Quat::from_euler(EulerRot::YZX, -0.189 * tilt, -0.332 * tilt, -0.09 * tilt);
        let hand = turn * grasp.slerp(roll * grasp, carry);
        // The raised lip stays between the index and thumb.
        // The wrist remains free as the pastry turns toward the mouth.
        let offset = Self::GRASP;
        let held = mouth
            + Vec3::new(-0.014, -0.016, -0.066)
            + Vec3::new(0.009, 0.007, 0.038) * b.bite
            + Vec3::new(0.011 + 0.001 * b.bite, -0.006, 0.005) * tilt;
        let rest = point(shop::PLATE_X, shop::CASE_TOP + 44, shop::PLATE_END);
        let approach = 1. - ease(b.tick, 71., 96.);
        // Lift on the customer side of the lacquer first. During the
        // crossfade out of idle the fingers trail much lower than the
        // final pinch. Only extend once they can pass above the corner.
        let outside = 1. - ease(b.tick, 67., 90.);
        let lip = super::metres(shop::CASE_Z + shop::CASE_HALF.1 - shop::PLATE_END);
        let lift = b.lift;
        let lower = ease(b.tick, 179., 213.);
        let point = rest.lerp(held, lift)
            + Vec3::new(-0.044, 0.070, -0.024) * (4. * lift * (1. - lift))
            + Vec3::new(-0.065, 0.126, 0.105) * approach
            + Vec3::new(-0.032, 0.028, lip + 0.090 - 0.105) * outside
            // Clear the raised outer lip before descending into the bowl.
            + Vec3::Y * (0.013 * 4. * approach * (1. - approach))
            + Vec3::new(-0.214, -0.504, -0.210) * lower;
        Self {
            point,
            hand,
            offset,
            reach: b.buyer,
            tray: 0.,
        }
    }
    // The body leads the invitation. Turn the palm up towards the cake
    // before turning it over to slide the plate. Reaching from a generic
    // craft loop left the arms holding an invisible bowl between orders.
    fn present(self, amount: f32, plated: bool, turn: f32) -> Self {
        if amount <= 0. || self.reach >= 1. {
            return self;
        }
        let wrist = point(
            shop::X - if plated { 266 } else { 311 },
            shop::CASE_TOP + 142,
            shop::Z - 452,
        );
        let open = Quat::from_rotation_y(if plated { 0.31 } else { -0.17 })
            * Quat::from_rotation_x(0.09)
            * Quat::from_rotation_z(2.12)
            * Quat::from_mat3(&Mat3::from_cols(Vec3::Y, Vec3::Z, Vec3::X));
        let reach = amount + (1. - amount) * self.reach;
        let take = self.reach / reach;
        Self {
            point: wrist.lerp(self.wrist(), take),
            // Start pronating as the customer steps in. Stay palm down
            // from the refill to the push, even while drawing back.
            hand: open.slerp(Self::palm_down().slerp(self.hand, take), turn.max(take)),
            offset: Vec3::ZERO,
            reach,
            tray: self.tray,
        }
    }
    fn wrist(self) -> Vec3 {
        self.point - self.hand * self.offset
    }
}

// In the service pose the arms are free to bend, never to stretch.
// Preserve both segment lengths. Solve the wrist's full orientation
// separately so the pad normal follows the object even over a bent arm.
fn bend(a: Vec3, b: Vec3, c: Vec3, goal: Vec3, pole: Vec3) -> Option<(Vec3, Vec3)> {
    let upper = b.distance(a);
    let lower = c.distance(b);
    let ray = goal - a;
    let axis = ray.try_normalize()?;
    if upper.min(lower) < 0.05 {
        return None;
    }
    let d = ray
        .length()
        .clamp((upper - lower).abs() + 0.0001, upper + lower - 0.0001);
    let x = (d * d + upper * upper - lower * lower) / (2. * d);
    let side = (pole - axis * axis.dot(pole)).try_normalize()?;
    let elbow = a + axis * x + side * (upper * upper - x * x).max(0.).sqrt();
    Some((elbow, a + axis * d))
}
fn buyer_pole(b: Beat) -> Vec3 {
    Vec3::new(-0.74, -1., 0.12 - 0.50 * b.lift)
}

fn arm(body: &mut Body, carry: Carry, seller: bool, b: Beat) {
    let blend = carry.reach;
    if blend == 0. {
        return;
    }
    let old = [UPPER, FOREARM, HAND].map(|id| body.local[id].rotation);
    let a = body.pos(UPPER);
    let mid = body.pos(FOREARM);
    let wrist = body.pos(HAND);
    let pole = if seller {
        // Abduct the elbow when working over the tray. Keep its
        // bend direction continuous when the reach is interrupted.
        Vec3::new(-0.56, -1., -0.54).lerp(Vec3::new(-0.94, -0.62, -0.73), carry.tray)
    } else {
        buyer_pole(b)
    };
    let Some((elbow, target)) = bend(a, mid, wrist, carry.wrist(), pole) else {
        return;
    };
    let swing = |a: Vec3, b: Vec3| Quat::from_rotation_arc(a.normalize(), b.normalize());
    body.set(UPPER, swing(mid - a, elbow - a) * body.rot(UPPER));
    body.refresh(FOREARM);
    body.refresh(HAND);
    // Twist around the forearm, bringing its hand axis close to the
    // prop before asking the wrist to take the remaining bend.
    let axis = (target - elbow).normalize();
    let parent = swing(body.pos(HAND) - body.pos(FOREARM), axis) * body.rot(FOREARM);
    let wrist0 = parent * body.local[HAND].rotation;
    let radial = |v: Vec3| (v - axis * v.dot(axis)).try_normalize();
    let twist = if let (Some(a), Some(c)) = (radial(wrist0 * Vec3::Z), radial(carry.hand * Vec3::Z))
    {
        axis.dot(a.cross(c)).atan2(a.dot(c))
    } else {
        0.
    };
    body.set(
        FOREARM,
        Quat::from_axis_angle(axis, twist.clamp(-1.52, 1.52)) * parent,
    );
    body.set(HAND, carry.hand);
    for (i, q) in [UPPER, FOREARM, HAND].into_iter().zip(old) {
        body.local[i].rotation = q.slerp(body.local[i].rotation, blend);
        body.refresh(i);
    }
    for (i, q) in PADS.into_iter().zip(finger_pose(seller, b)) {
        body.local[i].rotation = body.local[i].rotation.slerp(q, blend);
        body.refresh(i);
    }
}
fn finger_pose(seller: bool, b: Beat) -> [Quat; 2] {
    if seller && let Some(r) = b.replate {
        return [
            Quat::from_rotation_z(0.0825 + 0.12 * r.pinch)
                * Quat::from_xyzw(-0.1232044, 0.1767671, 0.1776576, 0.9602145).normalize(),
            Quat::from_rotation_z(0.1561 - 0.11 * r.pinch)
                * Quat::from_xyzw(0.013785, 0.549506, 0.410291, 0.727677).normalize(),
        ];
    }
    let fingers = if seller {
        crate::actors::presence::finger_rotation(false, 0.09)
    } else {
        Quat::from_rotation_z(-0.31 * ease(b.tick, 72., 96.))
            * Quat::from_xyzw(-0.121958, -0.172545, -0.173242, 0.961947).normalize()
    };
    let thumb = if seller {
        Quat::from_xyzw(0.013785, 0.549506, 0.410291, 0.727677)
    } else {
        Quat::from_xyzw(0.015802, -0.54722, -0.407169, 0.731105)
    };
    [fingers, thumb.normalize()]
}

fn torso(body: &mut Body, seller: bool, b: Beat) {
    // A hand reaches the other side of the display by inclining at
    // the waist and advancing the working shoulder. Hips stay put.
    let weight = if seller {
        b.chef
    } else {
        b.buyer * (1. - 0.84 * b.lift)
    };
    if weight > 0. {
        let base = if seller {
            Quat::IDENTITY
        } else {
            Quat::from_rotation_y(std::f32::consts::PI)
        };
        let (pitch, swing, lean) = if seller && let Some(r) = b.replate {
            // Let the shoulder travel with the working hand. The first
            // row is near the chest, the back row needs a deeper bow.
            let tray = super::reserve::cup(r.slot).translation;
            let row = (tray.z - super::metres(shop::Z) + 0.272) / 0.178;
            let side = (super::metres(shop::X) - tray.x - 0.342) / 0.158;
            let reach = 1. - r.progress;
            (
                0.35 + reach * (0.17 + 0.18 * row + 0.04 * side),
                0.175 + (318. / 1000. - 0.203 * side) * reach,
                0.023 + reach * (0.09 + 0.173 * side),
            )
        } else if seller {
            (0.22 + 0.29 * b.slide, 0.10, 0.)
        } else {
            (0.62, -0.106, 0.)
        };
        let dir = |amount: f32, x: f32| {
            base * Quat::from_euler(
                EulerRot::YXZ,
                swing * amount,
                x + pitch * amount,
                lean * amount,
            )
        };
        let q0 = body.rot(SPINE).slerp(dir(0.65, -0.12), weight);
        body.set(SPINE, q0);
        body.refresh(CHEST);
        body.set(CHEST, body.rot(CHEST).slerp(dir(1., 0.155), weight));
        body.refresh(CLAVICLE);
        let push = if seller { 0.24 } else { -0.32 };
        body.set(
            CLAVICLE,
            Quat::from_rotation_y(push * weight) * body.rot(CLAVICLE),
        );
        for i in NECK..=PADS[1] {
            if i != CLAVICLE {
                body.refresh(i);
            }
        }
    }
}

// Sample the last propagated frame once, before either performer
// writes local rotations. The same one-frame response delay for
// both participants also makes their update order irrelevant.
#[derive(Default)]
struct Attention {
    eyes: [Option<Vec3>; 2],
    food: Option<Vec3>,
}
impl Attention {
    fn remember(&mut self, p: &Performer, globals: &Query<&GlobalTransform>) {
        let Some(ids) = p.nodes else {
            return;
        };
        let (Ok(a), Ok(b)) = (globals.get(ids[EYES[0]]), globals.get(ids[EYES[1]])) else {
            return;
        };
        self.eyes[usize::from(p.seller)] = Some((a.translation() + b.translation()) * 0.5);
        if !p.seller
            && let Ok(wrist) = globals.get(ids[HAND])
        {
            self.food = Some(wrist.transform_point(Carry::GRASP));
        }
    }

    fn partner(&self, seller: bool, guess: Vec3, c: jianghu_sim::sim::confection::Counter) -> Vec3 {
        let mut peer = self.eyes[usize::from(!seller)]
            .filter(|p| p.distance(guess) < 0.90)
            .unwrap_or(guess);
        // Attend first to one eye, then to the other. The price
        // and the reaction give the two characters different cues.
        if c.phase == Sale::Quote {
            let t = f32::from(c.elapsed);
            let k = if seller {
                ease(t, 16., 20.) - ease(t, 55., 59.)
            } else {
                ease(t, 31., 35.) - ease(t, 79., 83.)
            };
            peer.x += if seller {
                0.019 - 0.043 * k
            } else {
                -0.021 + 0.037 * k
            };
        }
        peer
    }
}

fn attend(
    s: &SimWorld,
    body: &mut Body,
    driver: &mut Performer,
    b: Beat,
    dt: f32,
    last: &Attention,
) {
    let seller = driver.seller;
    let eye_height = if seller { 1667 } else { 1594 };
    let peer = if seller {
        point(s.player.x_mm, eye_height, s.player.z_mm)
    } else {
        point(shop::X, eye_height, shop::WORK_Z)
    };
    let cue = super::cue(s);
    let peer = last.partner(seller, peer, cue);
    let work = last
        .food
        .filter(|p| p.distance(b.pastry()) < 1.50)
        .map_or(b.pastry(), |x| b.pastry().lerp(x, ease(b.tick, 108., 122.)));
    let work = b.replate.map_or(work, |r| r.portion.translation);
    let engage = cue.phase != Sale::Ready;
    let follow = if seller {
        let delta = peer - point(shop::X, eye_height, shop::WORK_Z);
        let p = 1. - ease(delta.xz().length(), 2., 3.75);
        if engage {
            1.
        } else {
            p * ease(delta.z, 0.54, 1.)
        }
    } else {
        1.
    };
    let inspect = if let Some(r) = b.replate {
        ease(r.elapsed, 0., if seller { 8. } else { 21. }) * (1. - ease(r.elapsed, 82., 106.))
    } else if seller {
        ease(b.tick, 0., 9.) * (1. - ease(b.tick, 58., 74.))
            + 0.91 * ease(b.tick, 103., 117.) * (1. - ease(b.tick, 148., 173.))
    } else {
        ease(b.tick, 17., 31.) * (1. - ease(b.tick, 125., 148.))
    };
    let origin = (body.pos(EYES[0]) + body.pos(EYES[1])) * 0.5;
    let goal = work.lerp(peer, follow * (1. - inspect));
    let base = if seller {
        Quat::IDENTITY
    } else {
        Quat::from_rotation_y(std::f32::consts::PI)
    };
    let local = base.inverse() * (goal - origin);
    let aim = Vec2::new(
        local.x.atan2(local.z.max(0.22)),
        (-local.y).atan2(local.xz().length().max(0.22)),
    );
    let (head, eyes) = driver.look.get_or_insert((aim * 0.66, aim));
    let t = f32::from(cue.elapsed);
    let greet = seller && cue.phase == Sale::Quote;
    let known = s.hero_build.pantry.lotus_receipts > 0;
    let recognize = greet && known;
    let regular = cue.phase == Sale::Thanks && s.hero_build.pantry.lotus_receipts > 1;
    let incline = if recognize {
        (ease(t, 5., 31.) - ease(t, 42., 76.)) * 0.094
    } else if seller && regular {
        -0.054 * (ease(t, 73., 102.) - ease(t, 108., 129.))
    } else if seller && cue.phase == Sale::Thanks {
        -0.041 * (ease(t, 64., 91.) - ease(t, 96., 119.))
    } else {
        0.
    };
    driver.incline += (incline - driver.incline) * (1. - (-13. * dt).exp());
    let nod = if recognize {
        0.126 * (ease(t, 1., 13.) - ease(t, 13., 28.))
            - 0.054 * (ease(t, 27., 37.) - ease(t, 43., 60.))
    } else if greet {
        0.078 * (ease(t, 9., 18.) - ease(t, 18., 33.))
    } else if !seller && driver.reply.nod > 0. {
        driver.reply.nod
    } else if seller && regular {
        0.128 * (ease(t, 98., 108.) - ease(t, 110., 128.))
    } else if regular {
        0.097 * (ease(t, 74., 84.) - ease(t, 85., 100.))
    } else if seller && cue.phase == Sale::Thanks {
        0.131 * (ease(t, 84., 99.) - ease(t, 99., 119.))
    } else if cue.phase == Sale::Thanks && !seller {
        0.082 * (ease(t, 83., 96.) - ease(t, 96., 112.))
    } else {
        0.
    };
    let desired =
        (aim * 0.72 + Vec2::new(0., nod)).clamp(Vec2::new(-0.53, -0.24), Vec2::new(0.53, 0.60));
    *head = head.lerp(desired, 1. - (-9.1 * dt).exp());
    *eyes = eyes.lerp(aim, 1. - (-36. * dt).exp());
    // Optical +Y on each eye, +Z on the head with the bind pitch removed.
    let pitch = if seller { 0.031 } else { 0.073 };
    let absolute = base
        * Quat::from_euler(
            EulerRot::YXZ,
            head.x,
            head.y - pitch,
            0.055 * head.x + driver.incline,
        );
    let q = body.rot(HEAD).slerp(absolute, 0.86);
    let turn = q * body.rot(HEAD).inverse();
    body.set(NECK, Quat::IDENTITY.slerp(turn, 0.38) * body.rot(NECK));
    body.set(HEAD, q);
    for eye in EYES {
        body.refresh(eye);
    }
    let centre = (body.pos(EYES[0]) + body.pos(EYES[1])) * 0.5;
    let ray = base * Quat::from_euler(EulerRot::YXZ, eyes.x, eyes.y, 0.) * Vec3::Z;
    let distance = (goal - origin).length().max(0.45);
    let focus = origin + distance * ray;
    for eye in EYES {
        let original = body.rot(eye);
        let ray = (focus - centre).normalize_or(ray);
        let inward = (centre - body.pos(eye)) / (focus - centre).length().max(0.45);
        let delta = Quat::from_rotation_arc(original * Vec3::Y, (ray + inward).normalize());
        let target = delta * original;
        body.set(eye, original.rotate_towards(target, 0.36));
    }
}

fn is_present(s: &SimWorld, performer: &Performer, slot: Option<usize>) -> bool {
    if s.active_region != WorldRegionId::QingheTown || s.counter_server().is_none() {
        return false;
    }
    if performer.seller {
        return slot == s.counter_server();
    }
    s.counter_report().is_some()
}

// Run after animation sampling and before hierarchy propagation. The raw
// joint sample may persist when the animation clip has a constant channel.
pub(crate) fn perform(
    sim: Res<SimRes>,
    dt: Res<FrameSimDelta>,
    mut performers: Query<(Entity, &mut Performer, Option<&crate::actors::Hm08NpcRig>)>,
    mut sleeves: Query<&mut crate::actors::sleeves::Sleeves>,
    hierarchy: (Query<&Children>, Query<&Name>),
    previous: Query<&GlobalTransform>,
    mut transforms: ParamSet<(TransformHelper, Query<&mut Transform>)>,
) {
    let s = &sim.0;
    let beat = Beat::new(s.counter);
    let mut last = Attention::default();
    if s.counter.phase != Sale::Ready {
        for (_, p, a) in performers.iter() {
            if is_present(s, p, a.map(|n| n.sim_idx)) {
                last.remember(p, &previous);
            }
        }
    }
    for (root, mut driver, actor) in &mut performers {
        let active = is_present(s, &driver, actor.map(|n| n.sim_idx));
        if !active {
            driver.arm = ServiceArm::default();
            driver.reply = Reply::default();
            driver.look = None;
            driver.incline = 0.;
            if driver.last.is_none() {
                continue;
            }
        }
        if driver.nodes.is_none() {
            driver.bind(root, &hierarchy.0, &hierarchy.1);
        }
        let Some(ids) = driver.nodes else {
            continue;
        };
        let Ok(base) = transforms.p0().compute_global_transform(ids[HIPS]) else {
            driver.nodes = None;
            continue;
        };
        let mut joints = transforms.p1();
        let Ok(mut live) = joints.get_many_mut(ids) else {
            driver.nodes = None;
            continue;
        };
        if let Some((original, solved)) = driver.last.take() {
            for i in 1..N {
                if live[i].rotation == solved[i] {
                    live[i].rotation = original[i];
                }
            }
        }
        if !active {
            continue;
        }
        let local = std::array::from_fn(|i| *live[i]);
        let mut body = Body {
            local,
            world: [base.compute_transform(); N],
        };
        for i in 1..N {
            body.refresh(i);
        }
        let seller = driver.seller;
        let service = seller.then(|| {
            driver
                .arm
                .sample(super::cue(s), beat, s.pastry_plated(), s.tick, dt.seconds)
        });
        let arm_beat = service.map_or(beat, |(pose, _)| pose);
        torso(&mut body, seller, arm_beat);
        // Follow the piece until it has settled, even if the offer ended.
        let look = driver
            .setting_down(s.tick)
            .filter(|b| b.replate.is_some_and(|r| r.progress > 0.))
            .unwrap_or(beat);
        attend(s, &mut body, &mut driver, look, dt.seconds, &last);
        let carry = service.map_or_else(
            || Carry::buy(beat, body.world[HEAD].transform_point(MOUTH)),
            |(_, hand)| hand,
        );
        if seller {
            body.local[OFF_FINGERS].rotation =
                crate::actors::presence::finger_rotation(true, 0.44 - 0.10 * arm_beat.chef);
            body.local[PADS[0]].rotation = crate::actors::presence::finger_rotation(false, 0.26);
        }
        if let Ok(mut fit) = sleeves.get_mut(ids[HIPS]) {
            fit.reserve(seller, carry.reach);
        }
        arm(&mut body, carry, seller, arm_beat);
        let raw = local.map(|x| x.rotation);
        let solved = body.local.map(|x| x.rotation);
        if solved.iter().all(|q| q.is_finite()) {
            for i in 1..N {
                live[i].rotation = solved[i];
            }
            driver.last = Some((raw, solved));
        }
    }
}

impl Performer {
    /// The foremost point of each cornea is on the local gaze axis of
    /// its own pivot. Use the two propagated joints, including glances.
    pub(super) fn corneas(&self, globals: &Query<&GlobalTransform>) -> Option<[Vec3; 2]> {
        let nodes = self.nodes?;
        let [a, b] = EYES.map(|j| {
            globals
                .get(nodes[j])
                .ok()
                .map(|eye| eye.transform_point(Vec3::Y * 0.01492))
        });
        Some([a?, b?])
    }

    pub(super) fn cake(&self, helper: &TransformHelper) -> Option<(Transform, Vec3)> {
        let ids = self.nodes?;
        let hand = helper.compute_global_transform(ids[HAND]).ok()?;
        let head = helper.compute_global_transform(ids[HEAD]).ok()?;
        let grip = Carry::buy(Beat::new(Default::default()), Vec3::ZERO);
        let pastry = Transform::from_translation(hand.transform_point(grip.offset))
            .with_rotation(hand.rotation() * grip.hand.inverse());
        Some((pastry, head.transform_point(MOUTH)))
    }
}

#[derive(serde::Serialize)]
pub(crate) struct JointSample {
    pub eyes: [f32; 3],
    pub gaze: [f32; 3],
    pub head: [f32; 3],
    pub mouth: [f32; 3],
    pub finger: [f32; 3],
    pub thumb: Option<[f32; 3]>,
    pub wrist: [f32; 3],
    pub upper: [f32; 3],
    pub elbow: [f32; 3],
    /// World matrices of the forearm, hand, grouped fingers, thumb
    /// and head for independent skin and contact reconstruction.
    pub skin_pose: [[f32; 12]; 5],
    pub eye_pose: [[f32; 12]; 2],
    pub collar_pose: [[f32; 12]; 3],
    /// Additional joints needed for both sides of the moving neckline.
    /// Spine, working upper arm, opposite shoulder and opposite upper arm.
    pub shoulder_pose: [[f32; 12]; 4],
    pub segments: [f32; 2],
    pub bend_deg: f32,
}

impl Performer {
    // Use propagated transforms. Targets and solver residuals would miss
    // a later animation system clobbering the hand or eye transforms.
    pub(crate) fn sample(&self, global: &Query<&GlobalTransform>) -> Option<JointSample> {
        let e = self.nodes?;
        let joint = |k: usize| global.get(e[k]).ok();
        let eye = [joint(EYES[0])?, joint(EYES[1])?];
        let line = (eye[0].rotation() * Vec3::Y + eye[1].rotation() * Vec3::Y).try_normalize()?;
        let eyes = (eye[0].translation() + eye[1].translation()) * 0.5;
        let head = joint(HEAD)?;
        let hand = joint(HAND)?;
        let upper = joint(UPPER)?;
        let elbow = joint(FOREARM)?;
        let finger =
            joint(PADS[0])?.transform_point(if self.seller { SELLER_PAD } else { BUYER_PAD });
        let thumb = if self.seller {
            None
        } else {
            Some(joint(PADS[1])?.transform_point(BUYER_THUMB).to_array())
        };
        let along = hand.translation() - elbow.translation();
        let skin_pose = [elbow, hand, joint(PADS[0])?, joint(PADS[1])?, head]
            .map(|g| g.affine().to_cols_array());
        Some(JointSample {
            eyes: eyes.to_array(),
            gaze: line.to_array(),
            head: (head.rotation() * Vec3::Z).to_array(),
            mouth: head.transform_point(MOUTH).to_array(),
            finger: finger.to_array(),
            thumb,
            wrist: hand.translation().to_array(),
            upper: upper.translation().to_array(),
            elbow: elbow.translation().to_array(),
            skin_pose,
            eye_pose: eye.map(|t| t.affine().to_cols_array()),
            collar_pose: [joint(CHEST)?, joint(NECK)?, joint(CLAVICLE)?]
                .map(|t| t.affine().to_cols_array()),
            shoulder_pose: [
                joint(SPINE)?,
                upper,
                joint(OFF_CLAVICLE)?,
                joint(OFF_UPPER)?,
            ]
            .map(|t| t.affine().to_cols_array()),
            segments: [
                upper.translation().distance(elbow.translation()),
                along.length(),
            ],
            bend_deg: along.angle_between(hand.rotation() * Vec3::Y).to_degrees(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs::File,
        io::{Read, Seek, SeekFrom},
        path::Path,
    };

    // A re-export may preserve bone names while moving the fingertip.
    // Only touch the two headers, weights, bind matrices and named points.
    fn audit(mesh: &str, pads: &[(usize, &str, Vec3)]) -> Vec<Vec3> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/models/m38_chars")
            .join(format!("{mesh}_fit.glb"));
        let mut source = File::open(path.with_file_name(format!("{mesh}.glb"))).unwrap();
        let mut file = File::open(path).unwrap();
        let mut head = [0u8; 20];
        file.read_exact(&mut head).unwrap();
        assert_eq!(&head[..4], b"glTF");
        let size = u32::from_le_bytes(head[12..16].try_into().unwrap()) as usize;
        assert!(size < 2_000_000);
        let mut payload = vec![0u8; size];
        file.read_exact(&mut payload).unwrap();
        let g: serde_json::Value = serde_json::from_slice(&payload).unwrap();
        assert_eq!(g["buffers"][1]["uri"], format!("{mesh}.glb"));
        assert_eq!(
            g["buffers"][1]["byteLength"],
            source.metadata().unwrap().len()
        );
        assert_eq!(g["meshes"][0]["extras"]["targetNames"][10], "CounterGrip");
        let body = &g["meshes"][0]["primitives"][0]["attributes"];
        let grip = &g["meshes"][0]["primitives"][0]["targets"][10];
        let skin = &g["skins"][0];
        let mut sample = |a: &serde_json::Value, index: usize, elem: usize, component: u32| {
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
            // The fitted wrist overlays a small subset of the original skin.
            // Resolve it here too, so a change to a pad cannot go undetected.
            if let Some(count) = acc["sparse"]["count"].as_u64() {
                let s = &acc["sparse"];
                let ids = &s["indices"];
                let v = &g["bufferViews"][ids["bufferView"].as_u64().unwrap() as usize];
                assert_eq!(ids["componentType"], 5123);
                assert_eq!(v["buffer"], 0);
                assert!(count <= 65535);
                let start = size as u64
                    + 28
                    + v["byteOffset"].as_u64().unwrap_or(0)
                    + ids["byteOffset"].as_u64().unwrap_or(0);
                file.seek(SeekFrom::Start(start)).unwrap();
                let mut keys = vec![0; 2 * count as usize];
                file.read_exact(&mut keys).unwrap();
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
            off += view["byteOffset"].as_u64().unwrap_or(0);
            let (data, start) = match view["buffer"].as_u64() {
                Some(0) => (&mut file, size as u64 + 28),
                Some(1) => (&mut source, 0),
                _ => panic!("unknown buffer"),
            };
            data.seek(SeekFrom::Start(start + off)).unwrap();
            data.read_exact(&mut out[..elem]).unwrap();
            out
        };
        let floats = |a: [u8; 64]| -> [f32; 16] {
            std::array::from_fn(|i| f32::from_le_bytes(a[4 * i..4 * i + 4].try_into().unwrap()))
        };
        let mut offsets = Vec::new();
        for &(id, name, point) in pads {
            let p = floats(sample(&body["POSITION"], id, 12, 5126));
            let bone = usize::from(sample(&body["JOINTS_0"], id, 4, 5121)[0]);
            let weight = floats(sample(&body["WEIGHTS_0"], id, 16, 5126));
            let n = skin["joints"][bone].as_u64().unwrap() as usize;
            assert_eq!(g["nodes"][n]["name"], name);
            let local: [f32; 3] =
                serde_json::from_value(g["nodes"][n]["translation"].clone()).unwrap();
            offsets.push(Vec3::from(local));
            assert_eq!(weight[..4], [1., 0., 0., 0.]);
            let m = Mat4::from_cols_array(&floats(sample(
                &skin["inverseBindMatrices"],
                bone,
                64,
                5126,
            )));
            let vertex: [f32; 3] = p[..3].try_into().unwrap();
            let delta = floats(sample(&grip["POSITION"], id, 12, 5126));
            // The index closes on the refill. The lip and buyer pins
            // remain fixed under the same flexion target.
            if id != 2192 {
                assert!(delta[..3].iter().all(|v| v.abs() < 1e-6));
            }
            let observed = m.transform_point3(
                Vec3::from(vertex) + Vec3::from_array([delta[0], delta[1], delta[2]]),
            );
            assert!(
                observed.distance(point) < 0.00005,
                "{id} {name} {observed:?}"
            );
        }
        offsets
    }

    #[test]
    fn qinghe_grip_points_match_the_packaged_single_weight_vertices() {
        audit(
            "song_merchant_zhang_27j",
            &[(2311, "R_Fingers", SELLER_PAD)],
        );
        let offsets = audit(
            "song_hero_xingzhe_27j",
            &[
                (10467, "L_Fingers", BUYER_PAD),
                (10263, "L_Thumb", BUYER_THUMB),
            ],
        );
        // Use the two closed pad positions, not the nominal radii.
        // Both remain on real facets after the bite, when only the
        // opposite side has broken away.
        let b = Beat::new(jianghu_sim::sim::confection::Counter {
            phase: Sale::Handover,
            elapsed: 100,
            ..Default::default()
        });
        let hold = Carry::buy(b, Vec3::ZERO);
        let whole = crate::confectionery::lotus::lotus();
        let broken = crate::confectionery::lotus::bitten(&whole);
        for (k, r) in finger_pose(false, b).into_iter().enumerate() {
            let p = offsets[k] + r * [BUYER_PAD, BUYER_THUMB][k];
            let local = hold.hand * (p - hold.offset);
            for model in [&whole, &broken] {
                let gap = model
                    .iter()
                    .flat_map(crate::joinery::Batch::facets)
                    .map(|t| distance(local, t))
                    .fold(f32::INFINITY, f32::min);
                assert!(gap < 0.00040, "pad {k}: {}mm", gap * 1000.);
            }
        }
    }

    #[test]
    fn qinghe_the_returning_customers_cake_turns_in_zhangs_right_hand() {
        let pads = [
            (
                2192,
                "R_Fingers",
                Vec3::new(-0.02623763, 0.05260498, 0.02981991),
            ),
            (
                3029,
                "R_Thumb",
                Vec3::new(0.00638066, 0.08264503, 0.00283613),
            ),
        ];
        let offsets = audit("song_merchant_zhang_27j", &pads);
        let model = crate::confectionery::lotus::lotus();
        for (stock_at_pickup, elapsed) in [(9, 38), (6, 51), (1, 72)] {
            let b = Beat::new(jianghu_sim::sim::confection::Counter {
                phase: Sale::Replate,
                elapsed,
                stock_at_pickup,
                ..Default::default()
            });
            let r = b.replate.unwrap();
            let hand = Carry::sell(b);
            for (k, q) in finger_pose(true, b).into_iter().enumerate() {
                let at = hand.wrist() + hand.hand * (offsets[k] + q * pads[k].2);
                let p = r.portion.rotation.inverse() * (at - r.portion.translation);
                let gap = model
                    .iter()
                    .flat_map(crate::joinery::Batch::facets)
                    .map(|v| distance(p, v))
                    .fold(f32::INFINITY, f32::min);
                assert!(gap < 0.00050, "pinch {k}: {} mm", gap * 1000.);
            }
        }
    }

    // Measured parent-space joint spans on the packed seller. Rebuild
    // this part of the chain to exercise the *real* torso and arm solvers.
    // Testing the requested grip alone misses a clamped elbow.
    fn counter_chain() -> Body {
        let mut mannequin = Body {
            local: [Transform::IDENTITY; N],
            world: [Transform::IDENTITY; N],
        };
        mannequin.world[HIPS] =
            Transform::from_translation(point(shop::X - 8, 1006, shop::Z - 865));
        mannequin.local[CHEST].translation = Vec3::Y * 0.124124;
        mannequin.local[CLAVICLE].translation = Vec3::new(-0.022588, 0.268262, 0.023604);
        mannequin.local[UPPER].translation = Vec3::new(-0.158184, -0.037579, -0.001090);
        mannequin.local[FOREARM].translation = Vec3::Y * 0.243113;
        mannequin.local[HAND].translation = Vec3::Y * 0.241491;
        mannequin
    }

    #[test]
    fn qinghe_interrupted_refill_follows_the_actual_pinch_back_to_each_paper() {
        use jianghu_sim::sim::confection::Counter;
        let hand = counter_chain();
        let reset = Counter::default();
        for stock_at_pickup in 1..=9 {
            for elapsed in [42, 55, 71] {
                let c = Counter {
                    phase: Sale::Replate,
                    elapsed,
                    stock_at_pickup,
                    ..default()
                };
                for hz in [20, 30, 60, 120] {
                    let mut driver = ServiceArm::default();
                    driver.sample(c, Beat::new(c), false, 100, 0.);
                    let mut prior = 0;
                    let mut returned = false;
                    for i in 1..=hz {
                        let age = i * 60 / hz;
                        let (b, carry) = driver.sample(
                            reset,
                            Beat::new(reset),
                            false,
                            100 + age,
                            (age - prior) as f32 / 60.,
                        );
                        prior = age;
                        let portion = b.replate.expect("put down before release");
                        if portion.progress == 0. {
                            let cup = super::super::reserve::cup(portion.slot);
                            assert!(
                                portion.portion.translation.distance(cup.translation) < 0.00001
                            );
                            returned = true;
                            break;
                        }
                        let mut pose = Body {
                            local: hand.local,
                            world: hand.world,
                        };
                        for j in SPINE..N {
                            pose.refresh(j);
                        }
                        torso(&mut pose, true, b);
                        arm(&mut pose, carry, true, b);
                        let contact = pose.world[HAND].transform_point(Carry::sell(b).offset);
                        let gap = contact.distance(portion.portion.translation);
                        assert!(
                            gap < 0.0001,
                            "stock {stock_at_pickup} stop {elapsed} {hz} Hz gap {gap}"
                        );
                        let flex = (pose.pos(HAND) - pose.pos(FOREARM))
                            .angle_between(pose.rot(HAND) * Vec3::Y);
                        assert!(flex.to_degrees() < 43.);
                    }
                    assert!(returned)
                }
            }
        }
    }

    #[test]
    fn qinghe_zhang_can_pick_from_every_paper_cup_without_overextension() {
        use jianghu_sim::sim::confection::Counter;
        let mannequin = counter_chain();
        for stock_at_pickup in 1..=9 {
            let mut previous = None;
            for elapsed in 17..=90 {
                let b = Beat::new(Counter {
                    phase: Sale::Replate,
                    elapsed,
                    stock_at_pickup,
                    ..Default::default()
                });
                let mut pose = Body {
                    local: mannequin.local,
                    world: mannequin.world,
                };
                for i in SPINE..N {
                    pose.refresh(i);
                }
                torso(&mut pose, true, b);
                let carry = Carry::sell(b);
                arm(&mut pose, carry, true, b);
                let wrist = pose.pos(HAND);
                let gap = pose.world[HAND]
                    .transform_point(carry.offset)
                    .distance(carry.point);
                let flex = (wrist - pose.pos(FOREARM)).angle_between(pose.rot(HAND) * Vec3::Y);
                assert!(gap < 0.0001, "stock {stock_at_pickup} t{elapsed} gap {gap}");
                assert!(
                    flex.to_degrees() < 43.,
                    "stock {stock_at_pickup} t{elapsed} wrist {}",
                    flex.to_degrees()
                );
                if let Some(p) = previous {
                    assert!(wrist.distance(p) < 0.022);
                }
                previous = Some(wrist);
            }
        }
    }

    fn distance(p: Vec3, [a, b, c]: [Vec3; 3]) -> f32 {
        let n = (b - a).cross(c - a).normalize();
        let edges = [(a, b), (b, c), (c, a)];
        if edges
            .iter()
            .all(|&(u, v)| (v - u).cross(p - u).dot(n) >= 0.)
        {
            return (p - a).dot(n).abs();
        }
        edges
            .into_iter()
            .map(|(u, v)| {
                let t = (p - u).dot(v - u) / (v - u).length_squared();
                p.distance(u.lerp(v, t.clamp(0., 1.)))
            })
            .fold(f32::INFINITY, f32::min)
    }

    #[test]
    fn qinghe_customer_lifts_on_the_near_side_of_the_case_before_reaching() {
        use jianghu_sim::sim::confection::Counter;
        let front = super::super::metres(shop::CASE_Z + shop::CASE_HALF.1);
        let top = super::super::metres(shop::CASE_TOP);
        let mut previous: Option<Vec3> = None;
        for elapsed in 40..=104 {
            let b = Beat::new(Counter {
                phase: Sale::Handover,
                elapsed,
                ..Default::default()
            });
            let reach = Carry::buy(b, Vec3::ZERO);
            // Until the wrist takes over from the hanging arm, keep the
            // aim point in front of the case. Allow the fingers to clear
            // the front edge before descending to the plate.
            if b.buyer < 0.77 {
                assert!(reach.point.z >= front + 0.075);
            }
            if reach.point.z >= front - 0.12 {
                assert!(reach.point.y > top + 0.114);
            }
            if let Some(q) = previous {
                assert!(q.distance(reach.point) < 0.021);
            }
            previous = Some(reach.point);
            if elapsed >= 96 {
                assert!(reach.point.distance(b.pastry()) < 1e-5);
                assert_eq!(reach.reach, 1.);
            }
        }
    }

    #[test]
    fn qinghe_lift_keeps_the_wrist_below_the_mouth() {
        use jianghu_sim::sim::confection::Counter;
        let mouth = point(shop::X, 1590, 6017);
        let mut previous = None;
        for elapsed in 0..=66 {
            let b = Beat::new(Counter {
                phase: Sale::Thanks,
                elapsed,
                ..Default::default()
            });
            let carry = Carry::buy(b, mouth);
            let wrist = carry.wrist();
            let support =
                point(shop::X - 202, 1372, 5895).lerp(point(shop::X - 191, 1422, 6100), b.lift);
            let pole = buyer_pole(b);
            let (elbow, target) = bend(
                support,
                support + Vec3::X * 0.26172,
                support + Vec3::X * 0.26172 + Vec3::Z * 0.27056,
                wrist,
                pole,
            )
            .unwrap();
            let bend = (target - elbow)
                .angle_between(carry.hand * Vec3::Y)
                .to_degrees();
            assert!(bend < 43., "bend {bend} at {elapsed}");
            assert!(target.distance(wrist) < 0.0001);
            assert!(wrist.y < mouth.y - 0.064);
            if let Some(p) = previous {
                assert!(wrist.distance(p) < 0.021);
            }
            previous = Some(wrist);
        }
    }

    #[test]
    fn qinghe_elbow_obeys_bone_lengths_under_clamps_and_bad_input() {
        let a = Vec3::ZERO;
        let b = Vec3::X * 0.243;
        let c = b + Vec3::Y * 0.242;
        for t in [0.0001, 0.02, 0.34, 0.472, 0.485, 2.0] {
            let (e, h) = bend(a, b, c, Vec3::X * t, Vec3::Y).unwrap();
            assert!((e.distance(a) - a.distance(b)).abs() < 0.00001);
            assert!((e.distance(h) - b.distance(c)).abs() < 0.00001);
        }
        assert!(bend(a, b, c, a, Vec3::Y).is_none());
        assert!(bend(a, b, b, c, Vec3::Y).is_none());
    }
}
