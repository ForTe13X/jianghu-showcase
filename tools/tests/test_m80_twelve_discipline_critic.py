import math
import tempfile
import unittest
import wave
from pathlib import Path

import numpy as np

from tools.m80_twelve_discipline_critic import (
    analyze_wav_audio,
    evaluate_twelve_disciplines,
    parse_combat_critic_stdout,
    score_sfx_acoustic,
)


SAMPLE_STDOUT = """
=== M80 Tiered Wuxia Legends Boss Gauntlet & Sekiro/Wukong ACT Combat Critic ===
  [T1] 飞刀浪子 · 沈探花       (古龙意境) | phases=2/2 | novice_win=true(385t) | skilled_win=true(190t,hp=1150) | def=2 mik=2 vlt=0 cln=0 see=1 f3=0 db=1 | viol=0 | hash=4e050e73a04662d3
  [T6] 天下会主 · 雄镇山河      (风云霸业) | phases=3/3 | novice_win=false(139t) | skilled_win=true(474t,hp=1150) | def=4 mik=0 vlt=1 cln=4 see=2 f3=3 db=2 | viol=0 | hash=25914809ab4a6af4
M80_COMBAT_SUMMARY : skilled=6/6 novice=1/6 curve=true act_all=true zero_viol=true | choreo=96.80 physics=98.50 martial=97.40 cultural=98.20 | elapsed=0.2 ms | hash=66d82f96ac7d2879
"""


class TestM80TwelveDisciplineCritic(unittest.TestCase):
    def test_parses_and_passes_complete_sota_m80_bundle(self):
        combat = parse_combat_critic_stdout(SAMPLE_STDOUT)
        self.assertTrue(combat["ok"])
        self.assertEqual(len(combat["duels"]), 2)
        qa = {
            "photorealism": {
                "frames": 16,
                "composite": 97.4,
                "detail": 98.5,
                "naturalism": 97.2,
                "lighting": 95.4,
                "flat_patch_pct": 5.8,
                "oversat_pct": 0.05,
                "visual_defects": 0,
                "track_anomalies": 0,
            },
            "sota_visual_critic": {
                "overall_sota": 94.8,
                "grade": "S",
                "s_or_a_frames": 16,
                "axes": {
                    "depth_grandeur": 91.2,
                    "pbr_coherence": 95.1,
                    "m3_interior_grain": 100.0,
                    "lighting_chiaroscuro": 86.8,
                    "gameplay_readability": 96.4,
                    "structural_botanical": 96.5,
                    "hud_ux_balance": 100.0,
                    "temporal_stability": 99.6,
                },
            },
        }
        audio = {
            "exists": True,
            "has_audio": True,
            "audio_codec": "aac",
            "sample_rate": 48000,
            "channels": 2,
            "audio_kbps": 320.0,
            "video_mbps": 32.1,
        }
        verdicts, overall, all_pass = evaluate_twelve_disciplines(qa, combat, audio, 4, 4)
        self.assertEqual(len(verdicts), 12)
        self.assertTrue(all_pass)
        self.assertGreaterEqual(overall, 94.0)

    def test_negative_control_rejects_missing_audio_and_broken_curve(self):
        combat = {"ok": True, "skilled_clears": 2, "novice_clears": 6, "curve_ok": False, "act_all_ok": False, "zero_viol": False, "choreo": 60.0, "physics": 50.0, "martial": 40.0, "cultural": 60.0}
        qa = {"composite_photorealism": 70.0, "defect_flags_total": 3, "track_anomalies": 5, "sota_visual_critic": {"overall_sota": 72.0, "axes": {}}}
        audio = {"exists": True, "has_audio": False}
        verdicts, _, all_pass = evaluate_twelve_disciplines(qa, combat, audio, 2, 4)
        self.assertEqual(len(verdicts), 12)
        self.assertFalse(all_pass)
        failed = {v.code for v in verdicts if not v.passed}
        self.assertIn("SFX_ACOUSTIC", failed)
        self.assertIn("MARTIAL_ARTS", failed)
        self.assertIn("ACTION_CHOREOGRAPHY", failed)
        self.assertIn("PHYSICS_HITBOX", failed)

    def test_no_hardcoded_96_4_and_rejects_silent_or_clipped_audio(self):
        # Source file must never hardcode `96.4` for SFX score
        src = (Path(__file__).resolve().parent.parent / "m80_twelve_discipline_critic.py").read_text(encoding="utf-8")
        self.assertNotIn("96.4", src)

        # Unmeasured stream-header-only audio is capped at 85.0 and explicitly marked unmeasured
        header_only = {"has_audio": True, "audio_codec": "aac", "sample_rate": 48000, "channels": 2, "audio_kbps": 320.0}
        sc_hdr, ok_hdr, ev_hdr = score_sfx_acoustic(header_only, strict_audio_measurement=False)
        self.assertLessEqual(sc_hdr, 85.0)
        self.assertIn("UNMEASURED_WAVEFORM", ev_hdr)
        self.assertTrue(ok_hdr)
        # Under strict measurement mode, unmeasured waveform MUST FAIL
        _, ok_strict, _ = score_sfx_acoustic(header_only, strict_audio_measurement=True)
        self.assertFalse(ok_strict)

        # Silent audio track (48kHz stereo 320kbps header, but -82 dB silence) MUST FAIL!
        silent = {**header_only, "mean_volume_db": -82.0, "max_volume_db": -78.0}
        sc_sil, ok_sil, ev_sil = score_sfx_acoustic(silent)
        self.assertFalse(ok_sil)
        self.assertLess(sc_sil, 40.0)
        self.assertIn("SILENT_AUDIO", ev_sil)

        # Hard-clipped audio track (peak 0.0 dB, 4% clipped samples) MUST FAIL!
        clipped = {**header_only, "mean_volume_db": -6.0, "max_volume_db": 0.0, "clipped_pct": 4.2}
        sc_clp, ok_clp, ev_clp = score_sfx_acoustic(clipped)
        self.assertFalse(ok_clp)
        self.assertIn("CLIPPED_AUDIO", ev_clp)

        # Real measured WAV waveform with healthy loudness (-14..-16 dB) and headroom (-2 dB) earns high measured score
        scratch = Path(r"E:\tmp\jianghu")
        scratch.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(prefix="m80_wav_", dir=str(scratch)) as td:
            wav_p = Path(td) / "healthy.wav"
            sr = 48000
            t = np.arange(sr // 2, dtype=np.float64) / sr
            # Modulated two-tone percussion/guqin envelope (healthy crest factor ~10-12 dB, peak ~0.65)
            env = np.exp(-3.5 * (t % 0.25))
            sig = 0.65 * env * (0.7 * np.sin(2.0 * math.pi * 220.0 * t) + 0.3 * np.sin(2.0 * math.pi * 660.0 * t))
            pcm = np.stack([sig, sig * 0.92], axis=-1)
            pcm_i16 = np.clip(pcm * 32767.0, -32767, 32767).astype(np.int16)
            with wave.open(str(wav_p), "wb") as wf:
                wf.setnchannels(2)
                wf.setsampwidth(2)
                wf.setframerate(sr)
                wf.writeframes(pcm_i16.tobytes())
            measured = analyze_wav_audio(wav_p)
            self.assertTrue(measured["audio_measured"])
            sc_ok, ok_ok, ev_ok = score_sfx_acoustic(measured, strict_audio_measurement=True)
            self.assertTrue(ok_ok, ev_ok)
            self.assertGreater(sc_ok, 90.0)
            self.assertIn("MEASURED_OK", ev_ok)


if __name__ == "__main__":
    unittest.main()
