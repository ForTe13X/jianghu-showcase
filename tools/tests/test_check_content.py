#!/usr/bin/env python3
"""check_content.py（C1 内容 linter）单测。stdlib unittest，零依赖。
用法：python -m unittest tools/tests/test_check_content.py   （或直接 python tools/tests/test_check_content.py）

覆盖：9 条规则各正负例 + 路径解析 + 权重判定 + registry 加载 + tempdir 集成。R4（权重>0）用合成内容集
覆盖（combat 内容暂无 weight 字段）；R5（词库成员，C3）覆盖 target_rule registry 的成员/悬空/空跳过/未加载；
R8（反向覆盖，G6）覆盖孤儿/被引用/未声明类别不检查/引用方类别无内容 SKIP/any-of 多通道/配置自检 +
SKIP 面明细（SkipTally）+ 真实 schema 的 coverage 声明 drift 钉；R9（禁止引用方，D-4a）覆盖恢复品进
保底/只进掷骰池/无该字段/未声明集/引用方类别缺席 SKIP/声明不完整/多处全报 + **真实内容**回归钉。"""

import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import check_content as cc  # noqa: E402

SKILL_LINT = {
    "id_field": "id",
    "ref_fields": [{"path": "variant_of", "category": "skill"}],
    "tag_fields": [{"path": "tags", "domain": "combat"}],
    "weight_fields": [],
}
# ST4b: skill 的 effects[].status → status 引用（status 内容成型后可解析）。
SKILL_STATUS_LINT = {
    "id_field": "id",
    "ref_fields": [
        {"path": "variant_of", "category": "skill"},
        {"path": "effects[].status", "category": "status"},
    ],
    "tag_fields": [{"path": "tags", "domain": "combat"}],
    "weight_fields": [],
}
STATUS_LINT = {
    "id_field": "id", "ref_fields": [],
    "tag_fields": [{"path": "tags", "domain": "combat"}], "weight_fields": [],
}
LOADOUT_LINT = {
    "id_field": "character_id",
    "ref_fields": [{"path": "slots[].skill_id", "category": "skill"}],
    "tag_fields": [],
    "weight_fields": [],
}
# C4: loadout.passive_id → mindlaw 引用（mindlaw 内容成型后可解析）。
LOADOUT_PASSIVE_LINT = {
    "id_field": "character_id",
    "ref_fields": [
        {"path": "slots[].skill_id", "category": "skill"},
        {"path": "passive_id", "category": "mindlaw"},
    ],
    "tag_fields": [], "weight_fields": [],
}
MINDLAW_LINT = {
    "id_field": "id",
    "ref_fields": [],
    "tag_fields": [{"path": "tags", "domain": "combat"}],
    "weight_fields": [],
}
# R5 词库成员 fixture（C3）：skill 的 allowed/default + loadout 的 slots[].target_rule → target_rule registry。
SKILL_REG_LINT = {
    "id_field": "id", "ref_fields": [], "tag_fields": [], "weight_fields": [],
    "registry_fields": [
        {"path": "target_rules_allowed", "registry": "target_rule"},
        {"path": "target_rule_default", "registry": "target_rule"},
    ],
}
LOADOUT_REG_LINT = {
    "id_field": "character_id", "ref_fields": [], "tag_fields": [], "weight_fields": [],
    "registry_fields": [{"path": "slots[].target_rule", "registry": "target_rule"}],
}
# R5 词库成员 fixture（S2）：skill 的 element → element registry。
SKILL_ELEMENT_LINT = {
    "id_field": "id", "ref_fields": [], "tag_fields": [], "weight_fields": [],
    "registry_fields": [{"path": "element", "registry": "element"}],
}
# WT1 fixture：world tile 的 terrain → terrain registry（R5）+ tags → world 域（R3）。
TILE_LINT = {
    "id_field": "id", "ref_fields": [],
    "tag_fields": [{"path": "tags", "domain": "world"}],
    "weight_fields": [],
    "registry_fields": [{"path": "terrain", "registry": "terrain"}],
}
TILE_TAG_DOMAINS = {"world": {"ambush_prone", "night_danger", "town", "road"}}
TILE_REGISTRIES = {"terrain": {"plain", "bamboo_forest", "town", "ruin", "camp", "mountain"}}


def tile(tid, terrain, tags=None):
    return {"file": tid + ".json", "obj": {"id": tid, "terrain": terrain, "tags": tags or []}}
# R6 概率端点 fixture（S0）：skill/mindlaw 的 effects[].chance → 万分比端点门。
SKILL_BP_LINT = {
    "id_field": "id", "ref_fields": [], "tag_fields": [], "weight_fields": [],
    "bp_endpoint_fields": [{"path": "effects[].chance"}],
}
# R7 配对同构 fixture（manifest v0，DP2 §15.3）：case 的 pair_id/base_scenario → 引用的 encounter 同构校验。
ENCOUNTER_LINT = {"id_field": "id", "ref_fields": [], "tag_fields": [], "weight_fields": []}
CASE_PAIRING_LINT = {
    "id_field": "id",
    "ref_fields": [{"path": "base_scenario", "category": "encounter"}],
    "tag_fields": [], "weight_fields": [],
    "pairing": {
        "group_by": "pair_id",
        "ref_path": "base_scenario",
        "ref_category": "encounter",
        "ignore_fields": ["id", "display_name", "units[].loadout_id"],
        "same_fields": ["seed_start", "runs"],
    },
}
TAG_DOMAINS = {"combat": {"palm", "cold", "control", "blade", "shield"}, "economy": {"food", "herb"}}
REGISTRIES = {
    "target_rule": {"nearest_enemy", "lowest_hp_enemy", "self", "all_adjacent_enemies"},
    "element": {"neutral", "cold", "yang", "poison", "blood", "thunder"},
}


def skill(sid, tags=None, variant_of=None):
    obj = {"id": sid, "tags": tags or []}
    if variant_of is not None:
        obj["variant_of"] = variant_of
    return {"file": sid + ".json", "obj": obj}


def loadout(cid, skill_ids, passive_id=None):
    obj = {"character_id": cid, "slots": [{"skill_id": s} for s in skill_ids]}
    if passive_id is not None:
        obj["passive_id"] = passive_id
    return {"file": cid + ".json", "obj": obj}


def mindlaw(mid, tags=None):
    return {"file": mid + ".json", "obj": {"id": mid, "tags": tags or []}}


def rules(*sets):
    return cc.run_rules(list(sets), TAG_DOMAINS)


def codes(findings):
    return sorted(f.rule for f in findings)


class TestResolvePath(unittest.TestCase):
    def test_simple_field(self):
        self.assertEqual(cc.resolve_path({"a": 1}, "a"), [(1, "a")])

    def test_absent_field(self):
        self.assertEqual(cc.resolve_path({}, "a"), [])

    def test_array_then_field(self):
        obj = {"slots": [{"skill_id": "x"}, {"skill_id": "y"}]}
        got = cc.resolve_path(obj, "slots[].skill_id")
        self.assertEqual(got, [("x", "slots[0].skill_id"), ("y", "slots[1].skill_id")])

    def test_array_element_missing_subfield(self):
        obj = {"slots": [{"skill_id": "x"}, {}]}  # 第二个 slot 缺 skill_id → 该分支丢弃
        self.assertEqual(cc.resolve_path(obj, "slots[].skill_id"), [("x", "slots[0].skill_id")])

    def test_array_field_returns_list_itself(self):
        self.assertEqual(cc.resolve_path({"tags": ["a", "b"]}, "tags"), [(["a", "b"], "tags")])


class TestPositiveInt(unittest.TestCase):
    def test_accepts(self):
        self.assertTrue(cc._is_positive_int(1))
        self.assertTrue(cc._is_positive_int(9999))
        self.assertTrue(cc._is_positive_int(3.0))  # 整数值 float（JSON）

    def test_rejects(self):
        for bad in (0, -1, 1.5, True, False, "3", None):
            self.assertFalse(cc._is_positive_int(bad), f"{bad!r} 不应判为正整数")


class TestCleanContent(unittest.TestCase):
    def test_no_findings(self):
        s = {"lint": SKILL_LINT, "defs": [skill("skill.palm.a", ["palm", "cold"]), skill("skill.blade.b", ["blade"])]}
        l = {"lint": LOADOUT_LINT, "defs": [loadout("npc.town.hero", ["skill.palm.a", "skill.blade.b"])]}
        findings, skips = rules(s, l)
        self.assertEqual(findings, [])
        self.assertEqual(skips, 0)


class TestR1DuplicateId(unittest.TestCase):
    def test_duplicate_flagged(self):
        s = {"lint": SKILL_LINT, "defs": [skill("skill.palm.a", ["palm"]), skill("skill.palm.a", ["cold"])]}
        findings, _ = rules(s)
        self.assertEqual(codes(findings), ["R1"])
        self.assertIn("skill.palm.a", findings[0].message)

    def test_missing_id_flagged(self):
        s = {"lint": SKILL_LINT, "defs": [{"file": "bad.json", "obj": {"tags": []}}]}
        findings, _ = rules(s)
        self.assertEqual(codes(findings), ["R1"])

    def test_cross_set_uniqueness(self):
        # 不同类别 ID 空间不冲突（skill.* vs npc.*）。
        s = {"lint": SKILL_LINT, "defs": [skill("skill.palm.a", ["palm"])]}
        l = {"lint": LOADOUT_LINT, "defs": [loadout("npc.town.a", ["skill.palm.a"])]}
        findings, _ = rules(s, l)
        self.assertEqual(findings, [])


class TestR2ReferenceExists(unittest.TestCase):
    def test_dangling_skill_ref(self):
        s = {"lint": SKILL_LINT, "defs": [skill("skill.palm.a", ["palm"])]}
        l = {"lint": LOADOUT_LINT, "defs": [loadout("npc.town.hero", ["skill.palm.a", "skill.ghost.none"])]}
        findings, _ = rules(s, l)
        self.assertEqual(codes(findings), ["R2"])
        self.assertIn("skill.ghost.none", findings[0].message)

    def test_variant_of_resolves(self):
        defs = [skill("skill.palm.base", ["palm"]), skill("skill.palm.var", ["palm"], variant_of="skill.palm.base")]
        findings, _ = rules({"lint": SKILL_LINT, "defs": defs})
        self.assertEqual(findings, [])

    def test_variant_of_dangling(self):
        defs = [skill("skill.palm.var", ["palm"], variant_of="skill.palm.missing")]
        findings, _ = rules({"lint": SKILL_LINT, "defs": defs})
        self.assertEqual(codes(findings), ["R2"])

    def test_empty_ref_ignored(self):
        # 未装配（空串/缺失）不算悬空引用。
        defs = [skill("skill.palm.a", ["palm"], variant_of="")]
        findings, _ = rules({"lint": SKILL_LINT, "defs": defs})
        self.assertEqual(findings, [])

    def test_unresolvable_category_skipped(self):
        # 引用类别在扫描集里无任何内容（mindlaw 尚未成型）→ SKIP，不误报。
        lint = {"id_field": "character_id",
                "ref_fields": [{"path": "passive_id", "category": "mindlaw"}],
                "tag_fields": [], "weight_fields": []}
        defs = [{"file": "l.json", "obj": {"character_id": "npc.town.hero", "passive_id": "mindlaw.tiebushan"}}]
        findings, skips = rules({"lint": lint, "defs": defs})
        self.assertEqual(findings, [])
        self.assertEqual(skips, 1)

    def test_wrong_category_ref_flagged(self):
        # skill_id 指向 npc.* —— skill 类别有内容，但该 ID 不在 skill 集 → R2。
        s = {"lint": SKILL_LINT, "defs": [skill("skill.palm.a", ["palm"])]}
        l = {"lint": LOADOUT_LINT, "defs": [loadout("npc.town.hero", ["npc.town.other"])]}
        findings, _ = rules(s, l)
        self.assertEqual(codes(findings), ["R2"])


class TestEffectStatusRef(unittest.TestCase):
    """ST4b: skill 的 effects[].status → status 引用（R2）。status 内容成型 → 可解析（不再 SKIP）。
    apply/remove_status 效果的 status 字段必须解析到已存在的 status.* ID。"""

    @staticmethod
    def _skill_apply(sid, status_id):
        obj = {"id": sid, "tags": ["control"],
               "effects": [{"type": "damage"}, {"type": "apply_status", "status": status_id}]}
        return {"file": sid + ".json", "obj": obj}

    def _status(self, status_id):
        return {"lint": STATUS_LINT, "defs": [{"file": status_id + ".json", "obj": {"id": status_id, "tags": ["control"]}}]}

    def test_effect_status_resolves(self):
        s = {"lint": SKILL_STATUS_LINT, "defs": [self._skill_apply("skill.fist.leiyin", "status.stun")]}
        findings, skips = rules(s, self._status("status.stun"))
        self.assertEqual(findings, [])
        self.assertEqual(skips, 0, "status 有内容 → effect.status 不再 SKIP")

    def test_effect_status_dangling(self):
        s = {"lint": SKILL_STATUS_LINT, "defs": [self._skill_apply("skill.fist.leiyin", "status.ghost")]}
        findings, _ = rules(s, self._status("status.stun"))
        self.assertEqual(codes(findings), ["R2"])
        self.assertIn("status.ghost", findings[0].message)

    def test_effect_without_status_ignored(self):
        # 纯 damage 效果无 status 键 → 该分支静默丢弃，不误报。
        s = {"lint": SKILL_STATUS_LINT,
             "defs": [{"file": "s.json", "obj": {"id": "skill.blade.a", "tags": ["blade"],
                                                 "effects": [{"type": "damage"}]}}]}
        findings, _ = rules(s, self._status("status.stun"))
        self.assertEqual(findings, [])

    def test_effect_status_category_skipped_when_no_status_content(self):
        # status 类别在扫描集里无内容 → SKIP，不误报（向后兼容 status 内容成型前）。
        s = {"lint": SKILL_STATUS_LINT, "defs": [self._skill_apply("skill.fist.leiyin", "status.stun")]}
        findings, skips = rules(s)
        self.assertEqual(findings, [])
        self.assertEqual(skips, 1)


class TestPassiveRef(unittest.TestCase):
    """C4: loadout.passive_id → mindlaw 引用（R2）。mindlaw 内容成型 → 可解析（不再 SKIP）。"""

    def test_passive_resolves(self):
        m = {"lint": MINDLAW_LINT, "defs": [mindlaw("mindlaw.tiebushan", ["shield"])]}
        l = {"lint": LOADOUT_PASSIVE_LINT, "defs": [loadout("npc.town.hero", ["skill.palm.a"], "mindlaw.tiebushan")]}
        s = {"lint": SKILL_LINT, "defs": [skill("skill.palm.a", ["palm"])]}
        findings, skips = rules(s, l, m)
        self.assertEqual(findings, [])
        self.assertEqual(skips, 0, "mindlaw 有内容 → passive_id 不再 SKIP")

    def test_passive_dangling_flagged(self):
        m = {"lint": MINDLAW_LINT, "defs": [mindlaw("mindlaw.tiebushan", ["shield"])]}
        l = {"lint": LOADOUT_PASSIVE_LINT, "defs": [loadout("npc.town.hero", ["skill.palm.a"], "mindlaw.ghost")]}
        s = {"lint": SKILL_LINT, "defs": [skill("skill.palm.a", ["palm"])]}
        findings, _ = rules(s, l, m)
        self.assertEqual(codes(findings), ["R2"])
        self.assertIn("mindlaw.ghost", findings[0].message)

    def test_empty_passive_skipped(self):
        # 未装被动（空串）不算悬空引用。
        l = {"lint": LOADOUT_PASSIVE_LINT, "defs": [loadout("npc.town.hero", ["skill.palm.a"], "")]}
        s = {"lint": SKILL_LINT, "defs": [skill("skill.palm.a", ["palm"])]}
        findings, _ = rules(s, l)
        self.assertEqual(findings, [])

    def test_mindlaw_tag_registered(self):
        m = {"lint": MINDLAW_LINT, "defs": [mindlaw("mindlaw.x", ["shield"]), mindlaw("mindlaw.y", ["banana"])]}
        findings, _ = rules(m)
        self.assertEqual(codes(findings), ["R3"])
        self.assertIn("banana", findings[0].message)


class TestR3TagRegistered(unittest.TestCase):
    def test_unregistered_tag(self):
        s = {"lint": SKILL_LINT, "defs": [skill("skill.palm.a", ["palm", "banana"])]}
        findings, _ = rules(s)
        self.assertEqual(codes(findings), ["R3"])
        self.assertIn("banana", findings[0].message)

    def test_wrong_domain_tag(self):
        # food 登记于 economy，但 skill.tags 要求 combat 域 → 未登记于 combat → R3。
        s = {"lint": SKILL_LINT, "defs": [skill("skill.palm.a", ["food"])]}
        findings, _ = rules(s)
        self.assertEqual(codes(findings), ["R3"])

    def test_nonstring_tag(self):
        s = {"lint": SKILL_LINT, "defs": [{"file": "x.json", "obj": {"id": "skill.palm.a", "tags": ["palm", 7]}}]}
        findings, _ = rules(s)
        self.assertEqual(codes(findings), ["R3"])


class TestR4WeightPositive(unittest.TestCase):
    WLINT = {"id_field": "id", "ref_fields": [], "tag_fields": [],
             "weight_fields": [{"path": "drops[].weight"}]}

    def _set(self, drops):
        return {"lint": self.WLINT, "defs": [{"file": "loot.json", "obj": {"id": "loot.table.a", "drops": drops}}]}

    def test_positive_ok(self):
        findings, _ = rules(self._set([{"weight": 1}, {"weight": 50}]))
        self.assertEqual(findings, [])

    def test_zero_flagged(self):
        findings, _ = rules(self._set([{"weight": 0}]))
        self.assertEqual(codes(findings), ["R4"])

    def test_negative_flagged(self):
        findings, _ = rules(self._set([{"weight": -3}]))
        self.assertEqual(codes(findings), ["R4"])

    def test_fractional_flagged(self):
        findings, _ = rules(self._set([{"weight": 1.5}]))
        self.assertEqual(codes(findings), ["R4"])


class TestR5RegistryMembership(unittest.TestCase):
    """R5 固定词库成员校验（target_rule 12 规则库）。与 R2 不同：registry 恒存在，不 SKIP。"""

    def _skill(self, sid, allowed, default):
        return {"file": sid + ".json", "obj": {"id": sid, "target_rules_allowed": allowed, "target_rule_default": default}}

    def test_valid_members_ok(self):
        s = {"lint": SKILL_REG_LINT, "defs": [self._skill("skill.a", ["nearest_enemy", "self"], "nearest_enemy")]}
        findings, _ = cc.run_rules([s], TAG_DOMAINS, REGISTRIES)
        self.assertEqual(findings, [])

    def test_dangling_in_allowed_array(self):
        s = {"lint": SKILL_REG_LINT, "defs": [self._skill("skill.a", ["nearest_enemy", "omni_target"], "nearest_enemy")]}
        findings, _ = cc.run_rules([s], TAG_DOMAINS, REGISTRIES)
        self.assertEqual(codes(findings), ["R5"])
        self.assertIn("omni_target", findings[0].message)

    def test_dangling_default(self):
        s = {"lint": SKILL_REG_LINT, "defs": [self._skill("skill.a", ["nearest_enemy"], "smartest_pick")]}
        findings, _ = cc.run_rules([s], TAG_DOMAINS, REGISTRIES)
        self.assertEqual(codes(findings), ["R5"])
        self.assertIn("smartest_pick", findings[0].message)

    def test_empty_default_skipped(self):
        # 空 default = 用招内规则/无，非违规。
        s = {"lint": SKILL_REG_LINT, "defs": [self._skill("skill.a", ["nearest_enemy"], "")]}
        findings, _ = cc.run_rules([s], TAG_DOMAINS, REGISTRIES)
        self.assertEqual(findings, [])

    def test_slot_target_rule_membership(self):
        lo = {"lint": LOADOUT_REG_LINT, "defs": [{"file": "l.json", "obj": {
            "character_id": "npc.town.a",
            "slots": [{"target_rule": "nearest_enemy"}, {"target_rule": "bogus_rule"}],
        }}]}
        findings, _ = cc.run_rules([lo], TAG_DOMAINS, REGISTRIES)
        self.assertEqual(codes(findings), ["R5"])
        self.assertIn("bogus_rule", findings[0].message)

    def test_slot_empty_target_rule_skipped(self):
        lo = {"lint": LOADOUT_REG_LINT, "defs": [{"file": "l.json", "obj": {
            "character_id": "npc.town.a",
            "slots": [{"target_rule": ""}, {"skill_id": "x"}],
        }}]}
        findings, _ = cc.run_rules([lo], TAG_DOMAINS, REGISTRIES)
        self.assertEqual(findings, [])

    def test_unloaded_registry_is_hard_error(self):
        # registry 未加载（config 缺失）→ 每个非空词库项都报（allowed 1 + default 1）。
        s = {"lint": SKILL_REG_LINT, "defs": [self._skill("skill.a", ["nearest_enemy"], "nearest_enemy")]}
        findings, _ = cc.run_rules([s], TAG_DOMAINS, {})
        self.assertEqual(codes(findings), ["R5", "R5"])

    def test_no_registry_fields_no_r5(self):
        # 无 registry_fields 的 lint（如 arena）不触发 R5，即使传了 registries。
        s = {"lint": SKILL_LINT, "defs": [skill("skill.palm.a", ["palm"])]}
        findings, _ = cc.run_rules([s], TAG_DOMAINS, REGISTRIES)
        self.assertEqual(findings, [])

    def test_element_member_ok(self):
        # S2：skill.element ∈ element registry。
        s = {"lint": SKILL_ELEMENT_LINT, "defs": [{"file": "s.json", "obj": {"id": "skill.a", "element": "thunder"}}]}
        findings, _ = cc.run_rules([s], TAG_DOMAINS, REGISTRIES)
        self.assertEqual(findings, [])

    def test_element_dangling_rejected(self):
        s = {"lint": SKILL_ELEMENT_LINT, "defs": [{"file": "s.json", "obj": {"id": "skill.a", "element": "fire"}}]}
        findings, _ = cc.run_rules([s], TAG_DOMAINS, REGISTRIES)
        self.assertEqual(codes(findings), ["R5"])
        self.assertIn("fire", findings[0].message)


class TestWorldTileTerrainAndTags(unittest.TestCase):
    """WT1：world tile 的 terrain → terrain registry（R5）+ tile.tags → world 域（R3）linter 接线。"""

    def _run(self, *defs):
        return cc.run_rules([{"lint": TILE_LINT, "defs": list(defs)}], TILE_TAG_DOMAINS, TILE_REGISTRIES)

    def test_valid_terrain_and_tags_ok(self):
        findings, _ = self._run(tile("tile.qinghe.bamboo_road", "bamboo_forest", ["ambush_prone", "night_danger"]))
        self.assertEqual(findings, [])

    def test_terrain_not_in_registry_flagged(self):
        # 闭集词库不因内容缺失 SKIP——非法地貌恒报 R5。
        findings, _ = self._run(tile("tile.qinghe.x", "swamp"))
        self.assertEqual(codes(findings), ["R5"])
        self.assertIn("swamp", findings[0].message)

    def test_unregistered_world_tag_flagged(self):
        findings, _ = self._run(tile("tile.qinghe.x", "plain", ["roadside"]))
        self.assertEqual(codes(findings), ["R3"])

    def test_terrain_missing_registry_flagged(self):
        # registry 未加载（如漏配 REGISTRIES）→ R5 报『未加载的 registry』而非静默放行。
        findings, _ = cc.run_rules([{"lint": TILE_LINT, "defs": [tile("tile.x.y", "plain")]}], TILE_TAG_DOMAINS, {})
        self.assertEqual(codes(findings), ["R5"])


class TestR6BpEndpoint(unittest.TestCase):
    """R6 概率端点（DP2 §10.3，S0 加）：effect.chance 若显式给出必须 ∈ [1, 10000]。
    禁 0 的理由不是「0 没意义」，而是 **0 会掷一次且必失败 = 白耗一格 battle 流** → 之后所有掷骰全体偏移
    （RNG 流扰动，铁则 2 的断言杀手）。补法是加 linter 规则而非改代码特判——现内容无一处为 0 → 加规则 =
    行为零变。"""

    def _skill(self, sid, chances):
        effs = []
        for c in chances:
            e = {"type": "apply_status", "status": "status.x"}
            if c is not None:
                e["chance"] = c
            effs.append(e)
        return {"file": sid + ".json", "obj": {"id": sid, "effects": effs}}

    def _set(self, *defs):
        return {"lint": SKILL_BP_LINT, "defs": list(defs)}

    def test_zero_chance_rejected(self):
        findings, _ = cc.run_rules([self._set(self._skill("skill.a", [0]))], TAG_DOMAINS)
        self.assertEqual(codes(findings), ["R6"])
        self.assertIn("不得为 0", findings[0].message)

    def test_zero_as_float_rejected(self):
        # JSON 把整数解析为 float（gotcha）→ 0.0 同样是 0，不能漏网。
        findings, _ = cc.run_rules([self._set(self._skill("skill.a", [0.0]))], TAG_DOMAINS)
        self.assertEqual(codes(findings), ["R6"])

    def test_endpoints_and_midrange_accepted(self):
        # 1（下端点）/ 5000（掷一次）/ 10000（上端点：不掷骰、必中——既成事实）全合法。
        findings, _ = cc.run_rules([self._set(self._skill("skill.a", [1, 5000, 10000]))], TAG_DOMAINS)
        self.assertEqual(findings, [])

    def test_absent_chance_is_not_zero(self):
        # 缺省 = 必定触发（loader 默认 BP_MAX），不是 0 → 不报。
        findings, _ = cc.run_rules([self._set(self._skill("skill.a", [None]))], TAG_DOMAINS)
        self.assertEqual(findings, [])

    def test_out_of_range_rejected(self):
        findings, _ = cc.run_rules([self._set(self._skill("skill.a", [10001, -1]))], TAG_DOMAINS)
        self.assertEqual(codes(findings), ["R6", "R6"])

    def test_non_int_rejected(self):
        findings, _ = cc.run_rules([self._set(self._skill("skill.a", [0.5]))], TAG_DOMAINS)
        self.assertEqual(codes(findings), ["R6"])
        self.assertIn("整数万分比", findings[0].message)

    def test_no_bp_fields_no_r6(self):
        # 未声明 bp_endpoint_fields 的 lint（如 arena）不触发 R6。
        s = {"lint": SKILL_LINT, "defs": [{"file": "a.json", "obj": {"id": "skill.a", "tags": [], "effects": [{"chance": 0}]}}]}
        findings, _ = cc.run_rules([s], TAG_DOMAINS)
        self.assertEqual(findings, [])

    def test_locates_offending_effect_index(self):
        findings, _ = cc.run_rules([self._set(self._skill("skill.a", [10000, 0]))], TAG_DOMAINS)
        self.assertEqual(len(findings), 1)
        self.assertIn("effects[1].chance", findings[0].message)


class TestR7Pairing(unittest.TestCase):
    """R7 配对同构（manifest v0，DP2 §15.3）：同 pair_id 的 case 引用的 encounter，除 ignore_fields 外须
    逐字段相同；case 自身的 seed window（same_fields）也须逐 pair 一致。"""

    def _encounter(self, eid, units, topology="topology.arena.standoff"):
        return {"file": eid + ".json", "obj": {
            "id": eid, "display_name": "x", "topology_id": topology, "objective": "defeat",
            "units": units,
        }}

    def _case(self, cid, pair_id, base_scenario, seed_start=1, runs=300):
        return {"file": cid + ".json", "obj": {
            "id": cid, "base_scenario": base_scenario, "pair_id": pair_id,
            "seed_start": seed_start, "runs": runs,
        }}

    def _enc_set(self, *defs):
        return {"lint": ENCOUNTER_LINT, "defs": list(defs)}

    def _case_set(self, *defs):
        return {"lint": CASE_PAIRING_LINT, "defs": list(defs)}

    def test_isomorphic_pair_passes(self):
        u1 = [{"id": "p", "side": "player", "loadout_id": "npc.a.naive"}]
        u2 = [{"id": "p", "side": "player", "loadout_id": "npc.a.serious"}]
        findings, _ = cc.run_rules([
            self._enc_set(self._encounter("encounter.a.naive", u1), self._encounter("encounter.a.serious", u2)),
            self._case_set(
                self._case("case.a.naive", "pair.a.ab", "encounter.a.naive"),
                self._case("case.a.serious", "pair.a.ab", "encounter.a.serious"),
            ),
        ], TAG_DOMAINS)
        self.assertEqual(findings, [])

    def test_loadout_id_diff_is_allowed(self):
        # units[].loadout_id 在 ignore_fields 白名单内——单独差异不应触发（同上一测试其实已覆盖，
        # 这里显式断言『非该字段差异』时才报错，防止未来误删 ignore_fields 导致假红）。
        u1 = [{"id": "p", "side": "player", "loadout_id": "npc.a.naive"}]
        u2 = [{"id": "p", "side": "player", "loadout_id": "npc.a.serious"}]
        findings, _ = cc.run_rules([
            self._enc_set(self._encounter("encounter.a.naive", u1), self._encounter("encounter.a.serious", u2)),
            self._case_set(
                self._case("case.a.naive", "pair.a.ab", "encounter.a.naive"),
                self._case("case.a.serious", "pair.a.ab", "encounter.a.serious"),
            ),
        ], TAG_DOMAINS)
        self.assertEqual(findings, [])

    def test_topology_diff_rejected(self):
        u = [{"id": "p", "side": "player", "loadout_id": "npc.a.x"}]
        findings, _ = cc.run_rules([
            self._enc_set(
                self._encounter("encounter.a.naive", u, topology="topology.arena.standoff"),
                self._encounter("encounter.a.serious", u, topology="topology.arena.encircle"),
            ),
            self._case_set(
                self._case("case.a.naive", "pair.a.ab", "encounter.a.naive"),
                self._case("case.a.serious", "pair.a.ab", "encounter.a.serious"),
            ),
        ], TAG_DOMAINS)
        self.assertEqual(codes(findings), ["R7"])
        self.assertIn("不同构", findings[0].message)

    def test_enemy_roster_diff_rejected(self):
        u1 = [
            {"id": "p", "side": "player", "loadout_id": "npc.a.x"},
            {"id": "e1", "side": "enemy", "loadout_id": "npc.a.thug", "character": {"stats": {"hp": 80}}},
        ]
        u2 = [
            {"id": "p", "side": "player", "loadout_id": "npc.a.x"},
            {"id": "e1", "side": "enemy", "loadout_id": "npc.a.thug", "character": {"stats": {"hp": 999}}},
        ]
        findings, _ = cc.run_rules([
            self._enc_set(self._encounter("encounter.a.naive", u1), self._encounter("encounter.a.serious", u2)),
            self._case_set(
                self._case("case.a.naive", "pair.a.ab", "encounter.a.naive"),
                self._case("case.a.serious", "pair.a.ab", "encounter.a.serious"),
            ),
        ], TAG_DOMAINS)
        self.assertEqual(codes(findings), ["R7"])

    def test_seed_window_diff_rejected(self):
        u = [{"id": "p", "side": "player", "loadout_id": "npc.a.x"}]
        findings, _ = cc.run_rules([
            self._enc_set(self._encounter("encounter.a.naive", u), self._encounter("encounter.a.serious", u)),
            self._case_set(
                self._case("case.a.naive", "pair.a.ab", "encounter.a.naive", seed_start=1, runs=300),
                self._case("case.a.serious", "pair.a.ab", "encounter.a.serious", seed_start=5, runs=300),
            ),
        ], TAG_DOMAINS)
        self.assertEqual(codes(findings), ["R7"])
        self.assertIn("seed window", findings[0].message)

    def test_solo_pair_member_not_flagged(self):
        # pair 内只有一个 case（尚未补齐 A/B）→ 无从对比，不报（不是「假单身」误报源）。
        u = [{"id": "p", "side": "player", "loadout_id": "npc.a.x"}]
        findings, _ = cc.run_rules([
            self._enc_set(self._encounter("encounter.a.naive", u)),
            self._case_set(self._case("case.a.naive", "pair.a.ab", "encounter.a.naive")),
        ], TAG_DOMAINS)
        self.assertEqual(findings, [])

    def test_dangling_base_scenario_not_double_reported_by_r7(self):
        # base_scenario 指向不存在的 encounter（但 encounter 类别本身有内容，非 SKIP）→ R2 已报悬空引用；
        # R7 拿不到 ref_obj，不重复报。
        u = [{"id": "p", "side": "player", "loadout_id": "npc.a.x"}]
        findings, _ = cc.run_rules([
            self._enc_set(self._encounter("encounter.a.real", u)),
            self._case_set(
                self._case("case.a.naive", "pair.a.ab", "encounter.a.ghost"),
                self._case("case.a.serious", "pair.a.ab", "encounter.a.ghost"),
            ),
        ], TAG_DOMAINS)
        self.assertEqual(codes(findings), ["R2", "R2"])

    def test_no_pairing_spec_no_r7(self):
        # 未声明 lint.pairing 的内容集（如现有 skill/loadout）不触发 R7。
        findings, _ = cc.run_rules([self._enc_set(self._encounter("encounter.a.x", []))], TAG_DOMAINS)
        self.assertEqual(findings, [])


class TestAsInt(unittest.TestCase):
    def test_accepts(self):
        self.assertEqual(cc._as_int(0), 0)
        self.assertEqual(cc._as_int(10000), 10000)
        self.assertEqual(cc._as_int(3.0), 3)   # JSON 整数值 float
        self.assertEqual(cc._as_int(-2), -2)

    def test_rejects(self):
        for bad in (1.5, True, False, "3", None, []):
            self.assertIsNone(cc._as_int(bad), f"{bad!r} 不应回收为 int")


class TestLoadRegistries(unittest.TestCase):
    def test_loads_rule_ids(self):
        with tempfile.TemporaryDirectory() as td:
            p = Path(td) / "reg.json"
            p.write_text(json.dumps({"rules": [{"id": "nearest_enemy"}, {"id": "self"}]}), encoding="utf-8")
            self.assertEqual(cc.load_registries({"target_rule": p}), {"target_rule": {"nearest_enemy", "self"}})

    def test_loads_section_ids_from_multi_section_file(self):
        # L2：loot_registry 一个文件承载三 section 闭集；spec = (path, section) → 读 raw[section][].id。
        with tempfile.TemporaryDirectory() as td:
            p = Path(td) / "loot_registry.json"
            p.write_text(json.dumps({
                "item_type": [{"id": "weapon"}, {"id": "manual"}],
                "equip_slot": [{"id": "main_hand"}],
                "rarity": [{"id": "common"}, {"id": "epic"}],
            }), encoding="utf-8")
            got = cc.load_registries({
                "item_type": (p, "item_type"),
                "equip_slot": (p, "equip_slot"),
                "rarity": (p, "rarity"),
            })
            self.assertEqual(got, {
                "item_type": {"weapon", "manual"},
                "equip_slot": {"main_hand"},
                "rarity": {"common", "epic"},
            })

    def test_str_and_tuple_specs_coexist(self):
        # str（rules[].id）与 tuple（section[].id）两形可同批加载。
        with tempfile.TemporaryDirectory() as td:
            single = Path(td) / "single.json"
            single.write_text(json.dumps({"rules": [{"id": "plain"}]}), encoding="utf-8")
            multi = Path(td) / "multi.json"
            multi.write_text(json.dumps({"rarity": [{"id": "rare"}]}), encoding="utf-8")
            got = cc.load_registries({"terrain": single, "rarity": (multi, "rarity")})
            self.assertEqual(got, {"terrain": {"plain"}, "rarity": {"rare"}})


# L2：item 内容对 loot_registry 三闭集的 R5（item schema lint.registry_fields 翻开后的形状）。
ITEM_REG_LINT = {
    "id_field": "id", "ref_fields": [], "tag_fields": [], "weight_fields": [],
    "registry_fields": [
        {"path": "item_type", "registry": "item_type"},
        {"path": "equip_slot", "registry": "equip_slot"},
        {"path": "rarity", "registry": "rarity"},
    ],
}
LOOT_REGISTRIES = {
    "item_type": {"weapon", "armor", "accessory", "hidden_weapon", "curio", "consumable", "manual"},
    "equip_slot": {"main_hand", "off_hand", "armor", "accessory", "trinket"},
    "rarity": {"common", "uncommon", "rare", "epic"},
}


class TestLootRegistryItemR5(unittest.TestCase):
    """L2：item 的 item_type/equip_slot/rarity → loot_registry 三闭集（R5，多 registry 同内容集）。
    含可空 equip_slot（consumable/manual 缺省或 null）的空值跳过——与 R5 既有『空 = 未指定』语义一致。"""

    def _item(self, item_type, rarity, equip_slot="__omit__"):
        obj = {"id": "item.x.y", "item_type": item_type, "rarity": rarity}
        if equip_slot != "__omit__":
            obj["equip_slot"] = equip_slot
        return {"file": "item.json", "obj": obj}

    def test_valid_equippable_ok(self):
        s = {"lint": ITEM_REG_LINT, "defs": [self._item("weapon", "rare", "main_hand")]}
        findings, _ = cc.run_rules([s], TAG_DOMAINS, LOOT_REGISTRIES)
        self.assertEqual(findings, [])

    def test_consumable_without_equip_slot_key_ok(self):
        # consumable 缺 equip_slot 键 → resolve_path 无匹配 → 不触 R5。
        s = {"lint": ITEM_REG_LINT, "defs": [self._item("consumable", "common")]}
        findings, _ = cc.run_rules([s], TAG_DOMAINS, LOOT_REGISTRIES)
        self.assertEqual(findings, [])

    def test_null_equip_slot_skipped(self):
        # manual 显式 equip_slot=null → R5 空值跳过（None → continue）。
        s = {"lint": ITEM_REG_LINT, "defs": [self._item("manual", "rare", None)]}
        findings, _ = cc.run_rules([s], TAG_DOMAINS, LOOT_REGISTRIES)
        self.assertEqual(findings, [])

    def test_empty_equip_slot_skipped(self):
        # 空串 equip_slot 同样跳过（"" → continue）。
        s = {"lint": ITEM_REG_LINT, "defs": [self._item("manual", "rare", "")]}
        findings, _ = cc.run_rules([s], TAG_DOMAINS, LOOT_REGISTRIES)
        self.assertEqual(findings, [])

    def test_bad_item_type_flagged(self):
        s = {"lint": ITEM_REG_LINT, "defs": [self._item("gizmo", "common", "main_hand")]}
        findings, _ = cc.run_rules([s], TAG_DOMAINS, LOOT_REGISTRIES)
        self.assertEqual(codes(findings), ["R5"])
        self.assertIn("gizmo", findings[0].message)

    def test_bad_equip_slot_flagged(self):
        s = {"lint": ITEM_REG_LINT, "defs": [self._item("weapon", "common", "backpack")]}
        findings, _ = cc.run_rules([s], TAG_DOMAINS, LOOT_REGISTRIES)
        self.assertEqual(codes(findings), ["R5"])
        self.assertIn("backpack", findings[0].message)

    def test_bad_rarity_flagged(self):
        s = {"lint": ITEM_REG_LINT, "defs": [self._item("weapon", "legendary", "main_hand")]}
        findings, _ = cc.run_rules([s], TAG_DOMAINS, LOOT_REGISTRIES)
        self.assertEqual(codes(findings), ["R5"])
        self.assertIn("legendary", findings[0].message)


# ---------------------------------------------------------------------------
# R8 反向覆盖（孤儿内容，G6）fixture：item.* 必须被 loot.* 引用；loot.* 必须被 tile.* 引用。
# 这是**唯一一条反向规则**——R1–R7 都在问「引用指得到吗」，R8 问「存在的东西够得着吗」。
# ---------------------------------------------------------------------------
ITEM_COV_LINT = {
    "id_field": "id", "ref_fields": [], "tag_fields": [], "weight_fields": [],
    "coverage": {"required_referrers": [{"category": "loot"}],
                 "doc": "v1 唯一获取通道 = 掉表——市场/送礼递延，理由全文见 schema"},
}
ITEM_NO_COV_LINT = {  # 同样的 item 内容集，但**未声明** coverage → R8 完全不看（默认不检查）
    "id_field": "id", "ref_fields": [], "tag_fields": [], "weight_fields": [],
}
LOOT_REF_LINT = {
    "id_field": "id",
    "ref_fields": [{"path": "entries[].item_id", "category": "item"},
                   {"path": "guaranteed[]", "category": "item"}],
    "tag_fields": [], "weight_fields": [],
}
LOOT_REF_COV_LINT = dict(LOOT_REF_LINT, coverage={
    "required_referrers": [{"category": "tile"}],
    "doc": "v1 唯一挂载点 = 地块 loot_tables[]",
})
LOOT_NO_REF_LINT = {  # 掉表集存在、却没声明任何指向 item 的 ref_fields → 覆盖率无从校验（配置自检）
    "id_field": "id", "ref_fields": [], "tag_fields": [], "weight_fields": [],
}
SHOP_REF_LINT = {  # 第二条获取通道（any-of 用；v1 不存在，纯 fixture）
    "id_field": "id",
    "ref_fields": [{"path": "stock[]", "category": "item"}],
    "tag_fields": [], "weight_fields": [],
}
TILE_LOOT_LINT = {
    "id_field": "id",
    "ref_fields": [{"path": "loot_tables[]", "category": "loot"}],
    "tag_fields": [], "weight_fields": [],
}


def item(iid):
    return {"file": iid + ".json", "obj": {"id": iid}}


def loot_table(lid, entries=(), guaranteed=()):
    return {"file": lid + ".json", "obj": {
        "id": lid,
        "entries": [{"item_id": i, "weight": 1} for i in entries],
        "guaranteed": list(guaranteed),
    }}


def shop(sid, stock=()):
    return {"file": sid + ".json", "obj": {"id": sid, "stock": list(stock)}}


def loot_tile(tid, loot_tables=()):
    return {"file": tid + ".json", "obj": {"id": tid, "loot_tables": list(loot_tables)}}


class TestR8ReverseCoverage(unittest.TestCase):
    """R8 反向覆盖：声明了 `lint.coverage` 的内容集，每个 ID 须至少被声明的引用方之一引用。

    G6 实测缺陷形态：所有门全绿、内容全合法，只是那件装备**不在游戏里**——30 件 item 只有 28 件被
    掉表引用。R2 只保证「被引用的存在」，没有任何规则问反过来的「存在的被引用了吗」。"""

    def _items(self, *ids, lint=None):
        return {"lint": lint or ITEM_COV_LINT, "defs": [item(i) for i in ids]}

    def test_referenced_item_passes(self):
        findings, skips = cc.run_rules([
            self._items("item.weapon.a", "item.armor.b"),
            {"lint": LOOT_REF_LINT, "defs": [loot_table("loot.qinghe.t", entries=["item.weapon.a"],
                                                        guaranteed=["item.armor.b"])]},
        ], TAG_DOMAINS)
        self.assertEqual(findings, [])
        self.assertEqual(skips.by_coverage, {})

    def test_orphan_item_flagged_with_id_and_category(self):
        findings, _ = cc.run_rules([
            self._items("item.weapon.a", "item.accessory.orphan"),
            {"lint": LOOT_REF_LINT, "defs": [loot_table("loot.qinghe.t", entries=["item.weapon.a"])]},
        ], TAG_DOMAINS)
        self.assertEqual(codes(findings), ["R8"])
        self.assertIn("item.accessory.orphan", findings[0].message, "必须点名 ID")
        self.assertIn("item", findings[0].message, "必须点名类别")
        self.assertIn("loot", findings[0].message, "必须说清『该被谁引用』")

    def test_guaranteed_only_counts_as_coverage(self):
        # 保底掉落也是获取通道——只进 guaranteed[] 不进 entries[] 同样算覆盖。
        findings, _ = cc.run_rules([
            self._items("item.consumable.a"),
            {"lint": LOOT_REF_LINT, "defs": [loot_table("loot.q.t", guaranteed=["item.consumable.a"])]},
        ], TAG_DOMAINS)
        self.assertEqual(findings, [])

    def test_set_without_coverage_declaration_not_checked(self):
        # **不误报纪律**：未声明 coverage 的类别（skill/status/mindlaw/encounter…）孤儿也不报——
        # 「暂时没被用到的内容」在开发期是正常的，纳入 = 训练所有人忽略这道门。
        findings, _ = cc.run_rules([
            self._items("item.weapon.a", "item.accessory.orphan", lint=ITEM_NO_COV_LINT),
            {"lint": LOOT_REF_LINT, "defs": [loot_table("loot.q.t", entries=["item.weapon.a"])]},
        ], TAG_DOMAINS)
        self.assertEqual(findings, [])

    def test_skill_style_long_chain_not_flagged_by_default(self):
        # 具体化上一条：skill 被 loadout 引用的链路更长，且 SKILL_LINT 无 coverage → 未被引用的招不报。
        findings, _ = cc.run_rules([
            {"lint": SKILL_LINT, "defs": [skill("skill.palm.used", ["palm"]), skill("skill.palm.unused", ["palm"])]},
            {"lint": LOOT_REF_LINT, "defs": []},
        ], TAG_DOMAINS)
        self.assertEqual(findings, [])

    def test_referrer_category_without_content_skips(self):
        # 引用方类别整体尚未成型（掉表还没写）→ 整集 SKIP，不把全部 item 报成孤儿（同 R2 的 SKIP 纪律）。
        findings, skips = cc.run_rules([self._items("item.a.x", "item.a.y")], TAG_DOMAINS)
        self.assertEqual(findings, [])
        self.assertEqual(skips.by_coverage[("item", ("loot",))], 2)
        self.assertEqual(int(skips), 0, "R8 的 SKIP 不计入 R2 引用跳过总数")

    def test_empty_referrer_set_still_skips(self):
        # 掉表内容集存在但一个 def 都没有 → loot 类别无内容 → 同样 SKIP。
        findings, skips = cc.run_rules([
            self._items("item.a.x"),
            {"lint": LOOT_REF_LINT, "defs": []},
        ], TAG_DOMAINS)
        self.assertEqual(findings, [])
        self.assertEqual(sum(skips.by_coverage.values()), 1)

    def test_any_of_multiple_referrer_categories(self):
        # 多获取通道 = any-of：命中任一即算覆盖（新增通道靠 append required_referrers，不靠给内容开豁免）。
        lint = {"id_field": "id", "ref_fields": [], "tag_fields": [], "weight_fields": [],
                "coverage": {"required_referrers": [{"category": "loot"}, {"category": "shop"}]}}
        findings, _ = cc.run_rules([
            {"lint": lint, "defs": [item("item.a.by_loot"), item("item.a.by_shop"), item("item.a.by_none")]},
            {"lint": LOOT_REF_LINT, "defs": [loot_table("loot.q.t", entries=["item.a.by_loot"])]},
            {"lint": SHOP_REF_LINT, "defs": [shop("shop.q.s", stock=["item.a.by_shop"])]},
        ], TAG_DOMAINS)
        self.assertEqual(codes(findings), ["R8"])
        self.assertIn("item.a.by_none", findings[0].message)

    def test_misconfigured_coverage_reported_once_not_per_id(self):
        # 引用方类别**有内容**、却没有任何内容集声明指向本类别的 ref_fields → 覆盖率无从校验。
        # 静默放行 = 又一道恒绿的哑门（G6 病根），故报一条；且每类别只报一次，不逐 ID 刷屏。
        findings, _ = cc.run_rules([
            self._items("item.a.x", "item.a.y", "item.a.z"),
            {"lint": LOOT_NO_REF_LINT, "defs": [loot_table("loot.q.t")]},
        ], TAG_DOMAINS)
        self.assertEqual(codes(findings), ["R8"])
        self.assertIn("无从校验", findings[0].message)

    def test_dangling_reference_does_not_cover_a_real_orphan(self):
        # 掉表引了一个不存在的 item（R2 报悬空），真正的 item 仍是孤儿（R8 报）——两条互不掩盖。
        findings, _ = cc.run_rules([
            self._items("item.a.real"),
            {"lint": LOOT_REF_LINT, "defs": [loot_table("loot.q.t", entries=["item.a.ghost"])]},
        ], TAG_DOMAINS)
        self.assertEqual(codes(findings), ["R2", "R8"])

    def test_orphan_loot_table_flagged_so_item_coverage_cannot_be_faked(self):
        # 链条第二环：把孤儿装备塞进一张**没有任何 tile 挂载**的掉表 → item 侧数字变绿，玩家照样拿不到。
        # loot←tile 的 coverage 声明就是堵这个假性满足。
        findings, _ = cc.run_rules([
            self._items("item.a.x"),
            {"lint": LOOT_REF_COV_LINT, "defs": [loot_table("loot.q.hung", entries=["item.a.x"]),
                                                 loot_table("loot.q.floating", entries=["item.a.x"])]},
            {"lint": TILE_LOOT_LINT, "defs": [loot_tile("tile.q.town", ["loot.q.hung"])]},
        ], TAG_DOMAINS)
        self.assertEqual(codes(findings), ["R8"])
        self.assertIn("loot.q.floating", findings[0].message)

    def test_missing_id_not_double_reported(self):
        # 缺 ID 的内容 R1 已报，R8 不重复报（无 ID 无从谈覆盖）。
        findings, _ = cc.run_rules([
            {"lint": ITEM_COV_LINT, "defs": [{"file": "bad.json", "obj": {}}, item("item.a.x")]},
            {"lint": LOOT_REF_LINT, "defs": [loot_table("loot.q.t", entries=["item.a.x"])]},
        ], TAG_DOMAINS)
        self.assertEqual(codes(findings), ["R1"])

    def test_empty_required_referrers_is_noop(self):
        lint = {"id_field": "id", "ref_fields": [], "tag_fields": [], "weight_fields": [],
                "coverage": {"required_referrers": []}}
        findings, skips = cc.run_rules([{"lint": lint, "defs": [item("item.a.x")]}], TAG_DOMAINS)
        self.assertEqual(findings, [])
        self.assertEqual(skips.by_coverage, {})


# ---------------------------------------------------------------------------
# R9 禁止引用方（D-4a）fixture：带 `consume_effects` 的恢复品**不得**进 loot.* 的 `guaranteed[]`。
# R8 的镜像——R8 问「够得着吗」（缺引用 = 违规），R9 问「出现在不该出现的位置了吗」（有引用 = 违规）。
# ---------------------------------------------------------------------------
ITEM_FORBID_LINT = {
    "id_field": "id", "ref_fields": [], "tag_fields": [], "weight_fields": [],
    "forbidden_referrers": [{"category": "loot", "path": "guaranteed[]", "when_field": "consume_effects",
                             "doc": "恢复品不得进掉表保底——保底是确定性速率下界。理由全文见 schema"}],
}


def heal_item(iid, hp=10):
    return {"file": iid + ".json", "obj": {"id": iid, "consume_effects": {"hp": hp}}}


class TestR9ForbiddenReferrer(unittest.TestCase):
    """R9：带 `when_field` 的内容不得被声明类别在声明路径上引用（D-4a「恢复品不进保底」）。

    这条门是 D-4a 那个设计决定的**执行者**：把恢复品放进 `guaranteed` = 玩家每天必得 N 点血 =
    恢复速率从随机变成确定性下界 = 「磨时间」重新变成最优解（正是 D-2 刚修掉的头号结构问题）。
    纪律只写在文档里会腐烂，写成门才守得住。"""

    def _items(self, *defs, lint=None):
        return {"lint": lint or ITEM_FORBID_LINT, "defs": list(defs)}

    def test_heal_item_in_guaranteed_is_flagged(self):
        findings, _ = cc.run_rules([
            self._items(heal_item("item.consumable.yao")),
            {"lint": LOOT_REF_LINT, "defs": [loot_table("loot.q.t", entries=["item.consumable.yao"],
                                                        guaranteed=["item.consumable.yao"])]},
        ], TAG_DOMAINS)
        self.assertEqual(codes(findings), ["R9"])
        self.assertEqual(findings[0].file, "loot.q.t.json", "违规报在**引用方**（掉表）文件上")
        self.assertIn("item.consumable.yao", findings[0].message)
        self.assertIn("guaranteed[0]", findings[0].message, "定位到具体下标，不是整条 guaranteed")

    def test_heal_item_in_entries_only_is_clean(self):
        # 掷骰池不受限：恢复品**可以**掉，只是不保证掉 —— 这正是「随机 vs 确定性下界」的分界。
        findings, _ = cc.run_rules([
            self._items(heal_item("item.consumable.yao"), item("item.weapon.sword")),
            {"lint": LOOT_REF_LINT, "defs": [loot_table("loot.q.t", entries=["item.consumable.yao"],
                                                        guaranteed=["item.weapon.sword"])]},
        ], TAG_DOMAINS)
        self.assertEqual(findings, [])

    def test_item_without_the_field_may_be_guaranteed(self):
        # 无 consume_effects 的东西（装备/秘籍/无效果消耗品）进保底是**合法且被鼓励的**：
        # 它们的价值随数量饱和（一个槽只装一件），保底不会变成线性收入。
        findings, _ = cc.run_rules([
            self._items(item("item.weapon.sword"), {"file": "d.json",
                                                    "obj": {"id": "item.consumable.du", "consume_effects": {}}}),
            {"lint": LOOT_REF_LINT, "defs": [loot_table("loot.q.t", guaranteed=["item.weapon.sword",
                                                                                "item.consumable.du"])]},
        ], TAG_DOMAINS)
        self.assertEqual(findings, [], "空 consume_effects 与缺字段一样不触发（`if val` 口径）")

    def test_undeclared_set_is_not_checked(self):
        # 未声明 forbidden_referrers 的内容集 → 本规则完全不看（同 R8 的默认不检查纪律）。
        findings, _ = cc.run_rules([
            self._items(heal_item("item.consumable.yao"), lint=ITEM_NO_COV_LINT),
            {"lint": LOOT_REF_LINT, "defs": [loot_table("loot.q.t", guaranteed=["item.consumable.yao"])]},
        ], TAG_DOMAINS)
        self.assertEqual(findings, [])

    def test_referrer_category_absent_skips_silently(self):
        # loot 类别当前无任何内容 → 无从校验，静默跳过（同 R2/R8 的 SKIP 纪律，不误报）。
        findings, _ = cc.run_rules([self._items(heal_item("item.consumable.yao"))], TAG_DOMAINS)
        self.assertEqual(findings, [])

    def test_incomplete_declaration_is_noop(self):
        lint = dict(ITEM_FORBID_LINT, forbidden_referrers=[{"category": "loot", "path": "guaranteed[]"}])
        findings, _ = cc.run_rules([
            self._items(heal_item("item.consumable.yao"), lint=lint),
            {"lint": LOOT_REF_LINT, "defs": [loot_table("loot.q.t", guaranteed=["item.consumable.yao"])]},
        ], TAG_DOMAINS)
        self.assertEqual(findings, [], "声明缺 when_field → 本条不生效（不崩、不误报）")

    def test_every_offending_slot_is_reported(self):
        findings, _ = cc.run_rules([
            self._items(heal_item("item.consumable.yao"), heal_item("item.consumable.dan", hp=30),
                        item("item.weapon.sword")),
            {"lint": LOOT_REF_LINT, "defs": [
                loot_table("loot.q.a", guaranteed=["item.consumable.yao"]),
                loot_table("loot.q.b", guaranteed=["item.weapon.sword", "item.consumable.dan"]),
            ]},
        ], TAG_DOMAINS)
        self.assertEqual(codes(findings), ["R9", "R9"], "两张表各报一条，不因第一条就短路")
        self.assertEqual(sorted(f.file for f in findings), ["loot.q.a.json", "loot.q.b.json"])


class TestRealContentHealItemsStayOutOfGuaranteed(unittest.TestCase):
    """**真实内容**的 D-4a 回归钉（不是合成 fixture）：库里每一件带 `consume_effects` 的恢复品，
    都不在任何真实掉表的 `guaranteed[]` 里；且至少存在一件恢复品（否则本条会被「一件都没有」满足 =
    断言被失败值满足）。把金创药放回任一 guaranteed → 本条 + check_content 同时转红。"""

    def _load(self, rel):
        out = []
        for f in sorted((cc.GODOT_PROJ / rel).glob("*.json")):
            out.append(json.loads(f.read_text(encoding="utf-8")))
        return out

    def test_no_heal_item_is_guaranteed_in_real_loot_tables(self):
        healers = {d["id"] for d in self._load("labs/loot_lab/data/items") if d.get("consume_effects")}
        self.assertGreaterEqual(len(healers), 1, "前提：库里真有恢复品（否则本条被空集满足）")
        tables = self._load("labs/loot_lab/data/loot")
        self.assertGreaterEqual(len(tables), 1, "前提：真有掉表")
        for t in tables:
            for gid in t.get("guaranteed", []):
                if t["id"] == "loot.qinghe.farmland_provisions" and gid == "item.consumable.qinghe_shaobing":
                    self.assertEqual(t["guaranteed"], [gid, gid], "finite pantry gives exactly two bread")
                    continue
                self.assertNotIn(gid, healers,
                                 "掉表 %s 的保底掉落 %s 是恢复品（确定性速率下界 → 磨时间重回最优解）"
                                 % (t["id"], gid))


class TestFiniteStockRestorativeGuarantee(unittest.TestCase):
    def _sets(self, stock=2, renewal=0, extra_source=False, extra_medicine=False):
        rule = {"category": "loot", "path": "guaranteed[]", "when_field": "consume_effects",
                "allowed_refs": [{"referrer_id": "loot.q.pantry", "target_id": "item.consumable.food",
                                  "source_ids": ["tile.q.farm"], "source_ref_path": "loot_tables[]",
                                  "stock_field": "resource_pools.grain", "capacity_field": "resource_capacity.grain",
                                  "renewal_field": "respawn_day", "max_refs": 2}]}
        items = {"lint": dict(ITEM_FORBID_LINT, forbidden_referrers=[rule]),
                 "defs": [heal_item("item.consumable.food"), heal_item("item.consumable.yao")]}
        guaranteed = ["item.consumable.food", "item.consumable.food"]
        if extra_medicine:
            guaranteed.append("item.consumable.yao")
        tables = {"lint": LOOT_REF_LINT, "defs": [loot_table("loot.q.pantry", guaranteed=guaranteed)]}
        source = {"file": "tile.q.farm.json", "obj": {"id": "tile.q.farm", "loot_tables": ["loot.q.pantry"],
                  "resource_pools": {"grain": stock}, "resource_capacity": {"grain": 2}, "respawn_day": renewal}}
        sources = {"lint": {"id_field": "id", "ref_fields": [{"path": "loot_tables[]", "category": "loot"}]},
                   "defs": [source]}
        if extra_source:
            sources["defs"].append({"file": "tile.q.other.json", "obj": {"id": "tile.q.other",
                "loot_tables": ["loot.q.pantry"], "resource_pools": {}, "resource_capacity": {}, "respawn_day": 100}})
        return [items, tables, sources]

    def test_finite_declared_source_allows_only_its_food_pair(self):
        findings, _ = cc.run_rules(self._sets(), TAG_DOMAINS)
        self.assertEqual(findings, [])
        findings, _ = cc.run_rules(self._sets(extra_medicine=True), TAG_DOMAINS)
        self.assertEqual(codes(findings), ["R9"])
        self.assertIn("item.consumable.yao", findings[0].message)

    def test_empty_renewable_or_undeclared_source_does_not_authorize_guarantee(self):
        for changes in ({"stock": 0}, {"renewal": 100}, {"extra_source": True}):
            findings, _ = cc.run_rules(self._sets(**changes), TAG_DOMAINS)
            self.assertEqual(codes(findings), ["R9", "R9"], changes)

    def test_more_than_two_food_references_does_not_authorize_guarantee(self):
        sets = self._sets()
        sets[1]["defs"][0]["obj"]["guaranteed"].append("item.consumable.food")
        findings, _ = cc.run_rules(sets, TAG_DOMAINS)
        self.assertEqual(codes(findings), ["R9", "R9", "R9"])


class TestSkipTally(unittest.TestCase):
    """SKIP 面可打印（G6 第二条）：「44 处引用跳过」这个数字长期不变，没人知道里面装的是什么。
    SkipTally 保持整数语义（既有断言一字不改），另带按 (目标类别, 引用方类别, 字段) 的明细。"""

    def test_int_semantics_preserved(self):
        tally = cc.SkipTally({("poi", "tile", "known_pois[]"): 4, ("build", "case", "build_id"): 30})
        self.assertEqual(tally, 34)
        self.assertTrue(tally)
        self.assertFalse(cc.SkipTally())

    def test_detail_carries_target_and_source(self):
        lint = {"id_field": "character_id",
                "ref_fields": [{"path": "passive_id", "category": "mindlaw"}],
                "tag_fields": [], "weight_fields": []}
        defs = [{"file": "l.json", "obj": {"character_id": "npc.town.hero", "passive_id": "mindlaw.tiebushan"}}]
        _, skips = cc.run_rules([{"lint": lint, "defs": defs}], TAG_DOMAINS)
        self.assertEqual(skips, 1)
        self.assertEqual(skips.by_ref, {("mindlaw", "npc", "passive_id"): 1})

    def test_format_skip_summary_groups_by_target_category(self):
        tally = cc.SkipTally({
            ("poi", "tile", "known_pois[]"): 4,
            ("poi", "tile", "hidden_pois[]"): 3,
            ("build", "case", "build_id"): 30,
        })
        line = cc.format_skip_summary(tally)
        self.assertIn("build×30（case.build_id）", line)
        self.assertIn("poi×7", line)
        self.assertIn("tile.known_pois[]", line)
        self.assertLess(line.index("build×30"), line.index("poi×7"), "按处数降序，大头在前")

    def test_format_skip_summary_empty(self):
        self.assertEqual(cc.format_skip_summary(cc.SkipTally()), "")


class TestShortDoc(unittest.TestCase):
    def test_takes_first_clause(self):
        self.assertEqual(cc._short_doc("v1 唯一获取通道 = 掉表——市场销赃递延。理由全文"), "v1 唯一获取通道 = 掉表")

    def test_truncates(self):
        self.assertEqual(cc._short_doc("x" * 100, limit=10), "x" * 10 + "…")

    def test_blank(self):
        self.assertEqual(cc._short_doc(None), "")
        self.assertEqual(cc._short_doc("   "), "")


class TestRealSchemaCoverageDeclarations(unittest.TestCase):
    """R8 的**范围**是 schema 侧声明的单一权威（linter 零硬编码类别名）。这条钉住实际纳入面：
    只有 loot_lab 的 item/loot 两集声明 coverage —— 谁想扩大范围，得先在这里说明白。
    （GDScript 侧 test_item_def.gd / test_loot_table_def.gd 的 lint drift 门尚未覆盖 coverage 键，
    见本棒报告的「下次建议」。）"""

    def _lint(self, rel):
        return json.loads((cc.GODOT_PROJ / rel).read_text(encoding="utf-8"))["lint"]

    def test_item_declares_loot_as_referrer(self):
        cov = self._lint("labs/loot_lab/data/schemas/item_def.schema.json")["coverage"]
        self.assertEqual([r["category"] for r in cov["required_referrers"]], ["loot"])
        self.assertTrue(cov.get("doc"), "coverage 须带 doc（违规行会引用它的第一小节）")

    def test_loot_declares_tile_as_referrer(self):
        cov = self._lint("labs/loot_lab/data/schemas/loot_table_def.schema.json")["coverage"]
        self.assertEqual([r["category"] for r in cov["required_referrers"]], ["tile"])

    def test_coverage_scope_is_exactly_two_content_sets(self):
        declared = []
        for _, schema_rel in cc.CONTENT_SETS:
            lint = json.loads((cc.GODOT_PROJ / schema_rel).read_text(encoding="utf-8")).get("lint") or {}
            if lint.get("coverage", {}).get("required_referrers"):
                declared.append(Path(schema_rel).name)
        self.assertEqual(sorted(set(declared)), ["item_def.schema.json", "loot_table_def.schema.json"],
                         "R8 纳入面变化必须是有意的（保守纪律：宁可漏报不要误报）")


class TestLintPathsIntegration(unittest.TestCase):
    """经真实文件系统（tempdir）跑 lint_paths —— 覆盖发现/加载/坏 JSON 路径。"""

    def _write(self, path, obj):
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(obj), encoding="utf-8")

    def test_clean_and_dirty_tempdir(self):
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            schema_dir = root / "schemas"
            skills_dir = root / "skills"
            # schema（含 lint 段）
            self._write(schema_dir / "skill_def.schema.json", {"type": "skill_def", "lint": SKILL_LINT})
            # tag 权威
            self._write(root / "tag_registry.json", {"domains": {"combat": ["palm", "cold"]}})
            # 干净内容
            self._write(skills_dir / "a.json", {"id": "skill.palm.a", "tags": ["palm"]})
            content_sets = [(skills_dir, schema_dir / "skill_def.schema.json")]
            findings, _ = cc.lint_paths(content_sets, root / "tag_registry.json")
            self.assertEqual(findings, [])
            # 加一个未登记 tag 的文件 → R3
            self._write(skills_dir / "b.json", {"id": "skill.palm.b", "tags": ["banana"]})
            findings, _ = cc.lint_paths(content_sets, root / "tag_registry.json")
            self.assertEqual(codes(findings), ["R3"])

    def test_bad_json_reported(self):
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            self._write(root / "schemas" / "skill_def.schema.json", {"type": "skill_def", "lint": SKILL_LINT})
            self._write(root / "tag_registry.json", {"domains": {"combat": ["palm"]}})
            (root / "skills").mkdir(parents=True, exist_ok=True)
            (root / "skills" / "broken.json").write_text("{ not valid json", encoding="utf-8")
            content_sets = [(root / "skills", root / "schemas" / "skill_def.schema.json")]
            findings, _ = cc.lint_paths(content_sets, root / "tag_registry.json")
            self.assertEqual(codes(findings), ["LOAD"])


class TestSpatialAdmission(unittest.TestCase):
    def fixture(self, *, wave=0):
        def entry(obj):
            return {"file": obj.get("id", obj.get("character_id")) + ".json", "obj": obj}
        skills = [entry({"id": "skill.test.one", "schema_version": 2, "animation_cue": "one"}),
                  entry({"id": "skill.test.unreferenced", "schema_version": 2, "animation_cue": "unused"})]
        loadouts = [entry({"character_id": "npc.test.one", "slots": [{"skill_id": "skill.test.one"}]})]
        arena = entry({"id": "topology.test.one", "schema_version": 2})
        encounter = entry({"id": "encounter.test.one", "topology_id": "topology.test.one",
                           "units": [{"loadout_id": "npc.test.one", "wave": wave}]})
        sets = [{"lint": {"id_field": "id"}, "defs": skills + [arena, encounter]},
                {"lint": {"id_field": "character_id"}, "defs": loadouts}]
        return sets, skills, loadouts, arena, encounter

    def findings(self, sets):
        return [f for f in cc.run_rules(sets, {})[0] if f.rule == "R10"]

    def test_all_v2_skills_including_unreferenced_cues_are_unique(self):
        sets, skills, _, _, _ = self.fixture()
        self.assertEqual(self.findings(sets), [])
        skills[1]["obj"]["animation_cue"] = "one"
        self.assertTrue(self.findings(sets))

    def test_missing_malformed_and_reserved_cues_reject(self):
        for cue in [None, "", "Upper", "basic_attack", 17]:
            with self.subTest(cue=cue):
                sets, skills, _, _, _ = self.fixture()
                skills[1]["obj"]["animation_cue"] = cue
                self.assertTrue(self.findings(sets))

    def test_all_waves_require_v2_skill_closure(self):
        for wave in [0, 2]:
            with self.subTest(wave=wave):
                sets, skills, _, _, _ = self.fixture(wave=wave)
                skills[0]["obj"]["schema_version"] = 1
                skills[0]["obj"].pop("animation_cue")
                self.assertTrue(self.findings(sets))

    def test_missing_loadout_or_skill_fails_even_without_reference_schema(self):
        sets, _, loadouts, _, encounter = self.fixture()
        encounter["obj"]["units"][0]["loadout_id"] = "npc.test.missing"
        self.assertTrue(self.findings(sets))
        encounter["obj"]["units"][0]["loadout_id"] = "npc.test.one"
        loadouts[0]["obj"]["slots"][0]["skill_id"] = "skill.test.missing"
        self.assertTrue(self.findings(sets))

    def test_legacy_arena_and_empty_basic_attack_loadout_remain_valid(self):
        sets, skills, loadouts, arena, _ = self.fixture()
        skills[0]["obj"]["schema_version"] = 1
        skills[0]["obj"].pop("animation_cue")
        arena["obj"]["schema_version"] = 1
        self.assertEqual(self.findings(sets), [])
        arena["obj"]["schema_version"] = 2
        loadouts[0]["obj"]["slots"] = []
        self.assertEqual(self.findings(sets), [])


if __name__ == "__main__":
    unittest.main(verbosity=2)
