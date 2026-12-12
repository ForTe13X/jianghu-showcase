class_name SkeletonBattleLog
extends RefCounted
## BattleReport → 可读文本行（W0-b）。**纯函数**：零 Node、零 RNG、零状态写入、不读盘（内容库由调用方注入）
## → 可单测、可对同一 report 反复渲染。屏幕只负责上色，文本生成全在这里。
##
## **这是"播放战报"不是"重算战斗"**（ADR-0005 #9）：本类只读 report.events，绝不调 ActionExecutor /
## DamagePipeline / BattleView / TargetRules —— 那些是结算内核，在场景树侧碰它们 = 现场模拟。
##
## **中文文案只准放在本文件顶部的 const 表里**（见 CLAUDE.md 规则）：`all_display_text()` 是缺字门
## （test_font_coverage）的扫描入口，内联中文字面量会绕过缺字门 → 生僻字变豆腐块且无人发现。
##
## 输出 = `[{kind, text}]`。**刻意不直接产 bbcode**：kind 是语义（这行是什么），颜色是表现（怎么显示）
## —— 分开后单测断言的是"第 3 行是 skip 且写着内力不足"，而不是一串带标签的字符串。

const KIND_HEADER := "header"      # 遭遇名
const KIND_META := "meta"          # 副信息（拓扑/目标/seed）
const KIND_SECTION := "section"    # 小节标题
const KIND_TURN := "turn"          # 回合分隔
const KIND_ACTION := "action"      # 主行动（谁对谁做了什么）
const KIND_DETAIL := "detail"      # 缩进细节（护盾/状态/被动）
const KIND_SKIP := "skip"          # rule_fire：这招为什么没放
const KIND_RESULT := "result"      # 结果

## 归因小结最多列几条（SPEC 体验验收：「每场败仗战报能自动指出 1-3 个可调整原因」）。
const TOP_REASONS: int = 3

## rule_fire 的 reason 枚举 → 中文（权威 = ActionExecutor 的 R_* 常量；对不上 = 对方加了新 reason，
## 由 test_battle_log 的 drift 门拦下，而不是在战报里静默显示英文枚举）。
const REASON_TEXT := {
	"selected": "选中",
	"unknown_skill": "招式不存在",
	"no_charges": "次数用尽",
	"cooldown": "冷却中",
	"insufficient_qi": "内力不足",
	"condition_false": "条件不满足",
	"no_legal_target": "无合法目标",
	"stance_suppressed": "方针压制",
	"no_escape_route": "无撤离路线",
	"immobilized": "被缠住·轻功被封",
}

const RESULT_TEXT := {
	"win": "胜",
	"lose": "负",
	"escape": "脱离",
	"timeout": "未分胜负",
}

const OBJECTIVE_TEXT := {
	"defeat": "击败",
	"escape": "脱离",
}

## 被动触发器 → 中文（权威 = MindlawDef 的 7 触发器白名单）。
const TRIGGER_TEXT := {
	"on_battle_start": "开战",
	"on_turn_start": "回合起",
	"on_hit_taken": "受击",
	"on_crit_dealt": "会心",
	"on_kill": "击杀",
	"on_hp_below": "血危",
	"on_status_gained": "中招",
}

const DMG_TYPE_TEXT := {
	"physical": "外伤",
	"internal": "内伤",
}

## tile 可见度四档 → 中文（权威 = WorldTileState.VISIBILITIES；文字取自 phase0 §04 原定义）。
## WT7a 起：世界屏（world_screen.gd）复用本类作它唯一的文案落点（CONTRACT「中文文案的落点」钉死
## 只准两处，本类是其一）——类名仍叫 BattleLog 是历史遗留，其 const 表已是全 skeleton_lab 共用注册处。
const VISIBILITY_TEXT := {
	"unknown": "未知",
	"rough": "粗知",
	"known": "明知",
	"insight": "洞悉",
}

## 匪患粗略档四档 → 中文（D-18 世界屏邻接按钮用；权威枚举 = `SkeletonGameState.BANDIT_BAND_*`，
## 照 VISIBILITY_TEXT 先例）。**只在可见度 `rough` 这一档出现**：`unknown` 走 `UI["bandit_hidden"]`、
## `known`/`insight` 走 `UI["bandit_exact"]` 的准数。world_screen.gd 经本表翻译——**所有中文经此 const**，
## 禁 world_screen 内联（缺字门的反射面只覆盖本文件，加到 world_screen.gd 里会整个绕过去）。
## drift：`BANDIT_BAND_*` 增删而这里没跟 → `test_game_state` 的覆盖门红。
const BANDIT_BAND_TEXT := {
	"none": "太平",
	"sparse": "匪患稀少",
	"common": "匪患常有",
	"rampant": "匪患猖獗",
}

## 通缉档位五档 → 中文（CL7b 世界屏通缉面板用；权威枚举 = ClWantedState.TIERS，照 VISIBILITY_TEXT 先例）。
## world_screen.gd 经本表把 wanted_tier 英文枚举翻成中文展示——**所有中文经此 const**，禁 world_screen 内联。
## 加进 all_display_text() 使缺字门 test_font_coverage 扫到（否则生僻字变豆腐块没人发现）。
const WANTED_TIER_TEXT := {
	"clean": "清白",
	"suspect": "疑犯",
	"wanted": "通缉",
	"notorious": "恶名",
	"kill_on_sight": "格杀勿论",
}

## 装备槽五档 → 中文（L9b 世界屏行装面板用；权威枚举 = `LtInventory.EQUIP_SLOTS`，照 VISIBILITY_TEXT /
## WANTED_TIER_TEXT 先例）。world_screen.gd 经本表把 slot 英文枚举翻成中文展示——**所有中文经此 const**，
## 禁 world_screen 内联。加进 all_display_text() 使缺字门 test_font_coverage 扫到。
## drift：新增槽位（loot_lab 改 EQUIP_SLOTS）而这里没跟 → `test_skeleton_main` 的覆盖门红。
const EQUIP_SLOT_TEXT := {
	"main_hand": "主手",
	"off_hand": "副手",
	"armor": "护身",
	"accessory": "佩饰",
	"trinket": "随身",
}

## 四维属性 → 中文（Z4 世界屏行装区的「这一步会把我的数字变成什么」用；**枚举权威 =
## `LtItemDef.STAT_MOD_KEYS`**，照 VISIBILITY_TEXT / EQUIP_SLOT_TEXT 先例：skeleton 侧只登记译名，
## 不另抄一份闭集）。world_screen.gd 经本表把 stat 键翻成中文——**所有中文经此 const**，禁内联。
## 加进 all_display_text() 使缺字门 test_font_coverage 扫到。
## **只有这四个键**：`hp`/`qi` 是资源不是属性（loot_lab 那条闭集注释的原话），装备的 `stat_mods`
## 改不到它们，故这里出现第五个键就说明有人在展示侧编了一维。
## drift：loot_lab 增删 `STAT_MOD_KEYS` 而这里没跟 → `test_battle_log` 的覆盖门红。
const STAT_TEXT := {
	"attack": "攻",
	"defense": "防",
	"speed": "速",
	"evasion": "闪",
}

## 属性（元素）→ 中文（R2 世界屏「身上」那一行用；权威闭集 = combat 的
## `data/registries/element_registry.json` 六个 token，照 VISIBILITY_TEXT / STAT_TEXT 先例：
## skeleton 侧只登记译名，不另抄一份闭集，也**不登记任何抗性数值**）。
## world_screen.gd 经本表把 `StatusDef.resists` 的键翻成中文——**所有中文经此 const**，禁内联。
## 查不到的 token **退回裸英文**（`ELEMENT_TEXT.get(e, e)`，同 `_item_name`/`_perk_name` 的兜底哲学：
## 漏登记一个元素要在界面上一眼可见，而不是变成一句沉默的谎）。
## **`neutral` 也登记**：它是 identity 档（「无属」），今天没有任何 `resists` 用它作键，
## 但登记它的成本是一行、漏登记它的代价是屏上冒出一个英文单词。
## drift：`element_registry.json` 增删 token、或真实 `StatusDef.resists` 里冒出本表没有的键
## → `test_battle_log` 的覆盖门红。
const ELEMENT_TEXT := {
	"neutral": "无属",
	"cold": "寒",
	"yang": "阳",
	"poison": "毒",
	"blood": "血",
	"thunder": "雷",
}

## R10-08 build-preview enum translations. These tables translate only DTO
## vocabulary; content ids (skill/status/loadout names) deliberately stay out.
const STANCE_TEXT := {
	"kill": "取胜",
	"breakout": "脱离",
}

const TARGET_RULE_TEXT := {
	"all_adjacent_enemies": "邻近全敌",
	"nearest_enemy": "最近之敌",
	"lowest_hp_enemy": "气血最低之敌",
	"priority_controller": "优先控制者",
	"self": "自身",
}

const EFFECT_TYPE_TEXT := {
	"apply_status": "施加状态",
	"shield": "获得护盾",
}

const CONDITION_KIND_TEXT := {
	"target_has_status": "目标具有所需状态",
}

## 战前可选 build 的中文名（S3 世界屏「武学」区用；**id 权威 = `SkeletonGameState.BUILD_CHOICES`**，
## 照 VISIBILITY_TEXT / WANTED_TIER_TEXT / EQUIP_SLOT_TEXT 先例）。world_screen.gd 经本表把 loadout id
## 翻成中文展示——**所有中文经此 const**，禁 world_screen 内联。加进 all_display_text() 使缺字门扫到。
## 名字**带上这套 build 擅长什么**（「控制流·雷音震群」而非「控制流」）：候选表是玩家唯一能看到的
## build 说明，招式名要现查得走 `BattleAssembler.load_libs()`（跨 lab 入口，屏够不着），故名字自带线索。
## drift：`BUILD_CHOICES` 增删而这里没跟 → `test_game_state` 的覆盖门红。
const BUILD_NAME := {
	"npc.qinghe.chen_yu": "通用·拳掌刀飞刀",
	"npc.qinghe.chen_yu.control": "控制流·雷音震群",
	"npc.qinghe.chen_yu.oneshot": "元素一击·奔雷破罡",
	"npc.qinghe.chen_yu.breakout_focus": "脱离·集火破网",
}

## 世界遭遇（`enc.*`）的**世界叙事身份**中文名（S3）。战报抬头默认取 combat 遭遇模板的 `display_name`，
## 而 boss 复用的是 S5 的平衡测试模板（`encounter.qinghe.pareto_boss_control`，名字叫「S5 Pareto·boss 格·
## 控制流」）——那是给矩阵报告读的开发期标识，摆到玩家眼前是错的。故本表给世界侧遭遇一个玩家看得懂的名字，
## `SkeletonMain._enter_world_battle` 在装配后覆盖 setup 的 display_name（**只改展示名，不碰任何单位/拓扑/
## 目标**）。表里没有的 enc 一律沿用模板名（现状不变）。世界屏「挑战」按钮也读同一份，一名两用不漂移。
## **D-12 起表里不止 boss**：那一棒把三个 `encounter_id: null` 的触发器接上了既有 combat 模板
## （破庙→`duel_standoff`、废镖局→`duel_rival`、黑风寨→`skirmish_1v3`），而那些模板的 `display_name`
## 是给矩阵报告读的开发期标识（「校场混战·一对一」「清河演武·会武」「校场混战·一对三」），
## 摆到玩家眼前同样是错的 —— 与 boss 复用 `pareto_boss_control` 时是同一个问题、同一个解法。
## 三条名字**刻意只用既有 display_name 已出现过的字**（缺字门零新增风险）。
const WORLD_ENCOUNTER_NAME := {
	"enc.qinghe.jingang_trial": "破庙·金刚尊者",
	"enc.qinghe.temple_scavenger": "破庙·拾荒客",
	"enc.qinghe.escort_looter": "废镖局·盗宝贼",
	"enc.qinghe.blackwind_patrol": "黑风寨·巡逻队",
}

## R10-13：CbtDefeatAnalysis 的闭集 observation code → **只陈述本场记录**的玩家文案。
## key 直接引用 combat facade 的公共常量，不在 skeleton 另抄一份枚举；双向 drift 门在
## `test_battle_defeat_feedback.gd`。这些句子不得写成原因、建议、反事实或身份特化结论。
const DEFEAT_OBSERVATION_TEXT := {
	CbtDefeatAnalysis.CODE_ESCAPE_BLOCKED_IMMOBILIZED:
		"本场记录：我方撤离行因被缠住而未执行。",
	CbtDefeatAnalysis.CODE_PLAYER_TOOK_REFLECT_DAMAGE:
		"本场记录：敌方反弹伤害落在我方。",
	CbtDefeatAnalysis.CODE_ESCAPE_ROUTE_BLOCKED:
		"本场记录：我方撤离行因当时无撤离路线而未执行。",
	CbtDefeatAnalysis.CODE_PLAYER_ACTION_SKIPPED_STUNNED:
		"本场记录：我方有行动因眩晕而跳过。",
	CbtDefeatAnalysis.CODE_ENEMY_DAMAGE_IMMUNE:
		"本场记录：我方攻击曾被敌方免疫。",
	CbtDefeatAnalysis.CODE_ENEMY_SHIELD_ABSORBED_DAMAGE:
		"本场记录：敌方护盾曾吸收我方伤害。",
	CbtDefeatAnalysis.CODE_PLAYER_SKILL_BLOCKED_INSUFFICIENT_QI:
		"本场记录：我方招式曾因内力不足而未放。",
	CbtDefeatAnalysis.CODE_PLAYER_SKILL_BLOCKED_COOLDOWN:
		"本场记录：我方招式曾因冷却中而未放。",
	CbtDefeatAnalysis.CODE_PLAYER_ATTACK_MISSED:
		"本场记录：我方攻击曾未命中。",
}

## damage_breakdown 的 stage → 中文短标签（W1 飘字归因用）。权威 = `DamagePipeline` 的 9 个 STAGE_* 常量
## （4 个 fold_group + raw/variance/scale/pincer/floor）；对方新增 stage 而这里没跟 → `SkeletonBattleView`
## 会显示英文 stage 名而非崩溃（`STAGE_TEXT.get(st, st)` 兜底），故本表无 drift 门，靠 review 跟手。
const STAGE_TEXT := {
	"raw": "起手",
	"resist": "抗性",
	"crit": "会心",
	"conditional_damage": "额外",
	"vulnerability": "弱点",
	"variance": "浮动",
	"scale": "缩放",
	"pincer": "夹击",
	"floor": "下限",
}

const MARKET_REASON_TEXT := {
	"insufficient_coin": "钱不足",
	"not_owned": "无余件",
	"equipped_reserve": "身上占用，无余件",
	"untradeable": "此地无人出价",
	"run_terminal": "本局已终止",
	"no_market": "无交易门路",
	"overflow": "数额过大",
	"not_in_buy_catalog": "不在货目",
	"no_illicit_venue": "此地没有隐蔽门路",
	"cannot_act": "力竭，无法出手",
	"crime_unavailable": "状态不可用",
	"bad_state": "状态不可用",
	"bad_side": "意图不可用",
}

const MARKET_SIDE_TEXT := {"buy": "买入", "sell": "卖出", "liquidate": "隐蔽出手"}

const QINGHE_TOWN_TEXT := {
	"player_name": "陈羽",
	"npc_a_he_name": "阿禾", "npc_lu_qing_name": "陆青", "npc_lin_wan_name": "林晚",
	"npc_liang_sihai_name": "梁四海", "npc_song_sao_name": "宋嫂",
	"npc_liu_yunniang_name": "柳云娘", "npc_zhao_yicheng_name": "赵驿丞",
	"npc_shen_shuoshu_name": "沈说书",
	"rival_name": "校场对手",
	"talk_a_he": "阿禾：东门来客多往市场摊位去；那里可按 E 搜刮整备。",
	"talk_lu_qing": "陆青：南边校场可按 E 向校场对手发起自愿切磋。",
	"talk_lin_wan": "林晚：药包按分量称取，逐一记在柜上。",
	"talk_liang_sihai": "梁四海：客房在楼上，楼梯就在右侧。",
	"talk_song_sao": "宋嫂：灶间正忙，先认清门路。",
	"talk_liu_yunniang": "柳云娘：楼上是裁衣作坊，沿同一处楼梯往返。",
	"talk_zhao_yicheng": "赵驿丞：驿路仍由世界行程作准。",
	"talk_shen_shuoshu": "沈说书：茶棚只说眼前见闻，不添江湖定论。",
	"role_clothing": "布庄掌柜", "role_teahouse": "东门茶棚",
	"role_storyteller": "茶棚说书人", "role_innkeeper": "客栈掌柜",
	"role_kitchen": "客栈灶间", "role_post_station": "清河驿丞",
	"role_six_doors": "六扇门差役",
	"tile_qinghe_name": "清河镇", "tile_liuxi_name": "柳溪镇 · 石佛崖", "site_street": "街巷",
	"floor_exterior": "室外", "floor_one": "一层", "floor_two": "二层",
	"location_header": "%s · %s · %s",
	"building_sihai_inn": "四海客栈", "building_yunshang_cloth": "云裳布庄",
	"building_post_station": "清河驿", "building_east_teahouse": "东门茶棚",
	"building_six_doors": "六扇门清河分署", "building_huichun_clinic": "回春药庐",
	"a_he_assault_encounter_name": "东门茶棚·阿禾遇袭",
	"a_he_assault_arena_name": "清河东门茶棚·一层",
	"enter_button": "进入", "exit_button": "回到街巷",
	"stairs_up_button": "沿楼梯上二层", "stairs_down_button": "沿楼梯下一层",
	"town_exit_west_gate": "清河西门", "town_exit_role": "车队出口",
	"town_exit_button": "组建车队前往%s",
	"notice_town_exit": "清河西门：前往%s · 脚程%d天 · 温饱%d→%d",
	"notice_town_exit_blocked": "清河西门：当前无法出行",
	"notice_board_name": "西路告示", "notice_board_button": "读告示",
	"notice_board_prompt": "告示牌：按 E 阅读西路路引",
	"notice_board_detail": "西路通往%s。行前去清河西门查看脚程与补给。",
	"notice_board_unavailable": "字迹受潮，暂看不清西路路引。",
	"docket_name": "六扇门案牍", "docket_button": "查案牍",
	"docket_prompt": "案牍柜：按 E 查阅当前缉捕与镇中热度",
	"docket_heat": "镇中热度 %d / 10000",
	"docket_unavailable": "案牍暂不可查。",
	"notice_site_transition": "门与楼梯只改变当前城镇投影；按 E 或点击通行",
	"scavenge_button": "市场搜刮", "rival_button": "与校场对手切磋", "disturb_button": "故意干扰（会激怒对手）", "talk_button": "交谈", "menu_button": "保存并回菜单",
	"resident_violent_button": "动手（会构成袭击）",
	"resident_violent_confirm": "确认袭击阿禾（再按一次）",
	"resident_violent_armed": "你正准备袭击阿禾；再按一次才会动手，移动或改做别事会取消。",
	"resident_violent_confirm_named": "确认袭击%s（再按一次）",
	"resident_violent_armed_named": "你正准备袭击%s；再按一次才会动手，移动或改做别事会取消。",
	"resident_violent_receipt_named": "袭击%s已落账：%s · 罪值 %d · 镇中热度 %d · 战报 %s",
	"shen_assault_encounter_name": "东门茶棚·沈说书遇袭",
	"a_he_tea_button": "用一份粮食换热茶",
	"notice_tea_urn": "茶瓮：按 E 换阿禾热茶",
	"tea_cart_name": "茶车",
	"notice_tea_cart": "茶车：按 E 用一份粮食换热茶（每日一次）",
	"notice_tea_cart_unavailable": "茶车：目前无法换茶，请查看粮食或明日再来",
	"notice_clinic_herbs": "药架：按 E 向林晚问药",
	"notice_cloth_rack": "衣架：按 E 随柳云娘更衣",
	"wardrobe_button": "更衣",
	"qinghe_inn_rest_button": "投宿歇脚（5 文，恢复 30 气血）",
	"qinghe_inn_rest_confirm": "确认歇脚",
	"qinghe_inn_rest_quote": "短歇：5 文 · 最多恢复 30 气血 · 不计日",
	"a_he_tea_receipt": "阿禾热茶已落账：粮食 %d→%d，温饱 %d→%d",
	"qinghe_inn_rest_receipt": "投宿歇脚已落账：钱 %d→%d，气血 %d→%d（短歇，不计日）",
	"disturb_receipt": "干扰已落账：%s · 罪值 %d · 镇中热度 %d · 战报 %s",
	"resident_violent_receipt": "袭击居民已落账：%s · 罪值 %d · 镇中热度 %d · 战报 %s",
	"hint_initial": "WASD/方向键移动 · 走近地点后按交互按钮 · 清河镇",
	"hint_idle": "WASD/方向键移动 · 靠近茶棚、六扇门与药铺查看交谈",
	"hint_notice": "WASD/方向键移动 · %s", "notice_market": "市场摊位：按 E 或点击搜刮",
	"notice_rival": "清河镇自愿切磋：按 E 或点击与校场对手切磋", "notice_talk": "靠近后按 E 或点击交谈",
	"hint_recovery_seek": "气血受伤：去药铺找林晚，靠近后按 E 或点击交谈",
	"hint_recovery_ready": "林晚：可查看伤药与恢复效果，选择一件服用",
	"hud": "气血 %d/%d · 切磋胜场 %d · %s",
	"town_recovery_title": "林晚：清河镇恢复",
	"town_recovery_none": "当前没有可用伤药",
	"town_recovery_world_route": "前往世界查看恢复与整备",
	"journal_button": "江湖册 [Tab]", "journal_title": "江湖册",
	"journal_tab_role": "角色·属性", "journal_tab_equipment": "装备",
	"journal_tab_inventory": "背包", "journal_tab_settings": "设置", "journal_tab_living": "生活",
	"journal_close": "收起",
	"journal_role_name": "陈煜 · 行者", "journal_hp": "气血 %d / %d", "journal_build": "当前套路：%s",
	"journal_stat_attack": "攻击 %d", "journal_stat_defense": "防御 %d",
	"journal_stat_speed": "身法 %d", "journal_stat_evasion": "闪避 %d",
	"journal_stat_inner": "内力 %d", "journal_stat_stamina": "体力 %d",
	"journal_record": "战绩：胜 %d · 负 %d · 连败 %d",
	"journal_auto_battle": "战斗：按预设套路自动移动、接敌、出招；战盘只回放确定性战报。",
	"journal_equipped_title": "当前装备", "journal_equipment_title": "可配行装",
	"journal_equipped_empty": "%s · 空", "journal_unequip": "卸下 %s · %s",
	"journal_equip": "配上 %s · %s%s", "journal_equipment_none": "背包中没有可装备行装",
	"journal_inventory_title": "背包", "journal_inventory_row": "%s ×%d",
	"journal_inventory_none": "背包为空", "journal_learned_count": "已参悟功法 %d 门",
	"journal_medicine_title": "可用伤药", "journal_medicine_none": "当前没有可用伤药",
	"journal_settings_title": "设置", "journal_settings_runtime": "以下设置仅对本次运行生效，不写入角色存档。",
	"journal_mute": "关闭声音", "journal_unmute": "恢复声音",
	"journal_controls": "城镇：WASD/方向键移动 · E 交互 · Tab 江湖册",
	"journal_battle_controls": "战盘：自动执行预设策略 · 玩家只查看回放、结果与因果日志",
	"journal_living_title": "清河生活",
	"journal_living_vitals": "气血 %d/%d · 温饱 %d · 钱 %d 文",
	"journal_living_gear": "衣装与行装（可配 %d 件）",
	"journal_living_food": "饮食与伤药（可用 %d 件）",
	"journal_living_tea": "阿禾热茶",
	"journal_living_rest": "四海客栈",
	"journal_living_tea_offer": "热茶 · 粮食 %d→%d · 温饱 %d→%d",
	"journal_living_rest_offer": "歇脚 · 钱 %d→%d · 气血 %d→%d",
	"journal_living_exit": "车队出行",
	"journal_living_market": "市场买卖",
	"journal_living_available": "可用",
	"journal_living_locality": "需到指定地点",
	"journal_living_unavailable": "当前不可用",
	"journal_living_action_status": "%s · %s",
	"journal_living_market_locality": "靠近室外市场摊位后可交易",
	"journal_living_market_none": "当前没有可核定的普通买卖",
	"journal_living_receipts": "最近落账",
	"journal_living_receipt_none": "暂无生活落账",
	"journal_log_none": "暂无新的搜刮回执",
	"journal_log": "行迹 · 第 %d 日 · 胜 %d / 负 %d\n最近：%s",
}

## Authored TacticalMapSpec zones shown on the battle board. These are compact
## player-facing labels; topology ids remain contract data and never leak as UI.
const BATTLE_ZONE_TEXT := {
	"unknown": "阵位",
	"player_stand": "我方阵位",
	"player_line": "我方前列",
	"player_pocket": "我方后列",
	"enemy_line": "敌方前列",
	"enemy_left": "敌方左翼",
	"enemy_right": "敌方右翼",
	"enemy_rear": "敌方后列",
	"alley_entrance": "巷口",
	"exit_front": "前方出口",
	"exit_far": "远方出口",
}

## 固定文案。**别在函数体里内联中文** —— 缺字门只扫这里。
const UI := {
	"zone_exit_prefix": "出口·",
	"zone_reinforce_prefix": "增援·",
	"basic_attack": "普攻",
	"turn": "第 %d 回合",
	"hit": "命中 %d",
	"miss": "未命中",
	"absorbed": "盾挡 %d",
	"through": "入肉 %d",
	"no_damage": "未伤",
	"death": "%s 力竭倒地",
	"shield": "%s 得护盾 %d",
	"passive": "%s 的「%s」发动（%s）",
	"status_applied": "%s 中「%s」%d 层 / %d 回合",
	"status_refreshed": "%s 的「%s」续上，%d 层 / %d 回合",
	"status_permanent": "%s 中「%s」%d 层 / 长驻",
	"status_expired": "%s 的「%s」消退",
	"status_removed": "%s 的「%s」被解除",
	"status_dot": "%s 因「%s」失血 %d（%s）",
	"stunned": "%s 被制住，本回合无法行动",
	"move": "%s 移动",
	"move_transition": "%s %s[%d,%d]→%s[%d,%d]",
	"idle": "%s 按兵不动",
	"escape_progress": "%s 脱离进度 %d/%d",
	"escape": "%s 脱出重围",
	"reinforce": "增援：%s 入场（%s）",
	"not_fired": "%s 未放：%s",
	## R10-13：这是任何胜负都可能出现的 skip 频次，只能叫行动历史，不能叫败因。
	"section_reasons": "出招记录 · 这些招为什么没放",
	"defeat_observations_title": "败局观察 · 仅记录本场",
	"section_result": "结果",
	"reason_count": "%s ×%d 次未放：%s",
	"no_skips": "全场无未放之招 —— 每回合都按槽序放出了首选。",
	"meta": "%s · 目标：%s · 种子 %d",
	"tally": "%s · %d 回合 · 我方 %d/%d 存活 · 敌方 %d/%d 存活",
	"report_error": "战报生成失败：%s",
	"report_empty": "战报为空。",
	## ---- W1 飘字短标签（色块回放用，故意比战报行文案短得多——浮空文字要一眼读完）----
	"fx_absorbed": "盾%d",
	"fx_shield": "护盾+%d",
	"fx_stun": "眩",
	"fx_dead": "倒",
	"fx_escape": "脱",
	"battle_playback": "战报回放",
	"battle_ready": "待机",
	"battle_hit": "受创",
	"battle_down": "倒地",
	"battle_hp": "气血 %d/%d",
	"battle_turn": "第 %d 回合",
	"battle_player_tag": "我方%d",
	"battle_enemy_tag": "敌方%d",
	"battle_status": "%s · %s",
	"battle_log_ready": "战报回放 · 等待开场",
	"battle_report": "战报",
	"battle_report_close": "关闭战报",
	"battle_field_header": "战盘 · 阵位投影",
	## ---- WT7a 世界屏文案（D-2 起 day 那行兼作气血条，故改名 day_vitals）----
	## **D-2**：hp 落盘后血量是整局的有限预算，必须一眼看得见。**塞进既有的「第 N 天」那一行、不新开区块**
	## ——世界屏内容早已高于可视区（S3 实测 398px / G1 后 488px vs 可视 352px），加一个 Label 就再顶掉一行。
	## %d = 天数，%d/%d = 当前气血/上限（上限来自 `player.hp_max`，**不是** stats.hp，见 GameState 的棘轮警告）。
	"day_vitals": "第 %d 天 · 气血 %d/%d",
	"satiety_vitals": " · 温饱 %d",
	## Compact fixed HUD. Detailed warnings remain inside their relevant tab; these
	## four summaries keep only values needed while choosing a route.
	"hud_day": "第%d天",
	"hud_vitals": "气血 %d/%d · 温饱 %d",
	"hud_resources": "行囊 %d · 货资 %d · 余材 %d",
	"hud_law": "身份 %s",
	"satiety_terminal": "（温饱耗尽，本局已终止）",
	## 追加在气血后面的状态提示。
	"hp_wounded": "（重伤）",
	## **D-13 改口**：旧文案是「（力竭，再战必败）」—— 那句话在当时是**诚实的**（0 血确实每场必败），
	## 但它同时在告诉玩家「不打就没事，在这儿刷是安全的」，而当时 0 血确实还能自由出行/搜刮。
	## 现在力竭 = **做不了任何消耗世界资源的动作**（出行/搜刮/作恶/迎战全部挡住，见
	## `SkeletonGameState.can_act`），文案必须说的是「动不了」，而不是「打不赢」。
	## 分两档，**因为玩家的处境真的不同，不能用同一句话糊过去**：
	##   · 行囊里还有能回血的东西 → 有出路，直说出路是什么；
	##   · 行囊里一件都没有 → **这一局到此为止**，直说是死局、直说唯一能做的是重开一局。
	## **不写模棱两可的鼓励话**（「去找点药吧」之类）：力竭且无药时玩家**寸步难行**，找不了任何东西，
	## 那种话是假的希望。本项目的纪律是诚实优先（同 D-2 当初把 0 血照实写成「力竭」而不是藏起来）。
	"hp_spent": "（力竭，无法行动 · 服药方可再行）",
	"hp_dead_end": "（力竭，无法行动 · 行囊无药，此局已成死局，只能重开一局）",
	## ---- X6（2026-07-29）：气血归零的最小可逆占位语义，力竭那一档因此从两档变四档 ----
	## **为什么必须分四档**：D-13 写下这两句时，力竭之后只有「喝药」与「重开一局」两种处境；X6 插进来
	## 一条**明码标价**的第三条路（勉强起身：付 24 点永久气血上限，换回 1 点当前气血）。若不分档，
	## 一个还能起身的玩家会读到「此局已成死局」——**那是假话，而且是会让他直接关掉游戏的那种假话**。
	## 判据 = `SkeletonGameState.can_rally`（与按钮 `disabled` 及 `rally` 的第二道闸同一个），屏不自定阈值。
	## 有药 + 还能起身：两条路都摆出来，**不替玩家排序**（同 X3「会浪费的药照样可按」那条纪律 ——
	## 缺 1 血时喝回魄丹在常态下是亏，倒地时留着药先起身也可能是对的，判断留给他）。
	"hp_spent_rally": "（力竭，无法行动 · 服药或勉强起身方可再行）",
	## 无药 + 还能起身：**不写「行囊无药」**（那是死局档的措辞，会让人以为没救了）；这一档确有出路，
	## 只是出路要付永久代价，所以只说出路是什么。「无伤药」那半句由后面的 `vitals_no_cure` 照常挂上。
	"hp_spent_rally_only": "（力竭，无法行动 · 唯有勉强起身）",
	## SE2-M4：无随身药、也不能起身，但同源 dead-end projection 已确认当前市场仍有可执行交易。
	## 这里只承诺「尚可交易筹药」，不承诺某一笔出售必然足够，也不在屏里重算价格/可达性。
	"hp_spent_market": "（力竭，无法行动 · 尚可交易筹药）",
	## ---- X3（2026-07-29）：气血那一行末尾的**伤药存量** ----
	## **为什么它非在这一行不可**：X2 的三策略分解实测，21 次死亡里 **16 次**只差「用药纪律」这一件事，
	## 而游戏此前**唯一**提到药的地方是上面那两句力竭文案 —— 也就是说它只在**已经动不了**的那一屏才开口。
	## 「还剩几瓶」必须出现在玩家**做出行决定**的那一眼里，而出行决定读的正是这一行（天数 + 气血）。
	## 服药按钮在下半段的行装区、恒在折叠线以下（D-21），够不到这个时刻。
	## **仍然是「塞进既有那一行」而不是新开一区**（同 D-2 把气血塞进天数那行的处理）：`%Box` 子节点数
	## 一个没多、上半段仍全是固定高度，故「可去之处够得到」那条性质逐位不变。
	## %d = 行囊里能回血的东西**总瓶数**（跳墓碑键与无效果消耗品，判据同 `_consume_choices`）。
	"vitals_cure": " · 伤药 %d",
	## 一瓶都没有 —— **这才是本条真正想说的那句话**，而且它在第 0 天满血时就说出来了（新游戏行囊是空的）。
	## **死局那一档不重复挂本句**：`hp_dead_end` 里已经写死了「行囊无药」，再挂一次是同一句话说两遍。
	"vitals_no_cure": " · 无伤药",
	## ---- X6：气血行末尾的**旧伤读数** = 已经永久折损掉的气血上限总量 ----
	## **它就是「主动归零在账面上亏在哪」的那个量。** 分母（`气血 1/96`）已经在变，但玩家不会记得
	## 出生上限是 120；这一格把「亏了多少」直接写出来，且**出现在他做出行决定的那一眼里**
	## （同 X3 把伤药存量挂在这一行的理由：折叠线以下的按钮够不到那个时刻）。
	## %d = `SkeletonGameState.hp_max_scar`（出生上限 − 当前上限）。**没折损过就整格不挂**
	## ——新游戏那一屏不该出现一个恒为 0 的读数（噪音，且会让人以为这是个会自己涨的东西）。
	"vitals_scar": " · 旧伤 %d",
	## ---- Y3：**预警**（「此刻被打倒会额外折多少永久上限」）----
	## **它是 Y3 那条机制改动的必要配件，不是装饰。** Y3 之后，一场败仗在「扣掉的血少于一次起身的
	## 价钱」时会折损永久上限 —— 也就是说**带着不足 `COLLAPSE_HP_MAX_COST` 点血出门**多出了一笔
	## 事前看不见的钱。X3 立的原则在这里逐字适用：**屏的职责是让玩家知道代价，而不是替他决定**
	## （所以这里只多一句话，出行按钮一颗都没有被 disabled —— 明知要落旧伤也可能该拼那一趟）。
	## 它同时填掉了 STATUS 0-X6 第 2 条记的那个缺口（「一个从没倒下过的玩家不会提前知道倒下要付什么价」），
	## 而且填的正是那一条建议的最省形状：**塞进既有那一行、零新节点**。
	## %d = `SkeletonGameState.bruise_if_knocked_out_now`（规则只有一份，屏不自己算，见 `collapse_bruise`）。
	## **恒为 0 时整句不挂**：血够厚（≥ 一次起身的价钱）或上限已在下限上，都不该出现一个恒 0 的读数。
	## **力竭那几档也不挂**（`can_act` 为假时）：那时玩家已经倒了，「再败」不是他此刻面对的问题，
	## 而那一行恰好是全屏最长的一行（546px；**分母见下**），再挂一句会把它顶出可视宽。
	## ⚠ **分母是 620px 不是 628px**（AK1 2026-08-02 实测）：628 是 `%Scroll` 的宽，而内容区 `%Box`
	## 还要再让掉 8px 给恒在的竖滚动条。本 lab 的注释与门此前一律写 628 —— 见
	## `test_world_screen._content_width`。故这一行的真余量是 **74px**，不是 82px。
	"vitals_next_defeat": " · 再败必添旧伤 %d",
	## ---- Y4：同一句预警的**主用形态** —— 把代价换算成玩家真正在数的那个单位 ----
	## **病灶（第六轮评审）**：屏上「再败必添旧伤 23」与「尚可起身 1 次」两个数各自都对，
	## 但**没有任何一处告诉玩家那 23 点会把 1 变成 0** —— 而后者才是 X6 承诺过的、
	## 他拿来做决定的那个小整数。Y4 把折损改成按整份收之后这条推理在算术上成立了
	## （分母恒在刻度上、24 点恰好一次），可是**「成立」不等于「读得出来」**：
	## 要读出来他得先知道下限是 24、单价也是 24，再做一次除法。屏不该让他做这道题。
	## %d = `SkeletonGameState.bruise_if_knocked_out_now`（点数照旧印出来，它是「旧伤 N」那一格的增量）。
	## **次数不进 %d**：`rallies_lost_if_knocked_out_now` 恒为 0 或 1（折损上界 = 一次起身的价钱，
	## 至多跨一个刻度），故写成定语「少一次起身」比再摆一个恒为 1 的数干净。
	## **只在那个次数真的是 1 时用本句**，否则退回上面那句裸的 —— 老档可能带着非刻度上限
	## （Y4 之前的 Y3 折损产的零头），那一档挂「少一次起身」是**假话**。
	"vitals_next_defeat_rally": " · 再败必添旧伤 %d（少一次起身）",
	## ---- X6：`%Rally`（勉强起身）按钮 ----
	## **明码标价是这颗按钮存在的全部理由**：自动帮玩家起身也能满足「恢复到最低可行动状态」，
	## 但那样代价就发生在他看不见的地方；写在按钮上等于每一次都要他知情同意一次。
	## 第一个 %d = `COLLAPSE_HP_MAX_COST`（这一次要折损多少），第二个 %d = `rallies_left`（含这一次还剩几次）。
	## **「尚可起身 N 次」是本层语义的可数上界**——它把「重复归零不划算」从一句设计意图变成屏上的一个小整数。
	"rally_action": "勉强起身（气血上限永久折损 %d · 尚可起身 %d 次）",
	"recovery_title": "随身恢复与整备（按下才执行）",
	"recovery_prepare": "查看行装与武学（不自动配装或改练）",
	## 折到底那一档：**按钮仍摆在那里、但 disabled**（同未解锁 build / 满血服药 / 不在 boss 格的既定处理）
	## ——玩家要知道这条路存在过、也要知道此刻为什么按不动，而不是眼看着一颗按钮凭空消失。
	"rally_floored": "起不来了（气血上限已折损到底）",
	"build_preview_apply_terminal": "本局已终止",
	## ---- D-18：死局那一屏，`%Back` 要写明按下去之后该干什么 ----
	## 常态就是 `.tscn` 里那两个字（**代码里也写一份**是为了 `_refresh` 万一被重复调用时能改回来——
	## 只在死局分支单向覆盖会留下「回不去」的隐患）。
	"back": "返回",
	## R10-11: completion is not a terminal lock. The footer names the safe
	## menu exit while every existing world action remains available.
	"back_completed": "返回菜单（存档保留 · 可另开新旅程）",
	## 死局态：`hp_dead_end` 已经告诉玩家「只能重开一局」，但**重开的入口不在这一屏** ——
	## 它在菜单的「新游戏」，而玩家得先按「返回」才看得到。这句话把那条路径说出来。
	## **为什么是文案而不是一颗「重开一局」按钮**（D-17 评议定案）：① `%Back` 在 `%Box` 之外，
	## 改它零结构 drift、零布局增长；② 入口本来就存在（返回 → 菜单 →「新游戏」），而菜单那颗按钮
	## 已经写着「覆盖旧档」—— 在世界屏新造一颗一键、无警告、直接毁档的按钮，是把 D-15 诚实记账的
	## 那条代价放大；③ 一键重开 = STATUS 顶部那张 A/B/C 表里**候选 A 的实体化**，那是用户的决策。
	"back_dead_end": "返回菜单（此局已成死局 · 去开新的一局）",
	"here": "所在：%s（%s）",
	## ---- Q-3（2026-07-31）：**「此地」一行 —— 这一格与另一格之间那条已经存在的机制关系** ----
	##
	## **病灶（阶段报告 §三「没有剧情」那一条的可做的那一半）**：七格之间**互相解释不了**。
	## 屏上今天逐格能读到的全是**这一格自己的属性**（地名/可见度/匪患/战绩/有没有东西可搜），
	## 没有任何一句话把两格连起来 —— 于是 `loot_tables` 为空的两格（乱葬岗 / 石佛崖）在屏上
	## 只显示「此地无可搜之物」，**它们是纯粹的谜**：玩家没有任何理由去，也不知道去了会得到什么。
	##
	## **本行说的每一句都是屏在运行时从真数据推出来的**（`world_screen._echo_parts`），不是登记的台词：
	## 「这一格的战利品表」= `SkeletonGameState.BATTLE_SPOILS[这一格的 encounter_tables]`，
	## 「谁搜刮掉这张表」= 遍历 `WorldGrid` 找 `loot_tables` 含它的那一格。
	## **改掉任何一侧的内容，屏上这句话当场跟着变** —— 这正是它比一张文案表强的地方。
	##
	## 第一句：站在**用血换那张表**的那一格（乱葬岗 / 石佛崖）。%s = 拿同一张表当**搜刮**表的那一格。
	## 它答的是「我为什么在这儿」：这一格搜不出东西，但打赢这里的人掉的就是隔壁那一格搜出来的那一批。
	"echo_spoils_from": "打赢这里的人，掉的是%s搜出来的那一批",
	## 第二句：反方向 —— 站在**用天数换那张表**的那一格（废弃镖局 / 破庙）。%s = 打赢也掉这张表的那一格。
	## 它答的是「今日已搜过之后还能干什么」：同一批东西还有第二个水龙头，那个收的是血不是天数。
	## **刻意不提「在这儿打赢也掉」**（那两格自己的遭遇同样掉这张表）：本行说的是**跨格**关系，
	## 同格的那半句既不指路也不需要玩家记住。
	"echo_spoils_to": "这里搜出来的，%s打赢也掉",
	## 第三句：**秘籍的出处** —— 全游戏此前**没有任何一处**告诉玩家「雷音拳谱」在哪。
	## 武学区那颗灰按钮写着「元素一击·奔雷破罡（需参悟 雷音拳谱）」，而那本谱子从哪来是一句谜语；
	## charter 那句「为了打一个 boss，愿意去**刷一个地点**、**换一套 build**」的支点就断在这一节上。
	## %d = `SkeletonGameState.BUILD_UNLOCK_SKILL` 里**真的挂了门限**的 build 数（屏不写死这个数）。
	## **「出在此地」两条通道都覆盖**：破庙是搜刮掉这张表，石佛崖是打赢掉这张表 —— 两句都真。
	"echo_manual_source": "%d 套武学要参悟的秘籍，就出在此地",
	## 整行的外壳（%s = 用 `equip_sep` 串起来的若干句）。**它排在「所在」之后、「身上」之前**：
	## 读起来是「你在哪」→「这一格是什么」→「你身上带着什么」→「可去之处」。
	"here_echo": "此地：%s",
	## ---- D-18 邻接按钮：地名（[W-1 脚程 · ]可见度 · 匪患披露[ · 战绩]）----
	## 第二格 %s = **W-1 的脚程**（见下面 `travel_days`）。第三格 %s = 可见度词（`VISIBILITY_TEXT`）。
	## 第四格 %s = 按可见度分档的匪患披露 + P2 的回顾式战绩，由 `world_screen` 用 `equip_sep` 串好：
	## `unknown` → `bandit_hidden` / `rough` → `BANDIT_BAND_TEXT` / `known`·`insight` → `bandit_exact`。
	## **分档判据全在 `SkeletonGameState`**（屏不自己定阈值）。
	## **加这几格都是纯信息**：不新增任何按钮/信号/动作，也不改遭遇率、失血、掉落、天数中的任何一个。
	##
	## **W-1 为什么把脚程排在可见度**之前**（这是位置判断，不是排版）：可见度那一格是**一道闸** ——
	## 它右边的每一格（匪患、战绩）都被它闸着（`unknown` 那一档两格一起闭嘴）。而脚程**不挂任何闸**
	## （理由见 `world_screen._travel_text`），把它排在闸的右边会让人以为它也是「探明了才知道」的东西。
	## **闸的左边只放不被闸住的事实**，于是这一串读起来是：`要付什么` → `我对那儿知道多少` → `我知道的内容`。
	"neighbor": "%s（%s · %s · %s）",
	## **W-1：按下这颗按钮要付几天**（%d = 目的地 tile 的 `travel_cost`，权威在 `world_tile_lab` 的
	## tile 内容 + `TravelResolver`「只按**进入**的 tile 累加」那条规则；**屏一次算术都不做**）。
	##
	## **为什么是「路上」而不是光秃秃一个数**：这一行别的几格说的都是「那一格**是什么**」，
	## 只有这一格说的是「**你要付什么**」。裸写「2 天」会被读成那一格的某个属性
	## （同一颗按钮上已经有「匪患 30%」这种属于目的地的数），加上「路上」两个字，
	## 主语才明确是**这一趟**。**它也是全屏第一处说出天数价钱的地方** —— 在 W-1 之前，
	## 天数只在最上面那行 `day_vitals`（`第 N 天`）里以**余额**的形式出现过，**价钱一个字都没有**。
	"travel_days": "路上 %d 天",
	"travel_budget": "温饱 %d→%d",
	"travel_terminal": "温饱 %d→%d · 抵达即断粮终局",
	"travel_unavailable": "路程后果不可核定",
	"travel_press_again": "再按一次前往",
	"travel_blocked": "不可前往：抵达即断粮；先完成此地行动",
	"intent_execute": "当前操作：%s · Enter / 点击执行",
	"intent_route_select": "当前操作：前往 %s · Enter / 点击选择",
	"intent_route_confirm": "当前操作：确认前往 %s · 再按一次执行",
	"intent_route_blocked": "当前操作：%s · 抵达即断粮，不能执行",
	"route_preview_hint": "地图预览：聚焦或指向节点查看路线；当前操作见底栏",
	"route_preview": "地图预览：%s",
	"route_selected": "已选路线：%s",
	"battle_role_error": "战斗表现来源缺少 presentation_role，已停止回放",
	"battle_provenance_rival": "来源：清河镇自愿切磋 · 仅播放 Main 已解析战报",
	"battle_provenance_disturb": "来源：清河校场故意干扰，对手已被激怒 · 仅播放 Main 已解析战报",
	"battle_provenance_generic": "来源：Main 已解析战报 · 仅播放，不重新结算",
	"battle_pause": "暂停回放",
	"battle_continue": "继续回放",
	## 可见度不足，连粗略档都给不出（**不写「安全」也不写「危险」**——不知道就说不知道，
	## 同 D-13 那句死局文案的处理：诚实优先，不给假希望也不给假警报）。
	"bandit_hidden": "匪患不明",
	## 探明之后的准数（%d = 百分比，由 `SkeletonGameState.bandit_percent` 从万分比换算，非零向上取整）。
	"bandit_exact": "匪患 %d%%",
	## ---- P2 邻接按钮的第四格：**回顾式战绩** —— 「这条路上会撞见的人，你放倒过几次」----
	##
	## **这一格与它左边那三格的区别，是本棒全部的立足点**：地名/可见度/匪患说的是**这一格是什么**
	## （静态内容 + 一条掷骰规则的复述），而这一格说的是**你干过什么** ——
	## 数来自 `record.defeated`，那是 `BattleSim.resolve` 真跑完之后由 `_outcome_deltas` ③
	## 从 `outcome.casualties.enemy` 落进存档的。**测量，不是建模**：它不预测这一格难不难打，
	## 也不换算任何胜率；屏上那个数与「玩家真的把谁打倒在地」之间没有任何一步推断。
	## 这正是 R2 那一半够不着的东西（`loadout_id → skill.element` 要 `LoadoutDef`）在**另一条路**上
	## 绕开的方式：**不问「那边会打什么」，只答「你打过谁」。**
	##
	## **三档，且两种「零」必须是两句话**（这是本格的判据，不是措辞）：
	##   · `tally_untested`（`battles_fought == 0`）——**一场没打过**。第一次路过时它就是这句，
	##     而那恰恰是最需要经验的时刻：**这条通道的诚实边界写在屏上，不藏在注释里。**
	##   · `tally_no_win`（打过仗、但这一格名册里一个都没放倒）——**打过，没赢**。
	##   · `tally_wins`（%d = 放倒过的人次总和）。
	## 把前两档印成同一句 = 屏把「你还没开始」和「你打不过这里」说成同一件事，
	## 而它们要玩家做的事完全相反（去打一次 / 换套装备再来）。
	##
	## **为什么单位是「人次」而不是「场」或「人」**：`defeated` 记的是**被打倒的敌方单位数**
	## （`casualties.enemy` 计数，不以整场胜负为门 —— 三个里干掉两个然后自己倒下，那两个照样记账）。
	## 说成「N 场」会把一场打倒三人说成三场；说成「N 人」会把同一个人打倒三次说成三个人。
	## **只有「人次」与那张表的语义逐字对齐** —— 换一个量词就要换一份数据源。
	##
	## ⚠ **它答不了「你在这一格输过几次」**：`losses`/`loss_streak` 是**整局**的计数，
	## 不按对手也不按格子记账；`defeated` 只有胜的那一侧。故本格**一个字都不提败绩** ——
	## 那半句今天在 state 里根本不存在，编出来就是屏在骗人（同 R2 那条「说不出就不说」的纪律）。
	"tally_untested": "未曾交手",
	"tally_no_win": "未逢一胜",
	"tally_wins": "曾放倒 %d 人次",
	## ---- W3 邻接按钮：**这一格两侧每回合各回多少内力** ----
	##
	## **它为什么值一格**：内力是这个战斗系统里唯一「整场有限、且两侧各有一份」的资源
	## （`QiModel.regen` 每回合按单位的 `qi_regen` 补，招式按 `qi_cost` 扣，扣不动就是战报里那行
	## 「内力不足」）。U-3 实测：把一格的 `qi_regen` 全改成 0，控制流在那一格的优势从 +67.92
	## 塌到 +25.26，而速杀 build 的失血只动了 0.23 —— **同一格内容对两套 build 的含义方向不同**，
	## 而在本棒之前，屏上关于这件事**一个字都没有**。
	##
	## **两侧分开印，不合成一个「难度」词** —— 这一条是判据不是措辞：
	##   · **你这一侧回不回**决定的是「我的招还打不打得出来」（吃内力的 build 后段哑火）；
	##   · **他那一侧回不回**决定的是「我还挨不挨得着打」（不锁场的 build 拿到的补偿）。
	## U-3 的 2×2 把这两半各自量成了一个独立的效应（只断玩家侧 = 全员变糟 / 只断敌方侧 = 只补偿
	## 会挨打的人）。**合成一个词 = 把两个自变量绑成一个**，而那正是本仓抓到过的第 2 类假门。
	##
	## ⚠ **它只报供给，不报需求，也不下任何判断。**「我这套 build 每回合烧几点」要
	## `loadout_id → LoadoutDef → SkillDef.qi_cost`，`LoadoutDef` 不在 `check_lab_boundary` 白名单
	## （放开要改 `tools/`，裁决未回）—— 与 R2 卡住的是同一堵墙。**故这一格里没有「难」「易」
	## 「推荐」「不利」任何一个字**，那正是外部评审点名禁止邻接按钮显示的东西
	## （「不显示遭遇率、难度或推荐 build」里的后两项）。玩家自己那一半的知识来自他打过的仗。
	##
	## %s / %s = 两侧各自的 `qi_flow_one` / `qi_flow_span`（由 `world_screen._qi_text` 按上下界选）。
	"qi_flow": "每回合内力 你%s 敌%s",
	## 全格上下界相同（这一格的每一场、每一个该侧单位都回一样多）。
	"qi_flow_one": "+%d",
	## 上下界不同（这一格挂着几场仗 / 几个单位，回气不一样多）。**下界在前** ——
	## 玩家要读的是「最差会是什么样」，而 `+0~6` 里那个 0 正是这一格与别处的全部差别。
	"qi_flow_span": "+%d~%d",
	"no_neighbors": "附近无路可走",
	"world_broken": "世界数据装配失败（见日志）",
	## ---- R2：「身上」一行 —— 行装带来的元素抗性/罩门，站在「可去之处」那几颗按钮**之前** ----
	## %s = 用 `equip_sep` 串起来的若干条 `exposure_ward`/`exposure_flaw`。
	## **它说的是玩家自己，不是某一格**（那半句屏说不出来，理由写在 `world_screen._refresh_exposure`）：
	## 「你此刻带着一条对雷 −100% 的罩门出门」。**只在真有非零抗性时出现**（同 S1 那条速度注脚的处理：
	## 恒在的告示会退化成背景噪音，而有条件才写得出差值形式的门）。
	"exposure": "身上：%s",
	## 一条抗性/罩门：%s = 授予它的词条中文名（Main 从 `StatusDef.display_name` 翻好下推）、
	## %s = `ELEMENT_TEXT` 查得的属性中文名、%d = 万分比换算的百分比（`SkeletonGameState.resist_percent`，
	## **带符号**：`%+d` 让正抗性也印出 `+`，两个方向一眼可辨）。
	## **正负各一句，词不同**（`抗` / `畏`）：只靠一个负号说「这是罩门」在这一格不够 ——
	## 「抗雷 −100%」很容易被读成「没有抗性」（=×1），而真相是它**增伤**。
	## 换掉那一个字，方向就不依赖读者怎么解释负号。
	## ⚠ **两句都只说内容里那个系数，不说它换算成多少伤害** —— 万分比 → 乘区那条规则
	## （`DamagePipeline` 的 fold + 夹取 + `MIN_DAMAGE`）在禁入名单上，屏一个字都不许复述。
	"exposure_ward": "%s 抗%s %+d%%",
	"exposure_flaw": "%s 畏%s %+d%%",
	## ---- CL7b 世界屏通缉面板（%s=WANTED_TIER_TEXT 查得的中文档位，%d=罪值 wanted_points，%d=悬赏 bounty）----
	"wanted": "通缉：%s · 罪值 %d · 悬赏 %d 两",
	## ---- L9a+M3 世界屏搜刮面板（物品件数 / 玩家货资总量 / 此地余材 / 状态）----
	"inventory": "行囊 %d 件 · 货资 %d 份 · 余材 %d 份 · %s",
	## **V-1b：这两句现在各带一个数，而那个数是这一屏上「天数」第一次有价钱。**
	## `scavenge_ready` 的 %d = `SkeletonGameState.scavenge_cooldown_days(current_day)`
	## （**此刻**按下去之后要隔几天才能再来），`scavenge_done` 的 %d = `scavenge_ready_day(state, tile)`
	## （这一格**第几天**可再搜）。两个数都由 `SkeletonGameState` 算，屏一次算术都不做。
	## **为什么「可搜」那一档也要印**：代价必须在**按下之前**就看得见 —— 只在冷却中才说话，
	## 玩家就只能在付过钱之后才知道价目表变了（同 X6 那颗起身按钮把折损写在按钮上的理由）。
	"scavenge_ready": "此地可搜（搜过之后须隔 %d 天）",
	"scavenge_done": "此地已搜过（第 %d 天可再搜）",
	"scavenge_none": "此地无可搜之物",
	## **D-13**：力竭时搜刮按钮 disabled 的**原因**（优先于上面三条——那三条说的是「这地方有没有东西」，
	## 这一条说的是「你搜不动」）。按钮仍摆在那里，同未解锁 build / 不在 boss 格的处理。
	"scavenge_spent": "力竭，搜刮不动",
	## 上一次搜刮所得（%s = 用 loot_sep 连接的物品名列表；空手而归走 loot_none）。**瞬态展示、不入 GameState**。
	"loot_found": "搜得：%s",
	"loot_none": "一无所获",
	"commodity_found": "货资 %d 份",
	"loot_sep": "、",
	## ---- Q-1 战报末尾的战利品行（%s = 用 `loot_sep` 连接的物品名列表）----
	## **只在真的掉了东西时才出现**：没掉就一行也不加（不印「一无所获」）。理由是这一行的语义与搜刮那侧
	## 相反 —— 搜刮是玩家**按下去**的动作，按了必须有回执（哪怕回执是空手）；战利品是打赢的**副产品**，
	## 而绝大多数世界战斗按设计根本不掉（boss/追捕/未登记的遭遇，见 `SkeletonGameState.BATTLE_SPOILS`），
	## 给它们每一场都印一句「一无所获」是把「这里没有设计」说成「你今天运气不好」。
	"spoils_found": "战利品：%s",
	## ---- L9b 世界屏行装面板（装备/卸下）----
	## 一行汇总五槽：%s = 用 equip_sep 连接的「槽名 物品名」（空槽走 equip_empty）。
	"equipped": "行装：%s",
	"equip_slot_line": "%s %s",
	"equip_empty": "空",
	"equip_sep": " · ",
	## ---- 按钮文案 ----
	## **V2：「配上」那一行不再重复槽名**（Z4 那版是「配上 老铁剑（主手）」）。
	## 理由**不是省字，是那 4 个字此刻真的重复了 23 遍**：V2 把候选按槽分组并给每组加了一行组标题
	## （`equip_group`），槽名于是**每组说一次**而不是每行说一次。满目录那一屏因此少 23×4 = 92 个汉字、
	## 多 5 行短标题 —— 这是 Z4 §六.3 点名的那个问题（「25 个按钮、每个后面挂 3~4 个数，
	## 『不替他决定』正在滑向『不帮他』」）唯一能在**不替玩家排序**的前提下做的事：**减**，不是加。
	##
	## **它同时是横向那道墙的解法**。V2 实测（穷举「身上单穿某一件」的 23 种局面）：Z4 那个格式下
	## 最长的一颗行装按钮是 **704px**，而可用宽只有 **628px** —— 也就是说**同槽换一件带词条的装备时，
	## 那颗按钮上的真话装不进一行**（4 个属性区间 + 得一条词条 + 失一条词条）。
	## 而 Godot 的 `Button` 既不吃 `\n`（实测 min size 逐位不变）、开了 `autowrap_mode` 也不把第二行算进
	## 最小高度（实测 min = (8, 20) → 第二行会被容器裁掉，比溢出更坏），故「换行」这条路是不通的。
	## 三处**减**合起来把上界压到 **590px**：① 本行去掉重复的槽名（−48px）·
	## ② 得失合成一截 `stat_perk_swapped`（−66px）· ③ 组标题把槽名收成每组一次。
	##
	## ⚠ **上面那个 628 是错的，真可用宽是 620px**（AK1 2026-08-02 实测；628 是 `%Scroll` 的宽，
	## 内容区 `%Box` 还要让 8px 给恒在的竖滚动条）。**结论不变** —— 704 撑破 620 撑得更狠，
	## 三处减之后的真上界（S1 全组合 602px）离 620 还有 18px。
	## **但那 18px 是本 lab 全部横向余量里最薄的一格，而它守的正是「失去词条 X」那一截**：
	## AK1 量了撑破之后的形状 —— 按钮不换行、不自截，是把整条滚动区顶出视口，**尾部被切**，
	## 而按本文件固定的印法（先属性、再词条）尾部就是词条那一截。详见 `test_world_screen._content_width`。
	##
	## **「卸下」刻意保留槽名**：它一个槽只有一行、从不分组，那一行的槽名是它**唯一**的位置信息。
	## 两个模板因此不对称 —— 那不是不一致，是「多对一的那一列才需要组标题」这件事的直接后果。
	"equip_action": "配上 %s",
	"unequip_action": "卸下 %s（%s）",
	## 行装区「配上」候选的**组标题**（V2）：%s = EQUIP_SLOT_TEXT 查得的中文槽名。
	## **它是 Label 不是 Button**（不可按，纯结构标签）；落在 `%EquipBox` 里，故 `%Box` 的直接子节点仍是 22
	## （D-21 那道结构 drift 门与「可去之处」坐标门都不受影响，因为行装区整段在折叠线以下）。
	## **组的集合与先后都来自 `LtInventory.EQUIP_SLOTS`**（权威在 loot_lab），屏只在 slot 变化时插一行标题
	## —— 屏不决定分组、也不决定组序，见 `SkeletonMain._equip_choices`。
	"equip_group": "%s：",
	## ---- Z4（2026-07-30）：**按下去之前就看得见这一步会把我的数字变成什么** ----
	## **病灶（Z1 §五第 3 条）**：世界屏此前只写「配上 老铁剑（主手）」，**玩家看不见「攻 +8 / 速 −1」**
	## —— 于是「装还是不装」不是一个可判断的选择，它只是一颗看起来该按的按钮。
	## Z1 量到那把剑值 1.75pp（整步落 0 血 12.75% → 11.00%），并点名三个杠杆，前两个都要动平衡；
	## 本 lab 只做得了第三个，而**第三个恰恰是前两个的前提**：数值改大了而屏上仍不显示，玩家依旧在盲拍。
	##
	## **写成「变成什么」而不是「加多少」**（`攻 24→32` 而非 `攻 +8`）：
	##   ① 一句话同时给出**基数与结果** —— 世界屏此前**任何一处都不显示玩家的攻/防/速/闪**，
	##      只报增量等于报一个没有分母的数（「+8」在 power 90 的量纲下意味着什么，玩家无从判断）；
	##   ② **换装是净差不是叠加**：主手已经挂着流风刀（攻 +14）时再配老铁剑（攻 +8），账面上是
	##      **攻 −6**。写「+8」在这一刻是**假话**，而换装恰恰是玩家最需要这个数的时刻。
	## 第一个 %s = STAT_TEXT 查得的中文属性名，%d→%d = 换之前 / 换之后。
	"stat_change": "%s %d→%d",
	## 整段预览挂在按钮文案末尾（%s = 用 equip_sep 连接的若干条 stat_change）。
	"stat_preview": " · %s",
	## **一项都不动也要明说**（同槽换同一件、或纯词条装备）：**留白会被读成「屏还没算」**，
	## 而本棒立的性质恰恰是「屏上写的 = 真装上去之后 augment 算出来的」——沉默不是那个性质的一部分。
	"stat_unchanged": " · 属性不变",
	## ---- V2（2026-07-30）：**词条那条通道说出它是什么，不再只说有几条** ----
	## **Z4 留下的是「另附词条 1」**，理由写得很清楚（名字要经 `BattleAssembler.load_libs()`，
	## 而那要给 `world_context` 加参数）。**本棒把名字补上了**，因为 W2 把那条通道的价值量出来了：
	## 13 件带词条的装备逐件与自己的「stat_mods 逐位相同、词条清空」孪生件对拍（400 seed × 两窗口），
	## 词条通道的中位值是 **−13.25pp 力竭率**，12/13 件 ≥5pp，最大 −27.25pp；
	## **而同一台探针下屏上写着的 `attack` 那一维只值 −0.75pp（+8）/ −3.25pp（+16）。**
	## 也就是说：**Z4 那一行的字数几乎全花在了小一个量级的那条通道上，而大的那条只有一个数字「1」。**
	## 「1」这个数说不出「破釜」与「避雷罡气」的区别 —— 后者在竹林道 400/400 场终局 hp 逐位相同（值 0）。
	##
	## **两个方向都要说**（`stat_perk_lost` 是这一棒补的另一半）：Z4 那个条数是 `after − before` 再
	## 夹到 ≥0，于是**卸下一件带词条的装备时它恒为 0、屏一个字都不说**。「卸下 玄铁令 · 防 12→10」
	## 看着只亏 2 点防，实际同时丢掉 `status.poyao`（W2 实测 −9.75pp / −13.75pp）——
	## 那就是 Z4 自己立的变异钉 ③「只报喜不报忧」，只不过发生在词条这条通道上。
	##
	## %s = 用 `loot_sep`（「、」）连接的若干条词条名。**名字不在本表里**：它的权威是 combat 的
	## `StatusDef.display_name`（经 `SkeletonGameState.load_status_names` 读进来，`SkeletonMain._perk_name`
	## 是唯一落点）。**本 const 表里一个 `status.*` 键都不许出现** —— 抄一份就等于内容改名之后屏上
	## 还印着旧名字，`test_battle_log` 有一道门钉住这件事。故缺字门在这一格覆盖的是「词条」「失去词条」
	## 这几个字，词条名自己的生僻字由 combat data 那侧的缺字门覆盖（同 tile/物品 display_name 的分工）。
	"stat_perk_gained": "词条 %s",
	"stat_perk_lost": "失去词条 %s",
	## **同槽换一件、两件都带词条**时用这一句（第一个 %s = 失去的，第二个 %s = 得到的）。
	## **不是把上面两句拼起来**，两个理由：
	##   ① **它与属性那几截同一个语法**（`攻 33→30` / `词条 慧眼（识破罩门）→北冥心法`）——
	##      换装本来就是「这一格从 A 变成 B」，拆成「得 B」+「失 A」两句反而要玩家自己拼回去；
	##   ② **横向**：拼起来那种写法在实测最长的那一格是 704px，超出可用宽（见 `equip_action`
	##      那段注释里的三处减）。本句比两句省 66px。
	##      ⚠ **这一行原写「超出 628px 可用宽 76px」，而那个分母是猜的**（AK1 2026-08-02 实测 620；
	##      AM1 复量确认：26 种 fixture 的 `%Box` 逐屏都是 620，竖滚动条 26/26 屏都在）
	##      ⇒ **真的超出量是 84px，不是 76px**。这是同一个错分母在本文件里的第四处，
	##      前三处（`vitals_next_defeat` / `equip_action` / `equip_speed_note`）AK1 已订正。
	## 得失**不成对**时（空槽新配上 / 卸下 / 换一件而另一件不带词条）仍走上面那两句 —— 那时确实只有一件事。
	"stat_perk_swapped": "词条 %s→%s",
	## 行囊里一件可装备的都没有、也没有一件能服用的（区别于「有但都装上了」——那时仍列得出卸下按钮）。
	"equip_none": "行囊中无可配之物",
	## ---- S1（2026-07-31）：**行装区那几个 `速 X→Y` 是这一屏唯一一个屏自己定不了价的数** ----
	##
	## **病灶**：`攻 24→32` 与 `速 14→13` 用的是同一个语法（`stat_change`），于是后者读起来像
	## 「一小格代价」。**它不是。** T-1（`567bec3`）把这件事从推测变成了实测：`speed` 在整个
	## `battle_sim.gd` **只有 `_act_order` 一个消费者**，而那个消费者只做比较 —— 于是「玩家 +1 /
	## 敌方 −1 / 把 cripple 的 −2 改成 −1」这三种毫不相干的改法**产出同一个 400 场终局 hp 指纹**，
	## `cripple` 改成 −3 的指纹**逐位等于**基线 −2。**speed 没有「幅度」这个维度，它是开关。**
	## 同一件事在 W-2 §3.1 的读数侧早就露过头：`enc.qinghe.bamboo_ambush`、起手 build、满血、
	## 400 seed 两窗口下，`speed −1` 与 `+1` 各 **400/400 场逐位无影响**，而 `speed −2` 一次性
	## **+21.70 失血 / +15.50pp 力竭**。**这两个读数是同一条按钮文案上相邻的两种可能。**
	##
	## **为什么这句话说不出「会不会失去先手」**（S1 核过，照实写在这里）：那个判断要三样东西——
	## ① 玩家装上之后的有效速度（`LtBuildAssembler.augment` 给得出，已白名单）；
	## ② 出门可能撞上谁的速度（`tile.encounter_tables` → `WorldEncounterTrigger` → `EncounterSetup`，
	##    **全都够得着**，V-2 §二当年判「没有真相源」的那条理由在这一层其实不成立）；
	## ③ **把 ①② 变成「谁先出手」的那条规则** —— `BattleSim.ACT_ORDER_TIE_RULE`
	##    （`strictly_faster_wins_initiative`：同速不算快）**没有任何公共入口把它算给外面**：
	##    `_act_order` 是私有的，`act_order_side_rank` 要一份 skeleton 造不出来的运行时 battle state，
	##    而「开局在场的是哪几个（wave==0）」「status 的 stat_mods 怎么叠进有效速度」也各是一条结算规则。
	## 自己在屏里写一遍 = 一次抄四条 combat 规则，正是 X3 `_heal_waste` / Z4 `augment` / V2 `status_names`
	## 三棒轮流杀掉的那个形状。**故本句只说屏真的知道的那部分，缺的那个公共入口写进报告，不在这里补。**
	##
	## **写成「可能……也可能……」而不是一条规则**（X5d 的教训：同一段里**声明了自己是下界**的那句活下来了，
	## 没声明边界的那句死了）：本句不声称 speed 只影响出手序，只声称**它可能改掉谁先动手** ——
	## 将来 combat 给 speed 加第二个消费者，这句话会变得不完整，但**不会变成假话**。
	##
	## **为什么是一行区级说明，不是每颗按钮后面挂一截**：S1 实测（穷举多槽在身局面，
	## 不是 V-2 那 23 种单穿）最长的一颗行装按钮是 **602px** —— 而可用宽是 **620px**
	## （AK1 2026-08-02 实测更正：S1 这一行原写 628px / 余量 26px = 2 个汉字，**分母算错了 8px**，
	## 竖滚动条恒在、内容区 `%Box` 只有 620）⇒ **真余量 18px = 1.5 个汉字**。
	## 加字在按钮上不是选项 —— 这个结论 S1 是对的，只是它比 S1 自己以为的还紧一格。
	## 而这一行落在 `%EquipBox` 顶部，整区恒在折叠线以下，**且只在这一屏真有
	## 某一步会改 speed 时才出现**（没有速度数就没有这句话，`test_world_screen` 有一道差值门钉着）。
	"equip_speed_note": "速：差 1 点可能什么都不改，也可能改掉谁先动手 —— 撞上谁才知道，屏上定不了价",
	## ---- D-4b「服药」按钮（与「配上/卸下」同住行装区，**刻意不新开一区**：世界屏内容早已高于可视区，
	## 而恢复品本来就是「随身带的行装」的一部分；新开一区要多一个标题 Label + 一次结构 drift）----
	## %s = 物品名（Main 从物品目录取 display_name，缺失退回裸 item id），
	## **%d = 行囊里还有几瓶**（X3 追加；**此前屏上完全看不到存量** —— X2 那份观察面白名单
	## `OBSERVABLE_CTX_KEYS` 把 `medicines` 记成「无 count」，记的就是这个缺口），
	## %d = 这一瓶回多少气血（`LtItemDef.consume_effects.hp`，Main 下推——屏不读物品目录、不复述内容规则）。
	"consume_action": "服用 %s ×%d（回气血 %d）",
	## **X3：这一口喝下去会白白浪费多少**（%d 序：物品名 / 存量 / 回血量 / 浪费量）。
	## 浪费量由 Main 用 `SkeletonGameState.heal_deltas` 那条**同一个夹取**算出（不在屏里另写一遍）。
	## **它出现时按钮照常可按、绝不 disabled** —— 「缺 1 血时该不该开那瓶回 30 的药」在正常局面下是亏，
	## 在「下一格 30% 匪患、身上只剩这一瓶」的局面下可能恰恰是对的。本行只负责让玩家**知道**代价，
	## 替他做决定是另一回事（也正是 X2 那条脚本的死法：它自己替自己定了「不满血就吃」）。
	"consume_waste": "服用 %s ×%d（回气血 %d · 浪费 %d）",
	## 气血已满时的按钮文案（**按钮仍在、但 disabled**，同 G1 未解锁 build 的处理：让玩家知道这条路
	## 存在、也知道此刻为什么按不动，而不是把按钮藏起来 → 免得他以为「这游戏没有恢复手段」）。
	## X3 起同样报存量：满血也该看得见自己家底有多厚（那正是「要不要出这趟门」的输入）。
	"consume_full": "服用 %s ×%d（气血已满）",
	"consume_terminal": "服用 %s ×%d（本局已终止）",
	## ADR-0012 M5-satiety：带温饱效果的物品必须把两维都说出来。hp-only 三条旧模板保留原形，
	## 避免让既有按钮与变异钉无意义 churn；satiety-only / mixed 走各自模板。
	"consume_satiety_action": "服用 %s ×%d（补温饱 %d）",
	"consume_satiety_waste": "服用 %s ×%d（补温饱 %d · 浪费 %d）",
	"consume_satiety_full": "服用 %s ×%d（温饱已满）",
	"consume_mixed_action": "服用 %s ×%d（回气血 %d · 补温饱 %d）",
	"consume_mixed_waste": "服用 %s ×%d（回气血 %d · 浪费 %d · 补温饱 %d · 浪费 %d）",
	"consume_mixed_full": "服用 %s ×%d（气血已满 · 温饱已满）",
	"consume_food_action": "食用 %s ×%d（气血 %d→%d/%d · 浪费 %d；温饱 %d→%d/%d · 浪费 %d）",
	"consume_food_full": "食用 %s ×%d（气血 %d→%d/%d · 浪费 %d；温饱 %d→%d/%d · 浪费 %d；两项已满）",
	"consume_food_terminal": "食用 %s ×%d（本局已终止）",
	"consume_food_receipt": "食用 %s ×%d · 行囊 %d→%d · 气血 %d→%d/%d · 浪费 %d · 温饱 %d→%d/%d · 浪费 %d",
	## ---- SE2-M4 单件交易（同住行装区；价格由 Main 下推，屏零算术）----
	"market_open": "交易：钱 %d",
	"market_no_access": "交易：此地没有交易门路",
	"market_terminal": "交易：本局已终止 · 钱 %d",
	"market_catalog_unavailable": "交易：货目暂不可用",
	"market_buy": "买入 %s（单价 %d）",
	"market_buy_disabled": "买入 %s（单价 %d · %s）",
	"market_sell": "卖出 %s ×%d（单价 %d）",
	"market_sell_disabled": "卖出 %s ×%d（单价 %d · %s）",
	"market_liquidate": "隐蔽出手 %s（得 %d · 罪值+%d · 热度+%d）",
	"market_liquidate_disabled": "隐蔽出手 %s（得 %d · 罪值+%d · 热度+%d · %s）",
	"market_liquidate_unavailable": "隐蔽出手 %s（后果不可核定 · %s）",
	"market_receipt": "%s %s ×%d · 单价 %d · 钱 %d→%d",
	"market_liquidation_receipt": "隐蔽出手 %s · 钱 %d→%d · 罪值 %d · 热度 %d",
	## ---- S3 世界屏「武学」区（战前 build 选择）----
	## %s = BUILD_NAME 查得的中文 build 名。
	"build": "武学：%s",
	"build_action": "改练 %s",
	"build_view": "查看 %s",
	## 正在练的那一套：按钮仍在（可点，是幂等退化），但标出来免得玩家分不清哪套生效。
	"build_current": "%s（在练）",
	## ---- G1 世界屏「参悟」区 + 未解锁 build 的门限提示 ----
	## 未解锁那套的按钮文案（**按钮仍在、但 disabled**，同「强敌」按钮的处理：让玩家知道这套武学存在、
	## 也知道要去找哪本秘籍，而不是藏起来——这正是「为了打 boss 去刷一个地点」的动机来源）。
	## 第一个 %s = BUILD_NAME 查得的中文 build 名；第二个 %s = 教它的秘籍名（Main 反查物品目录得来，
	## 目录缺失时退回裸 `skill.*` id）。
	"build_locked": "%s（需参悟 %s）",
	## ---- R10-08 full-screen build fact preview ----
	"build_preview_title": "武学预览：%s",
	"build_preview_note": "只列内容事实；不推演战斗结果。",
	"build_preview_close": "关闭",
	"build_preview_apply": "改练此套",
	"build_preview_apply_current": "正在修习",
	"build_preview_apply_locked": "需先参悟 %s",
	"build_preview_apply_invalid": "预览数据不可用",
	"build_preview_invalid": "预览数据不完整，无法展示或改练。",
	"build_preview_none": "无",
	"build_preview_separator": "、",
	"build_preview_unknown": "未知（%s）",
	"build_preview_strengths": "长处\n%s",
	"build_preview_costs": "代价\n%s",
	"build_preview_elements": "属性证据\n%s\n名称不作属性证据。",
	"build_preview_qi": "内力\n%s\n不推算可放几次。",
	"build_preview_stance": "方针：%s",
	"build_preview_slot": "第%d招：%s · %s · 距离 %d · 威力 %d · 目标 %s · 条件 %s · 效果 %s",
	"build_preview_passive": "被动：%s · 效果 %s",
	"build_preview_passive_int_param": "被动：%s · 触发参数 %d · 效果 %s",
	"build_preview_passive_status_param": "被动：%s · 指定状态条件 · 效果 %s",
	"build_preview_effect_status": "%s（%d 层 · 持续 %d · 概率 %d/10000）",
	"build_preview_effect_shield": "%s %d",
	"build_preview_slot_cost": "第%d招：冷却 %d",
	"build_preview_passive_budget": "被动：每战 %d 次",
	"build_preview_element_declared": "声明属性：%s",
	"build_preview_element_nonneutral": "非无属属性：%s",
	"build_preview_element_slot": "第%d招：%s",
	"build_preview_qi_slot": "第%d招：内力 %d",
	## ---- Y1「武学」那一行末尾的秘籍出处（`build` 之后接的一截） ----
	##
	## **病灶**：上一条那句「（需参悟 雷音拳谱）」写了**要什么**，而全游戏没有任何一处说**它在哪** ——
	## Q-3 的 `echo_manual_source` 只在玩家已经站在破庙/石佛崖上时才开口，而清河镇离那儿最近 4 天。
	## charter 那句「为了打一个 boss，愿意**去刷一个地点**、找一条线索、换一套 build」的第一个动词
	## 因此在屏上是空的：玩家知道要换 build、知道要一本书，**不知道往哪走**。
	##
	## **三格各担一件可查证的事，缺一格这句话就变味**：
	##   · **地名** —— 那张掉表拿得到的格子里最近的一个（`SkeletonMain._manual_trail`，两条通道都算：
	##     搜刮掉的与打赢掉的）。**它不是攻略**：不印路线、不印先走哪一格，只印出处。
	##   · **路上 N 天** —— 复用 `travel_days` 那同一句话（邻接按钮上印的就是它），故屏上「一步的价钱」
	##     与「整趟的价钱」是同一个词汇、同一套单位。
	##   · **那儿的收获里 N%** —— **真概率**（一次掉落里有几成是他还缺的那几本，Main 从掉表权重算，
	##     且分子随他已学的功法缩小：今天 30%，学掉一本变 18%）。**这一格是「不许说成保证」的落点**：
	##     没有它，前两格读起来就是「去破庙拿书」；有了它，读起来是「要去那儿反复弄」——
	##     charter 那个动词是**刷**，这一格就是那个字。
	## **`%%` 要写两个**（本表整体走 `%` 格式化）。
	"build_trail": " · 秘籍线索：%s（%s · %d%%）",
	## 同一行的另一档：**那几本里有 N 本已经躺在行囊里，只差按一下「参悟」**（0 天，故它优先于出处那一档）。
	## **为什么这一档非有不可**：没有它，一个刚搜到雷音拳谱却还没参悟的玩家读到的是「秘籍出在破庙」——
	## 一句真话，却把他支使着再走一趟他不必走的路。而「参悟」区在折叠线以下，他滚不到。
	"build_trail_in_bag": " · 那几本秘籍，行囊里已有 %d 本待参悟",
	## 「参悟」区一行汇总：%d = 已习得功法门数。
	"learn_status": "参悟：已习得 %d 门",
	## 按钮文案（%s = 秘籍名，Main 从物品目录取 display_name，缺失退回裸 item id）。
	"learn_action": "参悟 %s",
	## 行囊里一本没参悟过的秘籍都没有（已参悟的不再出按钮——再学一次是 ledger 的幂等退化 = 假按钮）。
	"learn_none": "行囊中无待参悟的秘籍",
	## ---- S3 世界屏「强敌」区（boss 入口）----
	## %s = WORLD_ENCOUNTER_NAME 查得的 boss 名；boss_elsewhere 的第二个 %s = 它所在 tile 的 display_name。
	"boss_here": "强敌：%s · 就在此地",
	"boss_elsewhere": "强敌：%s · 在 %s",
	"boss_action": "主线目标 · 挑战 %s",
	"boss_action_confirm": "确认主线决战 · 再按一次挑战 %s",
	"rival_here": "镇中对手：%s · 曾胜 %d 次",
	"rival_local_only": " · 请回到镇内，步行前往校场切磋",
	"rival_name": "校场对手",
	"rival_action": "自愿切磋 %s",
	"rival_action_confirm": "确认切磋 · 再按一次迎战 %s",
	"intent_rival_confirm": "当前操作：确认切磋 %s · 再按一次开战",
	"boss_prepare": "战前整备 · 武学 %s · 配装 %d/%d · 行囊可配 %d · %s",
	"boss_prepare_unverified": "战前整备信息不可核定",
	"boss_prepare_scavenge_ready": "此地尚可搜",
	"boss_prepare_scavenge_done": "此地暂不可再搜",
	"boss_prepare_scavenge_none": "此地无可搜之物",
	"boss_prepare_scavenge_blocked": "当前无法整备",
	"intent_boss_confirm": "当前操作：确认挑战 %s · 再按一次开战",
	"travel_destination_unknown": "此地",
	"travel_arrived": "已抵达 %s",
	"battle_role_menu": "演武遭遇 · %s",
	"battle_role_world": "途中遭遇 · %s",
	"battle_role_rival": "清河镇自愿切磋 · %s",
	"battle_role_disturb": "清河校场干扰后，对手已被激怒 · %s",
	"battle_role_resident_violence": "东门茶棚袭击，居民已被激怒 · %s",
	"battle_role_pursuit": "官差追捕 · %s",
	"battle_role_main": "主线决战 · %s",
	"battle_role_fixture": "验证战斗 · %s",
	"battle_role_unknown": "遭遇类型未标注 · %s",
	## ---- AP1「强敌」行的末一格：**你把那一场里的人放倒过几人次** ----
	##
	## **它补的是阶段报告 §〇 第 3 条那句「打赢之后什么都不会发生」的后半句** —— 而那句话在**状态**
	## 那一侧今天已经不成立了（`record.defeated["npc.qinghe.boss_jingang"]` 从 D-2 起就在落账，
	## `test_beating_the_boss_is_recorded_in_state` 拿真战斗钉着）。**不成立的是「屏上看得见」那一半**：
	## 打赢之前与打赢之后，全屏逐字相同。本行就是那条缺掉的线，**它一位状态都不加**。
	##
	## `%d` = `SkeletonMain._boss_offer` 求好的和（屏一次算术都不做，同 `tally_wins` 的分工）。
	##
	## **量词与 `tally_wins` 逐字相同，而那不是抄措辞是抄数据源**：两处读的是同一张
	## `record.defeated`、同一个「被放倒的敌方**单位**数」口径。说成「N 场」会把一场放倒三人说成三场；
	## 说成「N 人」会把同一个人放倒三次说成三个人。今天 boss 那一场敌方只有一个单位，
	## 故这个数事实上就是「你放倒过他几次」；内容将来给他配随从，这句话不用改一个字仍然是真的。
	##
	## ⚠ **它只在 ≥1 时出现，而这是判据不是省字**：`record` 里没有「你挑战过 boss 几次」这一位
	## （败绩只有 `losses`/`loss_streak` 两个**整局**计数），故 0 分不出「还没去过」与「去了打不过」——
	## 而这两种零要玩家做的事完全相反。P2 那一格靠 `battles_fought` 把两种零撬开成
	## `tally_untested`/`tally_no_win` 两句话；**本行撬不开，故它闭嘴，不编第三句。**
	##
	## ⚠ **AP1 这条历史模板本身一个字都不许暗示「通关」/「结局」**：它只回答发生过几次。
	## R10-10 后来的清河切片结论在下面独立成行；两份文案不得互相吞并。
	"boss_cleared": " · 曾放倒 %d 人次",
	## ---- R10-10：清河切片的明确完成投影（与上面的可重复历史分开）----
	## `%s` = `WORLD_ENCOUNTER_NAME` 里的单一 boss 显示名。这里刻意不收次数：第一次与第九次放倒
	## 显示逐字相同；次数仍只由 `boss_cleared` 报告。它不是奖励、结局、禁用挑战或下一旅程 CTA。
	"slice_completed": "清河切片完成 · 已放倒%s",
	## ---- Q-4「强敌身上」一行 —— 那个 boss 单位自己挂着的词条对各属性是几 ----
	##
	## **病灶**：`chen_yu.oneshot`（元素一击·奔雷破罡）之所以打得动金刚尊者，机制来源就是他自己挂着
	## `status.qinghe.jingang_bufang`（`resists.thunder = −10000`）—— 而**此前全游戏没有任何一处**
	## 让玩家知道这件事。charter 那句「为了打一个 boss，愿意去刷一个地点、找一条线索、**换一套 build**」
	## 缺的正是「换成哪一套、凭什么」这一节：Q-3 补上了「秘籍在哪」，本行补上「为什么是那本」。
	##
	## %s = 用 `equip_sep` 串起来的若干条 `exposure_ward`/`exposure_flaw` **（与「身上」那一行同一批模板、
	## 同一个 `SkeletonGameState.resist_percent`）** + 末尾那半句诚实边界。
	## **主语必须与「身上」那一行分得开**：两行的正文（词条名 + 抗/畏 + 百分数）是同一段代码产的，
	## 只有这个前缀说得出「这是谁身上的」。`身上：` vs `强敌身上：` 一眼可辨，且不重复 boss 的名字
	## ——上一行 `boss_here` 刚说过它。
	"boss_exposure": "强敌身上：%s",
	## **诚实边界，且它印在屏上而不是只写在注释里**（%s = 用 `loot_sep` 连起来的属性中文名）。
	##
	## 屏知道的是「他挂着一条对雷 −100% 的词条」——**一条可查的静态内容事实**；
	## 屏**不知道**「你这一套打不打得出雷」：那要 `loadout_id → LoadoutDef → SkillDef.element`，
	## 而 `LoadoutDef` 不在 `check_lab_boundary` 的 skeleton→combat 白名单里（R2 撞的正是这堵墙，裁决未回）。
	## **不印这半句，上一句就会被读成「换套 build 就能赢」** —— 而那是一次建模，屏没有真值可对：
	## 「畏雷 −100% 换算成多少伤害」是 `DamagePipeline` 的话（禁入名单），「这一场打得赢吗」要跑一遍战斗
	## （ADR-0005 #9 红线）。**故它与那个数同生共死**，有一道门钉着「那一行只要出现，本句必须跟着出现」。
	"boss_exposure_blind": "你这一套打不打得出%s，此处不知",
}

const BATTLE_ROLE_UI_KEY := {
	"menu_drill": "battle_role_menu",
	"ambient_encounter": "battle_role_world",
	"qinghe_rival": "battle_role_rival",
	"qinghe_disturb": "battle_role_disturb",
	"qinghe_resident_violence": "battle_role_resident_violence",
	"pursuit": "battle_role_pursuit",
	"main_goal": "battle_role_main",
	"synthetic_fixture": "battle_role_fixture",
}

## 每行文本前缀。**用 ASCII 空格，不是全角空格** —— ADR-0006：汉字 12px = 拉丁 6px ×2，
## 故 2 个 ASCII 空格恰好 = 1 个汉字宽，4 个 = 2 个汉字宽，一样落在 CJK 网格上。
## 别照字面改成全角空格「　」：那会让缩进立刻翻倍（旧注释写的是全角，与代码不符，
## 而因为对齐效果碰巧正确，这个矛盾一直没被发现——G4 反射扫非 ASCII 常量时才暴露）。
const INDENT_DETAIL := "  "
const INDENT_SKIP := "    "


## 缺字门（test_font_coverage）的扫描入口：**本类全部中文文案的唯一出处**。
## 新增文案必须进上面的 const 表，否则绕过缺字门（CLAUDE.md 已立规矩）。
static func all_display_text() -> Array[String]:
	var out: Array[String] = []
	for d in [REASON_TEXT, RESULT_TEXT, OBJECTIVE_TEXT, TRIGGER_TEXT, DMG_TYPE_TEXT, STAGE_TEXT, VISIBILITY_TEXT, BANDIT_BAND_TEXT, WANTED_TIER_TEXT, EQUIP_SLOT_TEXT, STAT_TEXT, ELEMENT_TEXT, STANCE_TEXT, TARGET_RULE_TEXT, EFFECT_TYPE_TEXT, CONDITION_KIND_TEXT, BUILD_NAME, WORLD_ENCOUNTER_NAME, DEFEAT_OBSERVATION_TEXT, MARKET_REASON_TEXT, MARKET_SIDE_TEXT, QINGHE_TOWN_TEXT, BATTLE_ZONE_TEXT, UI]:
		for k in (d as Dictionary):
			out.append(String((d as Dictionary)[k]))
	return out


## R10-13：已验收 observation DTO → 固定 panel 的纯文本行（第一行标题，随后 1–3 条观察）。
##
## - loss 以外永远沉默；合法空数组同样沉默，不编“再变强”之类兜底。
## - UI 只校验 DTO 形状/闭集，不解析 evidence_refs、不重数事件、不按 priority 重排。
## - 任一坏行都原子拒绝，绝不显示半个 panel，也绝不把 raw code/ref 退回给玩家。
## - 输入只读；返回全是新 String，不改 report/DTO。
static func render_defeat_observations(result: String, observations: Variant) -> Array[String]:
	var out: Array[String] = []
	if result != "lose":
		return out
	if observations == null:
		return _defeat_feedback_fail("projection rejected the report")
	if not observations is Array:
		return _defeat_feedback_fail("observations must be an array")
	var rows: Array = observations
	if rows.is_empty():
		return out
	if rows.size() > CbtDefeatAnalysis.MAX_HINTS:
		return _defeat_feedback_fail("observation cap exceeded")

	var seen_codes: Dictionary = {}
	out.append(String(UI["defeat_observations_title"]))
	for row_index in range(rows.size()):
		if not rows[row_index] is Dictionary:
			return _defeat_feedback_fail("observation row must be a dictionary")
		var row: Dictionary = rows[row_index]
		if row.size() != 3 or not row.has("code") or not row.has("priority") \
				or not row.has("evidence_refs"):
			return _defeat_feedback_fail("observation row keys are incompatible")
		if typeof(row["code"]) != TYPE_STRING or String(row["code"]).is_empty():
			return _defeat_feedback_fail("observation code must be a nonempty string")
		var code: String = row["code"]
		if not DEFEAT_OBSERVATION_TEXT.has(code):
			return _defeat_feedback_fail("observation code is unknown")
		if seen_codes.has(code):
			return _defeat_feedback_fail("observation codes must be unique")
		if typeof(row["priority"]) != TYPE_INT \
				or int(row["priority"]) != int(CbtDefeatAnalysis.PRIORITIES[code]):
			return _defeat_feedback_fail("observation priority is incompatible")
		if not row["evidence_refs"] is Array:
			return _defeat_feedback_fail("evidence_refs must be an array")
		var refs: Array = row["evidence_refs"]
		if refs.is_empty() or refs.size() > CbtDefeatAnalysis.MAX_REFS_PER_HINT:
			return _defeat_feedback_fail("evidence_refs size is incompatible")
		var seen_refs: Dictionary = {}
		for ref in refs:
			if typeof(ref) != TYPE_STRING or String(ref).is_empty() \
					or not String(ref).begins_with("/events/"):
				return _defeat_feedback_fail("evidence_ref is incompatible")
			if seen_refs.has(String(ref)):
				return _defeat_feedback_fail("evidence_refs must be unique")
			seen_refs[String(ref)] = true
		seen_codes[code] = true
		out.append(String(DEFEAT_OBSERVATION_TEXT[code]))
	return out


static func _defeat_feedback_fail(message: String) -> Array[String]:
	push_error("SkeletonBattleLog.render_defeat_observations: %s" % message)
	return []


## report(BattleReport dict) + setup + libs(BattleAssembler.load_libs 的返回) + arena(可 null) → 文本行。
## libs 只用来查 display_name（skills/statuses/mindlaws），不参与任何结算。
##
## **`spoils`（Q-1，可选）= 这一场的战利品**，已由 Main 翻成中文名（`SkeletonMain._loot_names`）。
## **本函数不查目录、不认识 `item.*`**：它是渲染器，翻译在 Main 那一侧做（同「屏一次算术都不做」的分工）。
## 空数组 = 不加那一行，故**既有全部调用点逐位不变**（缺省参数）。
static func render_lines(report: Dictionary, setup: EncounterSetup, libs: Dictionary,
		arena: TacticalMapSpec = null, spoils: Array = []) -> Array[Dictionary]:
	var out: Array[Dictionary] = []
	if report.is_empty():
		out.append(_line(KIND_RESULT, String(UI["report_empty"])))
		return out
	if report.has("error"):
		out.append(_line(KIND_RESULT, String(UI["report_error"]) % [String(report["error"])]))
		return out

	var names := _name_maps(setup, libs)
	var player_ids := _player_ids(setup)
	out.append_array(_header(report, setup, arena))
	out.append_array(_body(report, names, player_ids))
	out.append_array(_reasons(report, names, player_ids))
	if not spoils.is_empty():
		var shown: PackedStringArray = []
		for n in spoils:
			shown.append(String(n))
		out.append(_line(KIND_RESULT, String(UI["spoils_found"]) % [
			String(UI["loot_sep"]).join(shown)]))
	return out


## 行 → bbcode（表现层；kind→色）。RichTextLabel 消费。
static func to_bbcode(lines: Array[Dictionary]) -> String:
	var parts: PackedStringArray = []
	for l in lines:
		var color: String = String(KIND_COLOR.get(l["kind"], ""))
		var text: String = _escape(String(l["text"]))
		parts.append(text if color.is_empty() else "[color=%s]%s[/color]" % [color, text])
	return "\n".join(parts)


## kind → 色。**在 #4d4d4d 的默认底色上挑的**（换底色须重挑）：细节/未放行要压得住主行动，
## 但**不能压到读不出** —— rule_fire「这招为什么没放」正是本屏的核心价值，把它做成最难读的一档是反的。
## 首版取过 skip=#6f6f6f，实测截图上与底色几乎糊在一起，遂提亮并给它一个暖调以区别于中性灰的 detail。
const KIND_COLOR := {
	KIND_HEADER: "#f0e6c8",
	KIND_META: "#9a9a9a",
	KIND_SECTION: "#d8c49c",
	KIND_TURN: "#d8c49c",
	KIND_ACTION: "",
	KIND_DETAIL: "#adadad",
	KIND_SKIP: "#a8977a",
	KIND_RESULT: "#f0e6c8",
}


# ---------- 头 ----------

static func _header(report: Dictionary, setup: EncounterSetup, arena: TacticalMapSpec) -> Array[Dictionary]:
	var out: Array[Dictionary] = []
	out.append(_line(KIND_HEADER, _label(setup.display_name, setup.id)))
	var arena_name: String = _label(arena.display_name, String(report.get("topology_id", ""))) if arena != null else String(report.get("topology_id", ""))
	out.append(_line(KIND_META, String(UI["meta"]) % [
		arena_name,
		String(OBJECTIVE_TEXT.get(setup.objective, setup.objective)),
		int(report.get("seed", 0)),
	]))
	var s: Dictionary = report.get("summary", {})
	var surv: Dictionary = s.get("survivors", {})
	var cas: Dictionary = s.get("casualties", {})
	var p_alive: int = int(surv.get("player", 0))
	var e_alive: int = int(surv.get("enemy", 0))
	out.append(_line(KIND_RESULT, String(UI["tally"]) % [
		String(RESULT_TEXT.get(report.get("result", ""), String(report.get("result", "")))),
		int(report.get("turns", 0)),
		p_alive, p_alive + int(cas.get("player", 0)),
		e_alive, e_alive + int(cas.get("enemy", 0)),
	]))
	return out


# ---------- 事件流 ----------

## **为什么要 pending 缓冲**：结算顺位是 `S2 on_hit_taken → … → S8 hit 事件`（BattleSim.RESOLVE_STAGES），
## 故受击方被动的 passive/shield/status 事件在**事件流里排在它所反应的那次命中之前**。照流水顺序直渲，
## 「铁布衫发动 → 得护盾 40」会挂到**上一条**行动下面，读者必然读错归属。
## 所以：把 on_hit_taken 的反应行扣住，等它那条命中行出来后再缩进补在其下。
## 未命中不需要处理 —— roll > hit_bp 时直接 EV_MISS + return，on_hit_taken 压根不触发（battle_sim L403）。
static func _body(report: Dictionary, names: Dictionary, player_ids: Dictionary) -> Array[Dictionary]:
	var out: Array[Dictionary] = []
	var events: Array = report.get("events", [])
	var pending: Array[Dictionary] = []   # 扣住的 on_hit_taken 反应行
	var i := 0
	while i < events.size():
		var e: Dictionary = events[i]
		match String(e["type"]):
			"turn_start":
				out.append_array(pending)   # 兜底：正常流程必被命中行取走，这里防事件流意外时丢行
				pending.clear()
				out.append(_line(KIND_TURN, String(UI["turn"]) % [int(e["turn"])]))
			"decision":
				out.append_array(_decision_skips(e, names, player_ids))
			"hit":
				# hit 之后必跟 damage（battle_sim L433→437），合成一行：谁·招·目标·命中·伤害。
				var dmg: Dictionary = events[i + 1] if i + 1 < events.size() and String((events[i + 1] as Dictionary)["type"]) == "damage" else {}
				out.append(_line(KIND_ACTION, _hit_text(e, dmg, names)))
				out.append_array(pending)   # 受击方的被动反应归到这一击名下
				pending.clear()
				if not dmg.is_empty():
					i += 1  # damage 已并入本行
			"miss":
				out.append(_line(KIND_ACTION, "%s · %s → %s · %s" % [
					_n(names, "units", e["actor"]), _skill_name(names, e["skill"]),
					_n(names, "units", e["target"]), String(UI["miss"]),
				]))
			"death":
				out.append(_line(KIND_ACTION, String(UI["death"]) % [_n(names, "units", e["actor"])]))
			"shield":
				_emit(out, pending, _line(KIND_DETAIL, INDENT_DETAIL + String(UI["shield"]) % [
					_n(names, "units", e["actor"]), int(e["amount"])]))
			"passive":
				var line := _line(KIND_DETAIL, INDENT_DETAIL + String(UI["passive"]) % [
					_n(names, "units", e["actor"]),
					_n(names, "mindlaws", e["passive"]),
					String(TRIGGER_TEXT.get(e.get("event", ""), String(e.get("event", "")))),
				])
				# 受击反应要等它那条命中行；其余触发器（开战/击杀/血危…）本来就排在其因果之后，直接出。
				if String(e.get("event", "")) == "on_hit_taken":
					pending.append(line)
				else:
					out.append(line)
			"status_applied":
				_emit(out, pending, _line(KIND_DETAIL, INDENT_DETAIL + _status_applied_text(e, names)))
			"status_expired":
				out.append(_line(KIND_DETAIL, INDENT_DETAIL + String(UI["status_expired"]) % [
					_n(names, "units", e["actor"]), _n(names, "statuses", e["status"])]))
			"status_removed":
				_emit(out, pending, _line(KIND_DETAIL, INDENT_DETAIL + String(UI["status_removed"]) % [
					_n(names, "units", e["actor"]), _n(names, "statuses", e["status"])]))
			"status_dot":
				out.append(_line(KIND_DETAIL, INDENT_DETAIL + String(UI["status_dot"]) % [
					_n(names, "units", e["actor"]), _n(names, "statuses", e["status"]), int(e["amount"]),
					String(DMG_TYPE_TEXT.get(e.get("damage_type", ""), String(e.get("damage_type", "")))),
				]))
			"stunned":
				out.append(_line(KIND_ACTION, String(UI["stunned"]) % [_n(names, "units", e["actor"])]))
			"move":
				var from_cell: Array = e.get("from_cell", [0, 0])
				var to_cell: Array = e.get("to_cell", [0, 0])
				out.append(_line(KIND_ACTION, String(UI["move_transition"]) % [
					_n(names, "units", e["actor"]), String(BATTLE_ZONE_TEXT.get(String(e.get("from_zone", "")), BATTLE_ZONE_TEXT["unknown"])),
					int(from_cell[0]), int(from_cell[1]),
					String(BATTLE_ZONE_TEXT.get(String(e.get("to_zone", "")), BATTLE_ZONE_TEXT["unknown"])), int(to_cell[0]), int(to_cell[1])]))
			"idle":
				out.append(_line(KIND_ACTION, String(UI["idle"]) % [_n(names, "units", e["actor"])]))
			"escape_progress":
				out.append(_line(KIND_DETAIL, INDENT_DETAIL + String(UI["escape_progress"]) % [
					_n(names, "units", e["actor"]), int(e["progress"]), int(e["threshold"])]))
			"escape":
				out.append(_line(KIND_ACTION, String(UI["escape"]) % [_n(names, "units", e["actor"])]))
			"reinforce":
				out.append(_line(KIND_ACTION, String(UI["reinforce"]) % [
					_n(names, "units", e["actor"]), String(e.get("zone", ""))]))
			"result":
				out.append(_line(KIND_SECTION, String(UI["section_result"])))
				out.append(_line(KIND_RESULT, String(RESULT_TEXT.get(e["result"], String(e["result"])))))
			# status_tick（每回合的时长递减）与 reaction_charge_spent（被动预算扣账）刻意不渲染：
			# 前者每回合刷屏、信息已含在 status_applied/expired 里；后者由 passive 行蕴含。
		i += 1
	out.append_array(pending)   # 收尾兜底（正常流程走不到）
	return out


## 一行的去处：正扣着 on_hit_taken 反应时，护盾/状态是那次反应的产物 → 一起扣住；否则直接出。
static func _emit(out: Array[Dictionary], pending: Array[Dictionary], line: Dictionary) -> void:
	if pending.is_empty():
		out.append(line)
	else:
		pending.append(line)


## 「命中 26 · 盾挡 4 · 入肉 22」。**主数字取 `amount`（= pre_shield，这一击打出多少）而非 `to_hp`**：
## to_hp 是过盾伤害，盾全吃下时它是 0 → 会渲染成「命中 0」，读起来像没打中，其实是打了 26 全被挡。
## 入肉取 `hp_loss`（真扣的血）而非 to_hp —— 两者只在击杀溢伤时不同（DP2 §12）。
static func _hit_text(hit: Dictionary, dmg: Dictionary, names: Dictionary) -> String:
	var parts: PackedStringArray = ["%s · %s → %s" % [
		_n(names, "units", hit["actor"]), _skill_name(names, hit["skill"]),
		_n(names, "units", hit["target"]),
	]]
	if dmg.is_empty():
		return " · ".join(parts)
	parts.append(String(UI["hit"]) % [int(dmg.get("amount", 0))])
	var absorbed: int = int(dmg.get("absorbed", 0))
	if absorbed > 0:
		parts.append(String(UI["absorbed"]) % [absorbed])
		var hp_loss: int = int(dmg.get("hp_loss", 0))
		parts.append(String(UI["through"]) % [hp_loss] if hp_loss > 0 else String(UI["no_damage"]))
	return " · ".join(parts)


static func _status_applied_text(e: Dictionary, names: Dictionary) -> String:
	var who: String = _n(names, "units", e["actor"])
	var what: String = _n(names, "statuses", e["status"])
	var stacks: int = int(e.get("stacks", 1))
	var dur: int = int(e.get("duration", 1))
	if dur < 0:
		return String(UI["status_permanent"]) % [who, what, stacks]
	if bool(e.get("merged", false)):
		return String(UI["status_refreshed"]) % [who, what, stacks, dur]
	return String(UI["status_applied"]) % [who, what, stacks, dur]


# ---------- rule_fire：这招为什么没放 ----------

## 只渲染**玩家侧**的未放行：战报是给玩家看的，敌方的槽扫描细节会让行数翻倍且不可操作。
static func _decision_skips(e: Dictionary, names: Dictionary, player_ids: Dictionary) -> Array[Dictionary]:
	var out: Array[Dictionary] = []
	if not player_ids.has(String(e["actor"])):
		return out
	for t in (e.get("rule_fire", []) as Array):
		var row: Dictionary = t
		if String(row.get("outcome", "")) != "skipped":
			continue
		out.append(_line(KIND_SKIP, INDENT_SKIP + String(UI["not_fired"]) % [
			_skill_name(names, row.get("skill_id", "")),
			String(REASON_TEXT.get(row.get("reason", ""), String(row.get("reason", "")))),
		]))
	return out


## 归因小结：把玩家整场的未放行按 (招, 原因) 计数，取前 TOP_REASONS 条。
## 这就是 SPEC 体验验收「每场败仗战报能自动指出 1-3 个可调整原因」的载体。
static func _reasons(report: Dictionary, names: Dictionary, player_ids: Dictionary) -> Array[Dictionary]:
	var tally: Dictionary = {}
	for e in (report.get("events", []) as Array):
		var ev: Dictionary = e
		if String(ev["type"]) != "decision" or not player_ids.has(String(ev["actor"])):
			continue
		for t in (ev.get("rule_fire", []) as Array):
			var row: Dictionary = t
			if String(row.get("outcome", "")) != "skipped":
				continue
			var key := "%s|%s" % [String(row.get("skill_id", "")), String(row.get("reason", ""))]
			tally[key] = int(tally.get(key, 0)) + 1

	var out: Array[Dictionary] = []
	out.append(_line(KIND_SECTION, String(UI["section_reasons"])))
	if tally.is_empty():
		out.append(_line(KIND_DETAIL, String(UI["no_skips"])))
		return out

	# **两级排序键都写在比较器里**：主键 = 次数降序，末级 = key 升序（`tally` 的 key 唯一 → 严格全序，
	# 与 `sort_custom` 是否稳定无关）。同一份 report 必得同一序，且不依赖 Dictionary 的遍历序。
	#
	# **U-2（2026-07-30）改掉的是一句假注释**：旧写法先 `keys.sort()` 预排一趟名、再 `sort_custom`
	# 只按次数排一趟，而注释写着「排序键含计数与 **key 本身** → 全确定性」——**比较器里只有次数**，
	# 「同数按名升序」整句押在「`sort_custom` 稳定」上。而它只在 n ≤ 16 碰巧稳定
	# （`INTROSORT_THRESHOLD`；实测 Godot v4.6.2.stable：n = 17 起两趟法给出名的**恰好逆序**、
	# n ≥ 33 起是任意交错。逐 n 扫描读数见 `reports/u2_the_cut_that_trusted_an_algorithm.md`）。
	#
	# **为什么这不是内部细节**：`TOP_REASONS` 截断发生在排序**之后** → 一旦键数跨过 16，
	# 截出来的三条就可能是并列组里**错的那一头**，而那三条正是 SPEC 体验验收句里玩家该看的
	# 「1-3 个可调整原因」。今天真实战报最多 6 键（U-2 实测 4680 场，两种写法逐位同解）→
	# **本次改动在全部可达输入上零行为变化**；改的是「规则不再押在排序算法的性质上」。
	var keys: Array = tally.keys()
	keys.sort_custom(func(a, b):
		var ca: int = int(tally[a])
		var cb: int = int(tally[b])
		if ca != cb:
			return ca > cb                  # 主键：次数降序
		return String(a) < String(b))       # 末级键：key 升序（唯一 → 严格全序）
	for i in range(min(TOP_REASONS, keys.size())):
		var parts: PackedStringArray = String(keys[i]).split("|")
		out.append(_line(KIND_DETAIL, String(UI["reason_count"]) % [
			_skill_name(names, parts[0]), int(tally[keys[i]]),
			String(REASON_TEXT.get(parts[1], parts[1])),
		]))
	return out


# ---------- 名字表 ----------

static func _name_maps(setup: EncounterSetup, libs: Dictionary) -> Dictionary:
	var units: Dictionary = {}
	if setup != null:
		for u in setup.units:
			var ch: Dictionary = (u as Dictionary).get("character", {})
			units[String((u as Dictionary)["id"])] = _label(String(ch.get("display_name", "")), String((u as Dictionary)["id"]))
	return {
		"units": units,
		"skills": _defs_to_names(libs.get("skills", {})),
		"statuses": _defs_to_names(libs.get("statuses", {})),
		"mindlaws": _defs_to_names(libs.get("mindlaws", {})),
	}


static func _defs_to_names(defs: Dictionary) -> Dictionary:
	var out: Dictionary = {}
	for id in defs:
		out[String(id)] = _label(String(defs[id].display_name), String(id))
	return out


static func _player_ids(setup: EncounterSetup) -> Dictionary:
	var out: Dictionary = {}
	if setup == null:
		return out
	for u in setup.units:
		if String((u as Dictionary)["side"]) == "player":
			out[String((u as Dictionary)["id"])] = true
	return out


## display_name 缺失时**退回裸 ID 而非报错**：战报是表现层，宁可难看也不能让一场打完的仗看不成。
## 裸 ID 在界面上一眼可见（`skill.blade.xxx` 混在中文里很扎眼）→ 缺名字这件事不会被藏住。
static func _label(display_name: String, fallback_id: String) -> String:
	return display_name if not display_name.is_empty() else fallback_id


static func _n(names: Dictionary, domain: String, id: Variant) -> String:
	return String((names[domain] as Dictionary).get(String(id), String(id)))


static func _skill_name(names: Dictionary, skill_id: Variant) -> String:
	var sid := String(skill_id)
	if sid == "basic_attack" or sid.is_empty():
		return String(UI["basic_attack"])
	return _n(names, "skills", sid)


static func _line(kind: String, text: String) -> Dictionary:
	return {"kind": kind, "text": text}


## bbcode 转义：内容里的 `[` 会被 RichTextLabel 当标签吃掉（display_name 现在没有方括号，
## 但战报要能显示任意内容，不该由内容决定渲染器崩不崩）。
static func _escape(s: String) -> String:
	return s.replace("[", "[lb]")
