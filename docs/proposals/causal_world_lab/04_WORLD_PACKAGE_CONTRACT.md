# WorldPackage v0 Contract 草案

状态：design contract，Gate 0 前允许破坏性修改

## 1. 契约目标

`WorldPackage` 是离线生成结果，不是 `Jianghu GameState`、save、event log 或 narrative script。
它必须能被不认识 generator internals 的消费者独立验证。

顶层只包含 `manifest` 与 `payload`：

```json
{
  "manifest": {
    "schema_version": 0,
    "package_id": "world.qinghe.seed_18273",
    "generator_version": "worldgen_v0",
    "ruleset_version": "qinghe_rules_v0",
    "seed": 18273,
    "source_manifest_hash": "sha256:<hex>",
    "payload_hash": "sha256:<hex>"
  },
  "payload": {
    "scope": {},
    "chronology": {},
    "sources": [],
    "rules": [],
    "entities": {},
    "relations": [],
    "historical_events": [],
    "claims": [],
    "mysteries": [],
    "initial_conditions": {}
  }
}
```

`payload_hash` 只覆盖 canonical `payload` bytes，不覆盖 `manifest`，避免 self-hash。完整 artifact 的文件
SHA-256 另记在 generation receipt。

## 2. ID 规则

格式：`category.namespace.name[.variant]`，ASCII lowercase snake_case 段。

V0 category 闭集：

```text
world region settlement institution faction person resource
relation history claim mystery clue source rule
```

要求：

- 全 package ID 唯一；
- ID 只用于身份和引用，不用于决定社会赢家、优先级或平局；
- display name 与 ID 分离；
- 重命名 ID 并同步引用，不应改变领域结果；
- generator 的排序需要稳定时，可按领域字段排序；不得用 ID 字典序暗藏社会优先权。

## 3. Scope 与 chronology

```json
{
  "scope": {
    "world_id": "world.qinghe.exp001",
    "region_ids": ["region.qinghe.county"],
    "spatial_scale": "county",
    "settlement_cap": 5,
    "person_cap": 12
  },
  "chronology": {
    "calendar_id": "great_jing_v0",
    "historical_origin_year": -120,
    "runtime_epoch_year": 0
  }
}
```

V0 只允许 `spatial_scale=county`。`calendar_id` 是 ruleset 中的闭集枚举，不是世界实体 ID。

## 4. Source 与 rule registry

Package 内保留最小、可审计的 source/rule registry，使消费者能检查 provenance closure，但不复制整篇
受版权保护的资料：

```json
{
  "sources": [
    {
      "id": "source.qinghe.design_assumption_river",
      "source_type": "design_assumption",
      "citation": "EXP001 authored anchor: navigable county river",
      "allowed_claim_scope": ["geography", "transport"],
      "forbidden_claim_scope": ["real_dynasty_person", "historical_reconstruction"]
    }
  ],
  "rules": [
    {
      "id": "rule.qinghe.license_control_v0",
      "rule_version": 0,
      "input_predicates": ["regulates", "depends_on"],
      "output_predicates": ["controls"],
      "source_ids": ["source.qinghe.design_assumption_river"]
    }
  ]
}
```

真实研究资料只保存短 citation/locator、授权与推断边界；source manifest 另以 hash 固定。Rule registry 描述
可见语义，不替代被版本控制的实现。

## 5. Typed entities

`entities` 使用按类型分组的数组；每类有自己的 schema，不使用万能 `attributes` blob。

```json
{
  "entities": {
    "regions": [],
    "settlements": [],
    "institutions": [],
    "factions": [],
    "persons": [],
    "resources": []
  }
}
```

### Region v0

```json
{
  "id": "region.qinghe.county",
  "display_name": "清河县",
  "terrain_tags": ["river_plain"],
  "climate_tags": ["temperate_monsoon"],
  "resource_ids": ["resource.qinghe.rice", "resource.qinghe.salt_route"],
  "source_claim_ids": ["claim.qinghe.anchor_geography"]
}
```

### Settlement v0

```json
{
  "id": "settlement.qinghe.county_seat",
  "display_name": "清河县城",
  "region_id": "region.qinghe.county",
  "settlement_type": "county_seat",
  "population_band": "medium",
  "access": {
    "river_bp": 8000,
    "road_bp": 6000,
    "market_bp": 7500
  },
  "institution_ids": [],
  "dominant_resource_ids": [],
  "founding_claim_id": "claim.qinghe.settlement_founding"
}
```

使用 band 或整数定点值，不使用未经定义的 float。人口首版使用 band，避免伪精确人口模型。

### Institution v0

```json
{
  "id": "institution.qinghe.salt_license_office",
  "display_name": "盐引所",
  "institution_type": "regulatory_office",
  "jurisdiction_region_ids": ["region.qinghe.county"],
  "controls_resource_ids": ["resource.qinghe.salt_route"],
  "beneficiary_faction_ids": [],
  "burdened_faction_ids": [],
  "founded_by_event_id": "history.qinghe.salt_license_created",
  "current_pressure_bp": 4200
}
```

### Faction v0

```json
{
  "id": "faction.qinghe.salt_merchants",
  "display_name": "盐商公所",
  "faction_type": "trade_association",
  "base_settlement_id": "settlement.qinghe.county_seat",
  "resource_interests": [
    {"resource_id": "resource.qinghe.salt_route", "interest_type": "control"}
  ],
  "institution_ids": [],
  "goal_claim_ids": [],
  "constraint_claim_ids": []
}
```

### Person v0

```json
{
  "id": "person.qinghe.lin_wan",
  "display_name": "林晚",
  "birth_year": -24,
  "home_settlement_id": "settlement.qinghe.county_seat",
  "occupation": "clerk",
  "faction_ids": [],
  "institution_ids": [],
  "knowledge_claim_ids": [],
  "goal_claim_ids": [],
  "fear_claim_ids": [],
  "origin_claim_id": "claim.qinghe.lin_wan_origin"
}
```

Person 不含 HP、战斗 stats、inventory 或 runtime relationship 数值。那些属于 consumer runtime。

### Resource v0

```json
{
  "id": "resource.qinghe.salt_route",
  "display_name": "盐运通路",
  "resource_type": "transport_access",
  "unit": "capacity_bp",
  "baseline_amount": 7000,
  "region_ids": ["region.qinghe.county"]
}
```

V0 只对少量资源定义单位与合法范围。没有单位的资源值不得进入经济规则。

## 6. Relations 是一等对象

```json
{
  "id": "relation.qinghe.guild_controls_route",
  "source_id": "faction.qinghe.salt_merchants",
  "relation_type": "controls",
  "target_id": "resource.qinghe.salt_route",
  "valid_from_year": -18,
  "valid_until_year": null,
  "strength_bp": 7200,
  "cause_event_ids": ["history.qinghe.salt_license_created"],
  "claim_id": "claim.qinghe.guild_control"
}
```

`relation_type` 闭集首版只含：

```text
owns controls depends_on regulates protects exploits owes fears allied_with rivals
```

每种关系必须定义方向、是否对称、合法 source/target 类型、strength 语义与有效期。不允许只靠英文词感猜测。

## 7. HistoricalEvent 与 causality

```json
{
  "id": "history.qinghe.salt_license_created",
  "historical_year": -18,
  "sequence": 10,
  "event_type": "institution_founded",
  "actor_ids": ["faction.qinghe.salt_merchants"],
  "subject_ids": ["institution.qinghe.salt_license_office"],
  "cause_claim_ids": ["claim.qinghe.river_trade_growth"],
  "effect_claim_ids": ["claim.qinghe.guild_control"],
  "source_claim_ids": []
}
```

要求：

- `(historical_year, sequence, id)` 形成稳定排序；id 只作最终序列化平局，不得决定领域赢家；
- cause claim 的支持事件必须早于 effect，除非 rule 显式声明 simultaneous aggregation；
- event 不直接保存自由文本 effects；effects 是 typed claims/relations/entity fields；
- historical event 不是 `Jianghu GameEvent`。

## 8. Claim 与 provenance

```json
{
  "id": "claim.qinghe.guild_control",
  "authority": "derived_fact",
  "subject_id": "faction.qinghe.salt_merchants",
  "predicate": "controls",
  "object_ref": "resource.qinghe.salt_route",
  "object_value": null,
  "valid_from_year": -18,
  "valid_until_year": null,
  "source_ids": [],
  "source_claim_ids": ["claim.qinghe.river_trade_growth"],
  "source_event_ids": ["history.qinghe.salt_license_created"],
  "derivation_rule_id": "rule.qinghe.license_control_v0"
}
```

`object_ref` 与 `object_value` 恰有一个非 null。`authored_anchor` 可以没有 derivation rule，但必须有
`source_ids`；`generated_fact`/`derived_fact` 必须有 source claim/event refs 与已登记 rule。

Why-chain 从 claim 沿 source refs 递归，最终必须到：

- 一个带 source record 的 authored anchor；或
- 一个显式 `assumption` source，且 projection 必须可显示该假设性质。

## 9. Mystery / knowledge partition

Mystery 不等于 quest，也不等于一段隐藏 prose：

```json
{
  "id": "mystery.qinghe.missing_salt_boats",
  "truth_claim_ids": ["claim.qinghe.guild_control"],
  "clues": [
    {
      "clue_id": "clue.qinghe.warehouse_receipt",
      "supports_claim_ids": ["claim.qinghe.guild_control"],
      "weakens_claim_ids": [],
      "known_by_ids": ["person.qinghe.lin_wan"],
      "visibility": "private"
    }
  ],
  "competing_interpretation_claim_ids": [],
  "player_visible_at_epoch": false
}
```

Projection 必须带 audience/knowledge filter。Chronicle 的 omniscient debug mode 与 player-view mode 是不同 artifact；
player view 不得因为 package 包含 truth 就泄露它。

## 10. Initial conditions

`initial_conditions` 是 consumer-neutral 的 day-0 领域条件，不是 save：

```json
{
  "active_institution_ids": [],
  "active_relation_ids": [],
  "current_institution_pressures": [
    {"institution_id": "institution.qinghe.salt_license_office", "pressure_bp": 4200}
  ],
  "starting_knowledge": [
    {"person_id": "person.qinghe.lin_wan", "claim_ids": []}
  ],
  "open_tension_claim_ids": []
}
```

禁止放入 `player.hp`、inventory、battle state、crime heat、Godot path 或 save version。

## 11. Hard invariants

Validator 至少检查：

1. schema closed，未知字段拒绝；
2. ID 唯一、category 正确；
3. 所有引用存在且类型相容；
4. 所有 integer 在字段合法范围内；
5. source/rule registry 闭合，claim authority/source/rule 组合合法；
6. generated/derived why-chain 可达 source/assumption；
7. historical causality 不引用未来；
8. relation 有效期与 cause event 相容；
9. mystery clue 引用闭合、truth 与 player knowledge 分离；
10. payload hash 重算一致；
11. canonical serialize 后 round-trip bytes 相同；
12. ID rename mutation 不改变以领域属性计算的结果；
13. presentation/proposal claim 不可作为 generator fact 输入；
14. cap 是上限，生成器不得用 filler 强行补满。

## 12. Bridge 到 Jianghu

Worldgen 不直接输出 `Jianghu GameState`。未来 importer 由主仓定义，至少分三步：

```text
validate WorldPackage
→ map supported fields into consumer-owned initialization model
→ construct and validate canonical GameState using Jianghu-owned code
```

Bridge receipt 必须列：

- package schema/ruleset/hash；
- pinned consumer commit/blob；
- 每个字段 `mapped | intentionally_ignored | blocked | unmapped`；
- importer 运行后的 consumer state hash；
- 不支持字段不得静默丢弃。

在 importer preflight 之前，所有字段一律视为 `unmapped`，不得在 worldgen README 中声称“可接 Jianghu”。
