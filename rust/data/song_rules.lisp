;; Northern Song Dynasty Commonsense, Living-Society & Wuxia Tactical Rule Pack (Lisp S-Expr DSL)
;; Compiled AOT by `tools/compile_song_lisp_rules.py` with compile-time contradiction checking
;; into zero-overhead `const` Rust bitmask rules (`~0.45 ns/tuple`, 0.00% OOD hard violations).

;; --- Hygiene Macros ---
(defmacro exposed-rain ()
  (and (env? RAIN_OR_STORM) (not (sp? OVERHEAD_SHELTER)) (not (gm? RAIN_CLOAK))))

(defmacro quiet-scholar-hall ()
  (and (sp? ENCLOSED_INDOOR) (sp? SCHOLAR_QUIET_NORM)))

(defmacro market-hours ()
  (and (env? DAYTIME_OPEN) (sp? MARKET_STALL)))

;; --- Layer 1: Hard Axioms (w = +inf, 0.00% OOD violations enforced before any ML/utility score) ---
(hard H01_NO_SLEEP_IN_RAIN 1
  (and (act? SLEEP_REST) (exposed-rain))
  ("seek_inn_or_teashed" "equip_bamboo_douli_cloak"))

(hard H02_BANQUET_NEEDS_SEAT_AND_TABLE 1
  (and (act? BANQUET_MEAL) (not (sp? SEAT_AND_TABLE)))
  ("move_to_winehouse_table" "switch_to_handheld_ration"))

(hard H03_NO_DRAWN_BLADE_AT_LECTURE 1
  (and (act? WEAPON_DRAWN) (quiet-scholar-hall) (not (env? COMBAT_ALERT)))
  ("sheathe_weapon_on_entry" "step_outside_courtyard"))

(hard H04_NO_STEALTH_IN_BRIGHT_PLAZA 1
  (and (act? STEALTH_AMBUSH) (sp? OPEN_PLAZA) (env? DAYTIME_OPEN) (not (sp? BAMBOO_COVER)))
  ("retreat_to_bamboo_cover" "wait_until_dusk_curfew"))

(hard H05_NO_WATER_CROSSING_IN_HEAVY_PLATE 1
  (and (act? FORD_STREAM) (gm? HEAVY_SHANWEN_ARMOR) (not (sp? BRIDGE_OR_BOAT)))
  ("route_via_hongqiao_bridge" "board_ferry_sampan"))

;; --- Layer 2: Weighted Soft Clauses (milli-logits; compiled to branchless bitmask AOT Rust) ---
(soft S01_TEASHED_REFUGE_IN_RAIN +1850
  (and (sp? WAYSIDE_TEASHED) (sp? OVERHEAD_SHELTER) (env? RAIN_OR_STORM)))

(soft S02_SLEEPWEAR_OUTDOORS_PENALTY -5200
  (and (gm? SLEEP_TUNIC) (not (sp? ENCLOSED_INDOOR))))

(soft S03_COLD_EXPOSED_UNINSULATED -3100
  (and (env? WINTER_COLD) (not (sp? ENCLOSED_INDOOR)) (not (gm? INSULATED_FUR))))

(soft S04_SCHOLAR_ROBE_IN_ACADEMY +1250
  (and (gm? SCHOLAR_SILK) (quiet-scholar-hall)))

(soft S05_NOISY_BRAWL_IN_TEMPLE -4100
  (and (act? LOUD_BRAWL) (sp? TEMPLE_SANCTUM)))

(soft S06_ARMORED_CONSTABLE_NIGHT_PATROL +1350
  (and (gm? SIX_DOORS_UNIFORM) (env? NIGHT_CURFEW) (sp? IMPERIAL_ROAD)))

(soft S07_WOUNDED_WITHDRAW_TO_HEAL +2400
  (and (act? HEAL_ELIXIR) (env? ACTOR_WOUNDED) (not (sp? OPEN_PLAZA))))

(soft S08_BAMBOO_AMBUSH_ADVANTAGE +1650
  (and (act? STEALTH_AMBUSH) (sp? BAMBOO_COVER) (not (env? DAYTIME_OPEN))))

(soft S09_MARKET_MERCHANT_HAWKING +1100
  (and (act? TRADE_BARTER) (market-hours) (not (env? RAIN_OR_STORM))))

(soft S10_HANDHELD_RATION_ON_ROAD +900
  (and (act? TRAVEL_RATION) (sp? IMPERIAL_ROAD) (not (env? RAIN_OR_STORM))))

(soft S11_MOUNTED_GALLOP_ON_POSTROAD +1450
  (and (act? HORSE_GALLOP) (sp? IMPERIAL_ROAD) (not (sp? ENCLOSED_INDOOR))))

(soft S12_MOUNTED_GALLOP_INDOORS_PENALTY -4800
  (and (act? HORSE_GALLOP) (sp? ENCLOSED_INDOOR)))

(soft S13_DUSK_LANTERN_COURTYARD_LEISURE +1050
  (and (act? TEA_CONVERSE) (sp? WAYSIDE_TEASHED) (env? DUSK_LANTERNS)))

(soft S14_HEAVY_ARMOR_FATIGUE_SPRINT -1950
  (and (act? LIGHTFOOT_QINGGONG) (gm? HEAVY_SHANWEN_ARMOR) (env? ACTOR_FATIGUED)))
