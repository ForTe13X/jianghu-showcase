import unittest

from tools.m80_twelve_discipline_critic import (
    evaluate_twelve_disciplines,
    parse_combat_critic_stdout,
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


if __name__ == "__main__":
    unittest.main()
