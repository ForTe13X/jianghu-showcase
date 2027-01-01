//! Regenerate the effects from an existing recording without a window,
//! renderer, simulation or audio device. Preserve per-bus order, since
//! adjacent cues share the same presentation-only pitch sequence.

use super::{RecordedEffects, SAMPLE_RATE, SAMPLES_PER_SIM_TICK, ShowcaseAudioRecorder};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{BufReader, BufWriter, Write},
    path::Path,
};

const FORMAT: u8 = 1;
const MAX_BYTES: u64 = 32 * 1024 * 1024;
const MAX_SECONDS: usize = 600;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Take<T> {
    format: u8,
    frames: u32,
    fps: u32,
    ticks_per_second: u32,
    cues: T,
}

impl RecordedEffects {
    pub(super) fn len(&self) -> usize {
        self.events.len()
            + self.sku_events.len()
            + self.wildlife_cues.len()
            + self.combat_acoustic_events.len()
            + self.locomotion_steps.len()
            + self.battle_foley.len()
    }

    fn check(&self) -> Result<(), String> {
        let limit = MAX_SECONDS as u64 * 60;
        let valid = |t: u64, p: f32, g: f32| {
            t <= limit && (-1.0..=1.).contains(&p) && (0.0..=4.0).contains(&g)
        };
        if self.len() > 100_000
            || self.events.iter().any(|(t, e)| !valid(*t, e.pan, e.gain))
            || self
                .sku_events
                .iter()
                .any(|(t, _, p, g)| !valid(*t, *p, *g))
            || self
                .wildlife_cues
                .iter()
                .any(|(t, e)| !valid(*t, e.pan, e.gain))
            || self.combat_acoustic_events.iter().any(|(t, _)| *t > limit)
            || self.locomotion_steps.iter().any(|e| {
                !valid(e.rel_tick, e.pan, e.gain)
                    || !e.event.impact_speed_mps.is_finite()
                    || !e.event.world_pos.is_finite()
            })
            || self.battle_foley.iter().any(|e| {
                !valid(e.rel_tick, e.pan, e.gain) || !(0.0..=2.0).contains(&e.intensity_01)
            })
        {
            return Err("invalid timing, level or number of effects".into());
        }
        Ok(())
    }
}

impl ShowcaseAudioRecorder {
    fn take(&self, frames: u32, fps: u32) -> Take<&RecordedEffects> {
        Take {
            format: FORMAT,
            frames,
            fps,
            ticks_per_second: 60,
            cues: &self.cues,
        }
    }

    pub(crate) fn save_cues(&self, path: &Path, frames: u32, fps: u32) -> Result<(), String> {
        self.check_market()?;
        self.cues.check()?;
        let file = File::create_new(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut w = BufWriter::new(file);
        serde_json::to_writer(&mut w, &self.take(frames, fps)).map_err(|e| e.to_string())?;
        w.flush().map_err(|e| e.to_string())
    }
}

impl Take<RecordedEffects> {
    fn mix(&self) -> Result<Vec<u8>, String> {
        if self.format != FORMAT
            || self.fps == 0
            || self.fps > 240
            || self.frames == 0
            || self.frames > self.fps * MAX_SECONDS as u32
            || self.ticks_per_second as usize * SAMPLES_PER_SIM_TICK != SAMPLE_RATE as usize
        {
            return Err("invalid cue sheet version, time base or duration".into());
        }
        self.cues.check()?;
        // Trim the reverb at the picture cut, including a partial tick at
        // non-divisor rates. Events past the cut are silent, as in the MP4.
        let rate = u64::from(self.fps);
        let n = ((u64::from(self.frames) * u64::from(SAMPLE_RATE) + rate / 2) / rate) as usize;
        Ok(self.cues.finish_mix(vec![0.; n], vec![0.; n]))
    }
}

pub(crate) fn remix(src: &Path, out: &Path) -> Result<(), String> {
    let file = File::open(src).map_err(|e| format!("{}: {e}", src.display()))?;
    let meta = file.metadata().map_err(|e| e.to_string())?;
    if !meta.is_file() || meta.len() > MAX_BYTES {
        return Err("expected a cue sheet smaller than 32 MiB".into());
    }
    let take: Take<RecordedEffects> =
        serde_json::from_reader(BufReader::new(file)).map_err(|e| e.to_string())?;
    if out.try_exists().map_err(|e| e.to_string())? {
        return Err(format!("choose a new review directory: {}", out.display()));
    }
    let pcm = take.mix()?;
    fs::create_dir(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let path = out.join("foley.wav");
    File::create_new(&path)
        .and_then(|mut f| f.write_all(&pcm))
        .map_err(|e| e.to_string())?;
    println!(
        "[foley] {} frames @ {} fps, {} recorded cues, stereo {} Hz -> {}",
        take.frames,
        take.fps,
        take.cues.len(),
        SAMPLE_RATE,
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio_synth::{M78AmbientCueKind, M78WildlifeCue, review};
    use jianghu_core::sku_fx::SkuSfxClass;

    #[test]
    fn film_clock_follows_the_cut_through_fast_travel_and_short_steps() {
        use jianghu_sim::{SimAudioEvent, SimAudioKind};
        let mut rec = ShowcaseAudioRecorder::new();
        let mut tick = 37_000;
        // Double-speed travel, a displacement-limited frame, then realtime.
        for (f, budget, actual) in [(0, 4, 4), (1, 4, 1), (2, 2, 2), (3, 2, 2)] {
            rec.begin_frame(f, 30, tick, budget);
            for _ in 0..actual {
                tick += 1;
                rec.record(
                    tick,
                    [SimAudioEvent {
                        tick,
                        kind: SimAudioKind::Dash,
                        pan: 0.,
                        gain: 0.2,
                    }],
                );
            }
        }
        let offsets: Vec<_> = rec.cues.events.iter().map(|(t, _)| *t).collect();
        assert_eq!(offsets, [0, 0, 1, 1, 2, 4, 5, 6, 7]);
        assert_eq!(rec.max_rel_tick, 7);
        // The last footfall starts inside the picture, even at 60 fps.
        rec.begin_frame(1799, 60, tick, 1);
        rec.record_wildlife_cues(
            tick + 1,
            [M78WildlifeCue {
                kind: M78AmbientCueKind::KoiSplash,
                pan: 0.4,
                gain: 0.36,
            }],
        );
        assert_eq!(rec.cues.wildlife_cues[0].0, 1799);
    }

    #[test]
    fn replay_preserves_sample_offsets_and_voice_order_across_all_six_buses() {
        let mut rec = ShowcaseAudioRecorder::new();
        rec.record(0, []);
        review::stage(&mut rec);
        rec.record_wildlife_cues(
            3,
            [M78WildlifeCue {
                kind: M78AmbientCueKind::KoiSplash,
                pan: 0.4,
                gain: 0.36,
            }],
        );
        rec.cues
            .sku_events
            .push((8, SkuSfxClass::CeramicClinkPour, -0.7, 0.28));
        rec.record_contact(crate::audio_synth::contact::bind(12));

        // Finish between 60 Hz ticks, during a blade exchange.
        let json = serde_json::to_vec(&rec.take(177, 29)).unwrap();
        let copy: Take<RecordedEffects> = serde_json::from_slice(&json).unwrap();
        let replay = copy.mix().unwrap();
        let n = (177 * 48_000 + 14) / 29;
        let direct = rec.cues.finish_mix(vec![0.; n], vec![0.; n]);
        assert_eq!(replay.len(), 44 + n * 4);
        assert!(replay[44..].iter().any(|&x| x != 0));
        assert!(replay == direct, "replay changed the PCM");
    }

    #[test]
    fn invalid_timebase_level_or_offset_never_reaches_the_mixer() {
        let mut rec = ShowcaseAudioRecorder::new();
        rec.record(0, []);
        review::stage(&mut rec);
        let json = serde_json::to_vec(&rec.take(23, 60)).unwrap();
        let mut copy: Take<RecordedEffects> = serde_json::from_slice(&json).unwrap();
        copy.format = 0;
        assert!(copy.mix().is_err());
        copy.format = FORMAT;
        copy.fps = 0;
        assert!(copy.mix().is_err());
        copy.fps = 60;
        copy.frames = u32::MAX;
        assert!(copy.mix().is_err());
        copy.frames = 23;
        copy.cues.events[0].1.gain = -1.;
        assert!(copy.mix().is_err());
        copy.cues.events[0].1.gain = 0.4;
        copy.cues.events[0].0 = u64::MAX;
        assert!(copy.mix().is_err());
    }
}
