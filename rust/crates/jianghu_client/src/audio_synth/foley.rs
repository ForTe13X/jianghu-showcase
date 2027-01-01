//! Mono foley for the live clip baker and the 48 kHz capture mix.
//! The events provide timing, direction and intensity. Nothing here owns a
//! simulation clock or draws from the world's RNG. Cut and source provenance
//! live in tools/art/cut_song_foley.py. All offsets below are milliseconds.

use super::{BattleFoleyClipKind, FootSurface, SAMPLE_RATE, StepEventKind};
use jianghu_sim::sim::SimAcousticEventKind;

const SAMPLES_MS: usize = SAMPLE_RATE as usize / 1_000;

#[derive(Clone, Copy)]
pub(super) struct Sample(&'static [u8]);

impl Sample {
    // The cutter always emits this exact uncompressed RIFF layout. Reject a
    // resave with extra chunks, a different rate or a bad size at build time.
    const fn wav(bytes: &'static [u8]) -> Self {
        let (header, pcm) = bytes.split_at(44);
        assert!(le32(header, 0) == tag(b"RIFF") && le32(header, 4) == bytes.len() - 8);
        assert!(le32(header, 8) == tag(b"WAVE") && le32(header, 12) == tag(b"fmt "));
        assert!(le32(header, 16) == 16 && le32(header, 20) == 0x0001_0001); // PCM mono
        assert!(
            le32(header, 24) == SAMPLE_RATE as usize
                && le32(header, 28) == 2 * SAMPLE_RATE as usize
        );
        assert!(le32(header, 32) == 0x0010_0002 && le32(header, 36) == tag(b"data")); // 16 bit
        assert!(le32(header, 40) == pcm.len() && pcm.len() >= 4 && pcm.len().is_multiple_of(2));
        Self(pcm)
    }

    #[inline]
    fn read(self, cursor: f32) -> f32 {
        let i = cursor as usize;
        let Some(bytes) = self.0.get(i * 2..i * 2 + 4) else {
            return 0.0;
        };
        let a = f32::from(i16::from_le_bytes([bytes[0], bytes[1]]));
        let b = f32::from(i16::from_le_bytes([bytes[2], bytes[3]]));
        (a + (b - a) * (cursor - i as f32)) / 32_768.0
    }

    pub(super) const fn play(self, gain: f32, rate: f32, delay_ms: usize) -> Layer {
        Layer {
            sample: self,
            gain,
            rate,
            delay: delay_ms * SAMPLES_MS,
            skip: 0,
        }
    }
}

const fn tag(bytes: &[u8; 4]) -> usize {
    u32::from_le_bytes(*bytes) as usize
}

const fn le32(header: &[u8], at: usize) -> usize {
    u32::from_le_bytes([header[at], header[at + 1], header[at + 2], header[at + 3]]) as usize
}

macro_rules! samples {
    ($($name:ident => $file:literal),+ $(,)?) => {
        $(pub(super) const $name: Sample = Sample::wav(include_bytes!(
            concat!("../../../../assets/audio/foley/", $file, ".wav")
        ));)+
        #[cfg(test)]
        const BANK: &[(&str,Sample)] = &[$(($file,$name)),+];
    };
}

samples! {
    STEEL_TOUCH => "steel_touch",
    STEEL_BIND => "steel_bind",
    EDGE_DRAG => "edge_drag",
    GUARD => "guard",
    CUT => "cut",
    ZIP => "zip",
    FLICK => "flick",
    PAIR => "pair",
    PASS => "pass",
    WEIGHT => "weight",
    PAD => "pad",
    TIMBER => "timber",
    KNOCK => "knock",
    KICK => "kick",
    SLATS => "slats",
    SNAP => "snap",
    SLEEVE => "sleeve",
    SILK => "silk",
    STONE => "stone",
    GRIT => "grit",
    BOARD => "board",
    EARTH => "earth",
    SOFT => "soft",
    GRASS => "grass",
    HOOF => "hoof",
    SHOE => "shoe",
    CLOP => "clop",
    RINGS => "rings",
    HOOF_PRESS => "hoof_press",
    HOOF_DRAG => "hoof_drag",
    HOOF_TAP => "hoof_tap",
    HOOF_PLANT => "hoof_plant",
    HOOF_KNOCK => "hoof_knock",
    HOOF_SCRAPE => "hoof_scrape",
    SADDLE => "saddle",
    LEATHER => "leather",
    NEIGH => "neigh",
    SPLASH => "splash",
    LIFT => "lift",
    WADE => "wade",
    CUP => "cup",
    POT => "pot",
    SAUCER => "saucer",
    COINS => "coins",
    SHUTTLE => "shuttle",
    CASH => "cash",
    SIZZLE => "sizzle",
    FLARE => "flare",
    BILLOW => "billow",
    EMBER => "ember",
    JAR => "jar",
    SHARDS => "shards",
    HERALD => "herald",
    BUGLE => "bugle",
}

#[derive(Clone, Copy)]
pub(super) struct Layer {
    sample: Sample,
    gain: f32,
    rate: f32,
    delay: usize,
    skip: usize,
}

impl Layer {
    // Slip the microphone recording without changing the cue timestamp.
    fn skip_ms(mut self, ms: usize) -> Self {
        self.skip = ms * SAMPLES_MS;
        self
    }
}

// The fore pair takes the harder shoe transients. The hind pair leans on
// displaced soil. Leather and buckles recur only on selected landings.
pub(super) const HOOF_TAKES: usize = 6;
pub(super) const FORE: [[Layer; 3]; HOOF_TAKES] = [
    [
        HOOF_PRESS.play(0.7, 1.02, 0),
        CLOP.play(0.28, 1.1, 4),
        GRIT.play(0.12, 0.83, 18),
    ],
    [
        CLOP.play(0.66, 0.98, 0),
        HOOF_KNOCK.play(0.6, 0.9, 3),
        EARTH.play(0.195, 0.79, 9),
    ],
    [
        HOOF_DRAG.play(0.68, 1.07, 0),
        SHOE.play(0.39, 1.04, 4),
        GRASS.play(0.112, 0.86, 18),
    ],
    [
        HOOF_PLANT.play(0.74, 0.98, 0),
        SHOE.play(0.37, 1.1, 0),
        LEATHER.play(0.089, 1.23, 21),
    ],
    [
        HOOF_KNOCK.play(0.44, 1.02, 0),
        CLOP.play(0.69, 1.09, 0),
        RINGS.play(0.028, 0.82, 15),
    ],
    [
        HOOF_PRESS.play(0.6, 1.09, 0),
        SHOE.play(0.45, 0.96, 4),
        GRIT.play(0.13, 0.67, 13),
    ],
];
pub(super) const HIND: [[Layer; 3]; HOOF_TAKES] = [
    [
        HOOF.play(0.51, 0.91, 0),
        HOOF_SCRAPE.play(0.31, 0.82, 3),
        EARTH.play(0.21, 0.89, 12),
    ],
    [
        HOOF_TAP.play(0.55, 0.85, 0),
        HOOF.play(0.31, 1.05, 0),
        GRASS.play(0.114, 0.85, 8),
    ],
    [
        HOOF_SCRAPE.play(0.69, 1.03, 0),
        HOOF_PLANT.play(0.26, 0.91, 3),
        SADDLE.play(0.084, 1.05, 5),
    ],
    [
        HOOF.play(0.54, 0.87, 0),
        HOOF_DRAG.play(0.47, 0.92, 1),
        GRIT.play(0.124, 0.61, 22),
    ],
    [
        HOOF_TAP.play(0.64, 0.92, 0),
        EARTH.play(0.26, 0.84, 0),
        HOOF_PRESS.play(0.25, 1.0, 0),
    ],
    [
        HOOF_PLANT.play(0.57, 0.85, 0),
        HOOF.play(0.33, 0.96, 0),
        GRASS.play(0.085, 0.87, 24),
    ],
];

// Four takes per material. Swap the first transient, vary the weight
// and give fragments, liquid and fire their own delayed releases.
pub(super) const MATERIAL_TAKES: usize = 4;

pub(super) const CERAMIC: [[Layer; 3]; MATERIAL_TAKES] = [
    [
        POT.play(0.45, 0.76, 0),
        JAR.play(0.49, 0.89, 5),
        SHARDS.play(0.18, 1.29, 181),
    ],
    [
        SAUCER.play(0.36, 1.04, 0),
        SHARDS.play(0.64, 0.86, 19),
        JAR.play(0.25, 1.18, 56),
    ],
    [
        CUP.play(0.22, 1.04, 0),
        JAR.play(0.53, 1.37, 0),
        SHARDS.play(0.24, 0.92, 65),
    ],
    [
        SHARDS.play(0.62, 1.21, 0),
        JAR.play(0.38, 1.01, 25),
        POT.play(0.28, 1.21, 132),
    ],
];

pub(super) const SPILLS: [[Layer; 2]; MATERIAL_TAKES] = [
    [SPLASH.play(0.6, 1.27, 0), LIFT.play(0.35, 1.03, 93)],
    [LIFT.play(0.71, 0.93, 0), WADE.play(0.52, 1.49, 24)],
    [WADE.play(0.7, 1.24, 0), LIFT.play(0.31, 1.47, 63)],
    [SPLASH.play(0.48, 0.86, 0), WADE.play(0.34, 1.59, 35)],
];

pub(super) const EQUIP: [[Layer; 3]; MATERIAL_TAKES] = [
    [
        SHOE.play(0.44, 1.18, 0),
        STEEL_TOUCH.play(0.46, 0.71, 9),
        EDGE_DRAG.play(0.18, 1.16, 26),
    ],
    [
        SHOE.play(0.41, 1.08, 0),
        STEEL_BIND.play(0.39, 0.85, 8),
        RINGS.play(0.16, 1.24, 48),
    ],
    [
        LEATHER.play(0.18, 1.66, 0),
        EDGE_DRAG.play(0.3, 1.39, 0),
        STEEL_TOUCH.play(0.34, 0.86, 77),
    ],
    [
        GUARD.play(0.41, 0.81, 0),
        EDGE_DRAG.play(0.21, 1.38, 18),
        SHOE.play(0.34, 0.85, 160),
    ],
];

pub(super) const IGNITION: [[Layer; 3]; MATERIAL_TAKES] = [
    [
        FLARE.play(0.62, 1.05, 0),
        BILLOW.play(0.34, 1.16, 0),
        SIZZLE.play(0.38, 0.81, 39),
    ],
    [
        FLARE.play(0.53, 0.84, 0),
        SIZZLE.play(0.43, 0.74, 17),
        EMBER.play(0.37, 1.16, 275),
    ],
    [
        EMBER.play(0.41, 0.77, 1),
        BILLOW.play(0.47, 1.32, 0),
        SIZZLE.play(0.38, 1.04, 11),
    ],
    [
        FLARE.play(0.46, 1.16, 0),
        BILLOW.play(0.29, 0.89, 6),
        SIZZLE.play(0.39, 0.96, 19),
    ],
];

/// A body transient, its surface and optional trailing detail. Schedule
/// them once per cue, ahead of panning, room response and mastering.
pub(crate) struct Voice {
    layers: [Layer; 3],
    count: usize,
}

pub(super) fn voice<const N: usize>(layers: [Layer; N]) -> Voice {
    const {
        assert!(N > 0 && N <= 3);
    }
    let mut all = [layers[0]; 3];
    all[..N].copy_from_slice(&layers);
    Voice {
        layers: all,
        count: N,
    }
}

impl Voice {
    pub(crate) fn pitched(mut self, speed: f32) -> Self {
        for layer in &mut self.layers[..self.count] {
            layer.rate *= speed;
        }
        self
    }

    pub(crate) fn mix(
        &self,
        left: &mut [f32],
        right: &mut [f32],
        start: usize,
        len: usize,
        gl: f32,
        gr: f32,
    ) {
        let end = start.saturating_add(len).min(left.len()).min(right.len());
        for i in start..end {
            let frame = i - start;
            let v = self.at(frame) * release(frame, len);
            left[i] += v * gl;
            right[i] += v * gr;
        }
    }

    #[inline]
    pub(crate) fn at(&self, frame: usize) -> f32 {
        let mut sum = 0.0;
        for layer in &self.layers[..self.count] {
            if frame >= layer.delay {
                let local = frame - layer.delay;
                let cursor = local as f32 * layer.rate + layer.skip as f32;
                // Only a slipped source can begin mid-wave. Fade it in over 4 ms.
                let mut amp = layer.gain;
                if layer.skip > 0 && local < 4 * SAMPLES_MS {
                    let t = local as f32 / (4 * SAMPLES_MS) as f32;
                    amp *= t * t * (3.0 - 2.0 * t);
                }
                sum += layer.sample.read(cursor) * amp;
            }
        }
        sum
    }
}

// Shared short release when a cue is shorter than its source.
#[inline]
pub(crate) fn release(frame: usize, len: usize) -> f32 {
    let fade = (len / 4).clamp(1, 32 * SAMPLES_MS);
    let t = (len.saturating_sub(frame + 1) as f32 / fade as f32).min(1.0);
    t * t * (3.0 - 2.0 * t)
}

// The market, wetland and combat buses share this small set of dry cuts.
// Keep the bell, strings, embers, mill, pastry, paper and brush synthesized.
pub(crate) fn market(sfx: jianghu_core::sku_fx::SkuSfxClass) -> Option<Voice> {
    use jianghu_core::sku_fx::SkuSfxClass::*;
    Some(match sfx {
        CeramicClinkPour => voice([POT.play(0.63, 1.07, 0), LIFT.play(0.33, 0.98, 61)]),
        HotSizzleSlurp => voice([
            POT.play(0.12, 1.07, 0),
            SIZZLE.play(0.39, 1.07, 14),
            LIFT.play(0.31, 1.31, 117),
        ]),
        SilkClothRustle => voice([SLEEVE.play(0.61, 1.18, 0), SILK.play(0.55, 0.98, 164)]),
        WarmWaterSplash => voice([WADE.play(0.48, 1.34, 0), LIFT.play(0.26, 1.06, 140)]),
        IronForgeRing => voice([STEEL_BIND.play(0.68, 0.86, 0), TIMBER.play(0.39, 0.97, 4)]),
        LoomShuttleClack => voice([SHUTTLE.play(0.57, 0.71, 0), TIMBER.play(0.55, 1.26, 136)]),
        CopperCoinCascade => voice([CASH.play(0.72, 1.18, 0), COINS.play(0.50, 1.31, 63)]),
        WoodenClapperOpera => voice([TIMBER.play(0.70, 1.31, 0), SHUTTLE.play(0.47, 0.86, 96)]),
        CrateTimberThud => voice([BOARD.play(0.86, 0.92, 0), KNOCK.play(0.47, 0.8, 14)]),
        CrispPastryCrunch | BronzeChimeBell | IncenseSparkCrackle | BambooPaperRustle
        | StoneMillGrind | InkBrushScrollUnroll | PipaGuqinPluck => return None,
    })
}

pub(super) fn battle(kind: BattleFoleyClipKind) -> Voice {
    use BattleFoleyClipKind::*;
    match kind {
        JianWhoosh => voice([
            CUT.play(0.5, 1.09, 0),
            STEEL_BIND.play(0.165, 1.07, 8),
            FLICK.play(0.26, 0.92, 21),
        ]),
        DadaoCleave => voice([
            WEIGHT.play(0.76, 1.04, 0),
            ZIP.play(0.42, 0.84, 9),
            SLEEVE.play(0.28, 0.88, 12),
        ]),
        QiangThrust => voice([
            FLICK.play(0.90, 1.22, 0),
            SLEEVE.play(0.44, 1.48, 2),
            TIMBER.play(0.18, 1.40, 31),
        ]),
        TieshanSnap => voice([
            SNAP.play(0.98, 1.05, 0),
            SILK.play(0.72, 1.12, 10),
            SHOE.play(0.32, 1.52, 13),
        ]),
        TiegonRush => voice([
            PASS.play(0.78, 0.92, 0),
            SLEEVE.play(0.54, 0.92, 2),
            TIMBER.play(0.37, 0.77, 46),
        ]),
        ShuangbiZip => voice([PAIR.play(0.74, 1.27, 0), FLICK.play(0.56, 1.56, 64)]),
        UnarmedPalm => voice([
            PAD.play(0.76, 1.04, 0),
            SNAP.play(0.70, 0.77, 0),
            SLEEVE.play(0.41, 1.20, 6),
        ]),
        EvadeWindCloth => voice([
            SLEEVE.play(0.82, 0.94, 0),
            PASS.play(0.42, 1.26, 3),
            SILK.play(0.39, 0.84, 52),
        ]),
        ParrySteelClang => voice([
            STEEL_BIND.play(0.93, 0.84, 0),
            KNOCK.play(0.54, 1.27, 0),
            STEEL_TOUCH.play(0.26, 0.72, 14),
        ]),
        // The cut starts at contact. Let cloth and timber speak before
        // the body and hitstop arrive, even on a multi-target sweep.
        HitImpactCut => voice([
            PAD.play(0.52, 1.08, 17),
            TIMBER.play(0.225, 0.8, 4),
            SILK.play(0.29, 0.94, 0),
        ]),
        HitstopVacuumPunch => voice([KICK.play(0.4, 0.77, 19)]),
        Stagger => voice([
            SLEEVE.play(0.74, 1.05, 0),
            GRIT.play(0.54, 1.02, 44),
            RINGS.play(0.17, 0.86, 92),
        ]),
        Fall => voice([
            EARTH.play(0.65, 0.90, 0),
            PAD.play(0.84, 0.79, 109),
            RINGS.play(0.33, 0.72, 165),
        ]),
    }
}

// A heel takes the weight. Toe-off lifts the sole. Turns drag surface
// material further across the attack and let the clothing catch up.
pub(super) fn step(surface: FootSurface, kind: StepEventKind, wet: bool, speed: f32) -> Voice {
    use FootSurface::*;
    use StepEventKind::*;
    let (base, detail) = match (surface, kind) {
        (Stone, HeelStrike) => (STONE.play(1.02, 1.07, 0), SHOE.play(0.62, 1.39, 1)),
        (Stone, ToeOff) => (STONE.play(0.44, 1.42, 0), SHOE.play(0.54, 1.32, 3)),
        (Stone, PivotScuff) => (GRIT.play(0.62, 1.23, 0), GRASS.play(0.58, 1.22, 12)),
        (Timber, HeelStrike) => (BOARD.play(0.95, 0.97, 0), TIMBER.play(0.36, 0.86, 6)),
        (Timber, ToeOff) => (BOARD.play(0.48, 1.31, 0), TIMBER.play(0.50, 1.12, 0)),
        (Timber, PivotScuff) => (TIMBER.play(0.57, 1.15, 0), GRIT.play(0.45, 1.26, 4)),
        (Dirt, HeelStrike) => (EARTH.play(0.97, 1.0, 0), GRASS.play(0.33, 1.34, 6)),
        (Dirt, ToeOff) => (GRIT.play(0.43, 1.5, 0), GRASS.play(0.54, 1.32, 0)),
        (Dirt, PivotScuff) => (GRIT.play(0.58, 0.97, 0), GRASS.play(0.58, 1.02, 7)),
        (Water, HeelStrike) => (SPLASH.play(1.12, 0.94, 0), SOFT.play(0.42, 1.0, 0)),
        (Water, ToeOff) => (LIFT.play(0.82, 1.09, 0), SOFT.play(0.20, 1.18, 0)),
        (Water, PivotScuff) => (WADE.play(0.93, 1.18, 0), GRIT.play(0.31, 1.12, 12)),
        (Grass, HeelStrike) => (SOFT.play(0.77, 0.88, 0), GRASS.play(0.53, 0.96, 0)),
        (Grass, ToeOff) => (GRASS.play(0.58, 1.24, 0), SOFT.play(0.27, 1.12, 0)),
        (Grass, PivotScuff) => (GRASS.play(0.64, 0.83, 0), SOFT.play(0.40, 1.18, 8)),
    };
    let trailing = if wet && surface == Stone {
        LIFT.play(0.47, 1.1, 4)
    } else {
        SLEEVE.play(0.11 + 0.13 * speed, 1.30 + 0.24 * speed, 12)
    };
    voice([base, detail, trailing])
}

/// The room renderer uses contact detail rather than playing back another
/// copy of the same close-miked transient. Returns voice and frame count.
pub(super) fn contact(kind: SimAcousticEventKind, take: usize) -> (Voice, usize) {
    use SimAcousticEventKind::*;
    let (v, ms) = match kind {
        BladeBindRing => (
            match take {
                1 => voice([
                    STEEL_TOUCH.play(0.68, 0.953, 0),
                    TIMBER.play(0.32, 0.88, 5),
                    GUARD.play(0.14, 0.69, 14),
                ]),
                2 => voice([
                    STEEL_BIND.play(0.58, 0.69, 0),
                    KNOCK.play(0.41, 0.95, 1),
                    STEEL_TOUCH.play(0.12, 1.19, 16),
                ]),
                _ => voice([GUARD.play(0.7, 0.76, 0), KNOCK.play(0.26, 1.18, 2)]),
            },
            350,
        ),
        // Slip the long intake. The edge itself lands inside the first
        // nine ticks, with a different attack on each new crossing.
        BladeSlideScrape => (
            match take {
                1 => voice([
                    EDGE_DRAG.play(0.44, 0.94, 6).skip_ms(99),
                    SNAP.play(0.46, 0.78, 0),
                    GUARD.play(0.12, 1.09, 2),
                ]),
                2 => voice([
                    EDGE_DRAG.play(0.4, 1.42, 0).skip_ms(83),
                    STEEL_BIND.play(0.22, 0.89, 3),
                    SILK.play(0.26, 1.27, 0),
                ]),
                _ => voice([
                    EDGE_DRAG.play(0.42, 1.21, 0).skip_ms(94),
                    STEEL_TOUCH.play(0.17, 0.84, 1),
                ]),
            },
            340,
        ),
        WallClank => (
            voice([KNOCK.play(0.74, 0.83, 0), STEEL_TOUCH.play(0.54, 0.61, 1)]),
            275,
        ),
        FlatSlapThud => (
            voice([PAD.play(0.76, 1.25, 0), SNAP.play(0.48, 0.83, 0)]),
            225,
        ),
        FleshCutImpact => (
            match take {
                1 => voice([
                    PAD.play(0.23, 1.23, 5),
                    SILK.play(0.47, 0.8, 0),
                    SNAP.play(0.23, 1.21, 0),
                ]),
                2 => voice([
                    SLEEVE.play(0.54, 1.24, 0),
                    SNAP.play(0.23, 0.66, 1),
                    TIMBER.play(0.36, 0.95, 5),
                ]),
                _ => voice([TIMBER.play(0.37, 0.72, 6), SILK.play(0.48, 1.02, 0)]),
            },
            200,
        ),
        PropShatterWood => (
            match take {
                1 => voice([
                    SLATS.play(0.58, 1.12, 8),
                    TIMBER.play(0.65, 0.76, 2),
                    SNAP.play(0.41, 1.08, 0),
                ]),
                2 => voice([
                    KNOCK.play(0.4, 0.72, 1),
                    SLATS.play(0.61, 0.76, 0),
                    GRIT.play(0.25, 1.06, 67),
                ]),
                _ => voice([SLATS.play(0.7, 0.94, 0), TIMBER.play(0.39, 1.09, 8)]),
            },
            400,
        ),
        PropShatterCeramic => (
            voice([
                POT.play(0.47, 0.64, 0),
                SAUCER.play(0.35, 1.19, 12),
                SHARDS.play(0.39, 1.09, 62),
            ]),
            640,
        ),
        PropShatterStone => (
            voice([KICK.play(0.76, 0.71, 0), SLATS.play(0.65, 0.67, 8)]),
            500,
        ),
        PropShatterMetal => (
            voice([GUARD.play(0.84, 0.69, 0), STEEL_TOUCH.play(0.56, 0.94, 34)]),
            500,
        ),
        FlankerFootstep => (
            match take {
                1 => voice([
                    BOARD.play(0.6, 1.07, 0),
                    GRIT.play(0.39, 1.05, 6),
                    SILK.play(0.12, 1.24, 17),
                ]),
                2 => voice([
                    EARTH.play(0.73, 1.18, 0),
                    STONE.play(0.26, 0.82, 14),
                    SLEEVE.play(0.25, 1.14, 4),
                ]),
                _ => voice([STONE.play(0.75, 1.08, 0), SLEEVE.play(0.26, 1.28, 5)]),
            },
            134,
        ),
        SpellDetonation => (
            voice([
                KICK.play(0.90, 0.56, 0),
                SLATS.play(0.62, 0.76, 3),
                WEIGHT.play(0.44, 0.86, 0),
            ]),
            600,
        ),
        ZmpStairTumble => (
            voice([
                BOARD.play(0.65, 0.82, 0),
                TIMBER.play(0.60, 1.04, 84),
                KNOCK.play(0.72, 0.72, 176),
            ]),
            375,
        ),
    };
    (v, ms * SAMPLES_MS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipped_cuts_have_headroom_silent_edges_and_prompt_attacks() {
        for &(name, sample) in BANK {
            let frames = sample.0.len() / 2;
            let peak = sample
                .0
                .chunks_exact(2)
                .map(|s| i16::from_le_bytes([s[0], s[1]]).unsigned_abs())
                .max()
                .unwrap();
            assert!((20_000..=28_000).contains(&peak), "{name} peak {peak}");
            assert_eq!(sample.read(0.0), 0.0, "{name}");
            assert_eq!(sample.read((frames - 2) as f32), 0.0, "{name}");
            assert_eq!(sample.read(frames as f32), 0.0, "{name}");
            let attack = (0..40 * SAMPLES_MS).any(|i| sample.read(i as f32).abs() > 0.04);
            assert!(attack, "{name} has over 40ms of dead air");
        }
    }

    #[test]
    fn delayed_layer_is_silent_before_contact_and_after_release() {
        let layer = voice([STEEL_TOUCH.play(1.0, 1.0, 16)]);
        let start = 16 * SAMPLES_MS;
        assert!((0..start).all(|i| layer.at(i) == 0.0));
        assert_eq!(layer.at(start + 800), STEEL_TOUCH.read(800.0));
        assert_eq!(layer.at(SAMPLE_RATE as usize), 0.0);
        assert_eq!(release(999, 1000), 0.0);
    }
}
