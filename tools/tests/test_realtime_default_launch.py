"""Static entry/authority checks; smoke_launch.gd executes actual owner routes."""
from pathlib import Path
import os
import re
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
WORLD_MAIN = "res://labs/skeleton_lab/main.tscn"
BRIDGE = "res://game/launch/jianghu_start.tscn"


def read(path: str) -> str:
    return (ROOT / path).read_text(encoding="utf-8")


class RealtimeDefaultLaunchStaticTests(unittest.TestCase):
    def test_main_scene_is_the_actual_world_save_owner(self):
        project = read("godot/project.godot")
        self.assertEqual(re.findall(r'^run/main_scene="([^"]+)"', project, re.M), [WORLD_MAIN])
        self.assertIn('renderer/rendering_method="gl_compatibility"', project)
        self.assertIn('window/size/viewport_width=640', project)
        self.assertIn('window/size/viewport_height=360', project)

    def test_existing_project_guard_tracks_new_default_without_loosening(self):
        command = [sys.executable, str(ROOT / "tools/check_project.py")]
        child_env = {**os.environ, "PYTHONIOENCODING": "utf-8"}
        result = subprocess.run(command, text=True, encoding="utf-8", capture_output=True, env=child_env)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        project = read("godot/project.godot")
        for old, new in ((WORLD_MAIN, BRIDGE),
                         ('renderer/rendering_method="gl_compatibility"',
                          'renderer/rendering_method="forward_plus"')):
            with tempfile.TemporaryDirectory() as directory:
                mutated = Path(directory) / "project.godot"
                mutated.write_text(project.replace(old, new), encoding="utf-8")
                result = subprocess.run(command + [str(mutated)], text=True, encoding="utf-8",
                                        capture_output=True, env=child_env)
                self.assertEqual(result.returncode, 1, result.stdout + result.stderr)

    def test_battle_wrapper_reuses_existing_scene_and_compatibility_return(self):
        scene = read("godot/game/battle/causeway_default.tscn")
        self.assertIn('demo/rt18_causeway_demo_v2_front_door_playable.tscn', scene)
        self.assertIn(f'standalone_exit_scene_path = "{BRIDGE}"', scene)
        self.assertNotIn('script =', scene)

    def test_group_wrapper_preserves_detached_scope(self):
        wrapper = read("godot/game/battle/group_trial_c02.tscn")
        self.assertIn('demo/rt_c02_initial_auto.tscn', wrapper)
        self.assertIn(f'standalone_exit_scene_path = "{BRIDGE}"', wrapper)
        self.assertIn('qinghe_c01_environment_art = true', wrapper)
        self.assertNotIn('script =', wrapper)
        for forbidden in ("SaveManager", "WorldSparring", "checkpoint_sink", "reward"):
            self.assertNotIn(forbidden, wrapper)
        source = read("godot/labs/combat_rt_lab/demo/rt_c02_initial_auto.tscn")
        self.assertIn('scenario_id = "rt.scenario.c02_initial_auto"', source)
        self.assertIn('player_actor_id = "hero"', source)

    def test_indoor_wrapper_preserves_detached_source_and_return(self):
        wrapper = read("godot/game/battle/indoor_accounts_trial.tscn")
        self.assertIn('demo/rt_escort_depth_detached.tscn', wrapper)
        self.assertIn(f'standalone_exit_scene_path = "{BRIDGE}"', wrapper)
        self.assertIn('standalone_exit_button_text = "返回菜单"', wrapper)
        self.assertNotIn('script =', wrapper)
        for forbidden in ("SaveManager", "WorldSparring", "checkpoint_sink", "reward",
                          "content_directory", "scenario_id", "preview_seed"):
            self.assertNotIn(forbidden, wrapper)
        source = read("godot/labs/combat_rt_lab/demo/rt_escort_depth_detached.tscn")
        self.assertIn('scenario_id = "rt.scenario.escort_midpoint_trial_v1"', source)
        self.assertIn('player_actor_id = "player"', source)
        self.assertIn('gamepad_input_enabled = true', source)

    def test_exact_named_nodes_exist_for_both_view_scripts(self):
        for stem in ("godot/game/launch/jianghu_start",
                     "godot/labs/skeleton_lab/screens/menu_screen"):
            scene, script = read(stem + ".tscn"), read(stem + ".gd")
            for name in set(re.findall(r'%([A-Z][A-Za-z]+)', script)):
                self.assertEqual(scene.count(f'[node name="{name}"'), 1, (stem, name))
                block = scene.split(f'[node name="{name}"', 1)[1].split('[node', 1)[0]
                self.assertIn('unique_name_in_owner = true', block, (stem, name))

    def test_title_and_bridge_have_no_world_or_disk_authority(self):
        for path in ("godot/game/launch/jianghu_start.gd",
                     "godot/labs/skeleton_lab/screens/menu_screen.gd"):
            script = read(path)
            for forbidden in ("SaveManager", "SkeletonGameState", "FileAccess", "DirAccess",
                              "RngService", "Reducer.", "BattleSim.resolve"):
                self.assertNotIn(forbidden, script, path)
        menu = read("godot/labs/skeleton_lab/screens/menu_screen.gd")
        self.assertIn('signal training_requested(training_id: String)', menu)
        self.assertIn('const TRAINING_IDS := ["causeway", "group", "indoor"]', menu)
        self.assertNotIn('change_scene_to_file', menu)
        self.assertIn('InputMap.action_erase_event(action_name, added["event"])', menu)

    def test_compatibility_bridge_has_one_declared_destination_and_stale_guard(self):
        script = read("godot/game/launch/jianghu_start.gd")
        self.assertIn(f'world_scene_path := "{WORLD_MAIN}"', script)
        self.assertIn('if _transition_pending or destination != world_scene_path:', script)
        self.assertIn('if not is_inside_tree() or not _transition_pending:', script)
        self.assertIn('_commit_destination.call_deferred(destination)', script)
        self.assertIn('_transition_pending = false', script)
        for retired in ("realtime_scene_path", "group_scene_path", "indoor_scene_path", "legacy_scene_path"):
            self.assertNotIn(retired, script)

    def test_title_uses_admitted_art_and_concise_player_actions(self):
        menu = read("godot/labs/skeleton_lab/screens/menu_screen.tscn")
        shell = read("godot/labs/skeleton_lab/screens/common/entry_shell.tscn")
        self.assertIn('assets/backdrops/qinghe_town.png', shell)
        self.assertIn('sub_resource type="StyleBoxFlat"', menu)
        self.assertIn('bg_color = Color(', menu)
        self.assertIn('border_color = Color(', menu)
        self.assertIn('text = "行者江湖"', shell)
        for label in ("继续旅程", "初入江湖", "武学演练", "操作说明", "退出游戏"):
            self.assertIn(f'text = "{label}"', menu)
        for retired in ('name="Goal"', 'name="Completion"', 'DEFAULT', '进入旧世界', 'text = "设置"'):
            self.assertNotIn(retired, menu)
        self.assertIn('旧存档与部分遭遇仍使用兼容战报。', menu)

    def test_training_is_grouped_in_a_secondary_modal(self):
        scene = read("godot/labs/skeleton_lab/screens/menu_screen.tscn")
        parent = 'parent="ModalOverlay/Center/ModalFrame/TrainingPanel"'
        for name in ("RealtimeButton", "GroupTrialButton", "IndoorTrialButton"):
            block = scene.split(f'[node name="{name}"', 1)[1].split('[node', 1)[0]
            self.assertIn(parent, block)
        self.assertIn('独立演练，不改写旅程', scene)
        self.assertIn('不获得世界奖励', scene)

    def test_smoke_visits_actual_owner_and_all_three_trials_without_world_allocation(self):
        source = read("godot/game/launch/tests/smoke_launch.gd")
        self.assertIn('node_added.connect(_prepare_test_main)', source)
        self.assertIn('set_save_dir(TEST_SAVE_DIR)', source)
        self.assertIn('SaveManager.save_exists(TEST_SAVE_DIR)', source)
        for route in ('%RealtimeButton', '%GroupTrialButton', '%IndoorTrialButton'):
            self.assertIn(f'await _open_training("{route}")', source)
        self.assertIn('current_scene == sentinel', source)
        self.assertIn('_input_map_snapshot() == input_map_before', source)

    def test_scripts_have_no_mixed_indent_or_conflicts(self):
        paths = list((ROOT / 'godot/game/launch').rglob('*'))
        paths += [ROOT / 'godot/labs/skeleton_lab/screens/menu_screen.gd',
                  ROOT / 'godot/labs/skeleton_lab/screens/menu_screen.tscn']
        for path in paths:
            if path.suffix not in ('.gd', '.tscn'):
                continue
            source = path.read_text(encoding='utf-8')
            self.assertNotIn('<<<<<<<', source)
            for line in source.splitlines():
                self.assertFalse(line.startswith(' \t') or line.startswith('\t '), str(path))


if __name__ == '__main__':
    unittest.main()
