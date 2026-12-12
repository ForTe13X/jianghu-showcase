# Northern Song Culinary & Gastronomy Simulation Study — Historical Knowledge, Physics Pipeline & Full Supply Chain

> **Scope**: Primary-source culinary research & systems blueprint for `jianghu_sim::gastronomy`, `jianghu_sim::life_sim`, `tools/bake_m39_culinary_assets_blender.py`, and the `庖厨 · 珍馐` workbench in `character_ui.rs`.
> **Historical Era**: Northern Song (`北宋元丰五年`, 1082 CE) — universally recognized by historians as the **formative golden age of Chinese culinary civilization**, restaurant culture, night markets, takeout delivery (`外卖食盒`), tea art (`点茶`), and printed cookbooks.

---

## 1. Primary Historical Sources & Authentic Northern Song Culinary Culture

1. **《东京梦华录》(Meng Yuanlao, 1147)** — Eyewitness chronicle of Bianjing (Kaifeng):
   - **72 *Zhengdian* (`七十二正店`)** grand winehouses (`樊楼 / 任店 / 潘楼`) licensed to brew their own `酒曲` liquor and host multi-storey banquets, surrounded by hundreds of *Jiaodian* (`脚店`) taverns, *Fencha* (`分茶`) specialty dining houses, *Mianshi* (`面食店`) noodle shops, and **all-night `州桥夜市` (Zhouqiao Night Market)** open until the 3rd watch (`三更`) and resuming at the 5th watch (`五更晓市`)!
   - **Invented Urban Takeout (`食盒外卖`)**: Waiters (`跑堂 / 闲汉`) carried lacquered multi-tier `食盒` (food boxes) and `温盘` (hot-water warming platters) straight from winehouse kitchens to scholars' residences and guild halls.
   - **Mutton Supremacy + Freshwater Mastery**: Northern Song nobility prized `羊肉` (mutton — `羊头签`, `炙羊肉`, `羊肉汤饼`, `羊羔酒`), while Jiangnan & Bian River cuisines elevated `青鲤` (carp), `河蟹` (river crab), `春笋` (bamboo shoots), and `脍` (razor-thin raw fish sashimi).
2. **《山家清供》(Lin Hong, Song Dynasty)** — Literati gastronomy & poetic seasonal dishes:
   - **`蟹酿橙` (Crab-Stuffed Golden Orange)**: Hollowing ripe Dongting mandarin orange, filling with fresh river-crab meat, crab roe, aged yellow wine, vinegar, and salt, capping with the orange lid, and steaming in a bamboo steamer (`隔水竹蒸`) so citrus essential oils perfume the sweet crab!
   - **`拨霞供` (Snow-Mist Rabbit/Mutton Hotpot)**: Thinly sliced tender meat dipped in boiling spiced wine-sauce copper pot (`双耳铜锅`), turning rosy pink like evening clouds parting in snow.
   - **`梅花汤饼` (Plum-Blossom Broth Dumplings)**: Flour kneaded with fragrant sandalwood/plum water, stamped into five-petal plum blossoms, simmered in clear chicken broth.
3. **《吴氏中馈录》(Madame Wu, Song Dynasty)** — Domestic Song culinary preservation & snacks:
   - **`糖脆梅`** (crisp sugar-glazed plums), **`洗手蟹`** (spiced orange-zest marinated crab), **`肉酥`**, and authentic Song fermentation/pickling techniques (`糟醉 / 腌渍 / 风干`).
4. **《北山酒经》(Zhu Gong, 1117)** — Definitive Northern Song brewing treatise:
   - Documented wheat-and-herb **`酒曲` (Qu starter)** preparation, staged rice mashing (`酴米`), fermentation temperature curves, and cellar aging in sealed clay jars (`泥封酒坛`) yielding `眉寿黄酒`, `羊羔美酒`, `桂花冬酿`, `竹叶青`, and `流霞琼浆`.
5. **《大观茶论》(Emperor Huizong / Zhao Ji, 1107) & 《梦粱录》** — Song Tea Ceremony & Herbal Coolers:
   - **Northern Song did NOT steep loose leaves in teapots** — they ground pressed `龙团凤饼` tea cakes into emerald jade powder (`茶末`), placed it in pre-warmed black **Hare's-Fur *Jian Ware* (`建盏兔毫碗`)**, and whisked it through **Seven Pours (`七汤点茶`)** with a split bamboo whisk (`茶筅`) until dense snowy micro-foam (`乳花咬盏`) held painted foam calligraphy (**`茶百戏`**)!
   - **Herbal Coolers & Ice-Cellar Drinks (`香饮子 / 冰雪冷元子`)**: Winter river ice harvested into straw-insulated underground **`冰窖` (Ice Cellars)** supplied summer night-market stalls selling `冰雪冷元子` (iced sweet rice balls), `梅子雪泡汤` (iced smoked-plum sherbet), and Emperor Renzong's #1 ranked `紫苏熟水` (Perilla leaf infusion)!

---

## 2. The 36-Creation Song Gastronomy Catalog (`6` Complete Categories)

| Category (`类别`) | Count | Authentic Northern Song Creations |
|---|---:|---|
| **1. 珍馐名菜 (Signature Dishes)** | 8 | `蟹酿橙`, `东坡焖肉`, `宋嫂鱼羹`, `汴京炙羊肉`, `清蒸汴河鲤`, `拨霞供·铜锅涮肉`, `金齑玉脍`, `莲房鱼包` |
| **2. 面食汤饼 (Noodles & Staples)** | 6 | `羊肉汤饼`, `水晶脍饺`, `武大炊饼`, `胡麻烧饼`, `笋蕨菜羹饭`, `蟹黄索面` |
| **3. 市井小食 (Street Snacks)** | 6 | `灌浆馒头`, `旋煎羊白肠`, `油酥千层饼`, `糖炒板栗`, `五香卤鹅`, `梅花汤饼` |
| **4. 茶果细点 (Song Desserts)** | 6 | `荷花酥`, `桂花糖蒸酥酪`, `荔枝膏`, `蜜饯金橘`, `糖脆梅`, `艾草青团` |
| **5. 名酿美酒 (Fine Liquors)** | 5 | `眉寿黄酒`, `羊羔美酒`, `桂花冬酿`, `竹叶青酿`, `樊楼流霞琼浆` |
| **6. 点茶香饮 (Tea & Beverages)** | 5 | `建盏七汤点茶`, `紫苏熟水`, `冰雪冷元子`, `温润杏仁酪`, `梅子雪泡汤` |

---

## 3. Dedicated 5-Stage Culinary Physics & Chemistry Pipeline

Every cooked dish, brewed wine, or whisked tea is evaluated deterministically by `jianghu_sim::gastronomy::cook_dish_pipeline`:

1. **Stage 1 — `选材` (Ingredient Terroir, Freshness & Preservation)**:
   - `24` real Song ingredients (`汴河青鲤`, `阳澄河蟹`, `洞庭蜜柑`, `塞外绵羊`, `五花猪肉`, `太湖粳米`, `关中麦粉`, `西湖春笋`, `建溪团茶`, `紫苏嫩叶`, `北山酒曲`, `冰窖冬冰`, `淮南精盐`, `西域胡椒`, `江南桂花`, `青梅`, `巴旦杏仁`, `鲜牛乳`, `太湖莲藕`, `黑芝麻`, `板栗`, `肥鹅`, `陈年米醋`, `老姜葱蒜`).
   - Freshness decays over ticks unless stored via **`冰窖冰藏` (Ice Cellar)**, **`腌渍` (Salt Brine)**, **`糟醉` (Wine Lees)**, or **`风干` (Air-Cured)**.
2. **Stage 2 — `刀工` (Knife-Work Precision)**:
   - `片脍` (translucent sashimi slice), `细丝` (julienne), `方斩` (Dongpo square cut), `酿空` (hollowing oranges/lotus pods intact), `揉面擀酥` (18-layer pastry lamination), `碾末过罗` (fine tea grinding).
3. **Stage 3 — `腌酿` (Marinade, Dough Fermentation & Qu-Starter)**:
   - Salt osmotic balance, yellow-wine de-fishiness (`去腥提鲜`), yeast/sourdough proofing for `炊饼`/`馒头`, multi-day `酒曲` saccharification for liquors.
4. **Stage 4 — `火候` (Thermal Chemistry & Cooking Method)**:
   - `文火慢炖` (low collagen→gelatin breakdown for `东坡焖肉`), `武火猛炒` (wok-hei Maillard caramelization), `隔水竹蒸` (gentle volatile-oil infusion for `蟹酿橙`), `果木炭炙` (wood-smoke Maillard crust for `炙羊肉`), `七汤点茶` (water temperature `蟹眼→鱼眼` + whisk emulsion), `冰窖冷镇` (chilled crystallization for `冰雪冷元子`), `泥封陈酿` (ester maturation for `眉寿黄酒`).
5. **Stage 5 — `盛器` (Authentic Song Porcelain & Lacquer Vessel Pairing)**:
   - Matching dish to authentic Song vessel (`汝窑天青盘`, `建盏兔毫碗`, `定窑白瓷`, `龙泉青瓷`, `双耳铜锅`, `朱漆攒盒`, `青花酒樽`, `冰鉴铜桶`) boosts the `器` aesthetic axis and social/mood buffs!
- **Output**: 5-Axis **`色 · 香 · 味 · 形 · 器`** (`0..100` each) + **Five-Flavor Pentagon (`酸·苦·甘·辛·咸`)** + **Grade (`凡品 / 精品 / 珍馐 / 绝味 / 神品`)** + **Real Gameplay & NPC Buffs** (Satiety, Hydration, Warmth/Cooling, Martial Qi/Qinggong/Elemental Synergy, Social Charm).

---

## 4. End-to-End Culinary Supply Chain & Societal Activities

```text
[Primary Production]
  Grain Farm / River Fishery & Crab Traps / Sheep & Pig Pasture / Tea Terrace & Orchard /
  Winter Ice Cellar (冰窖) / Huai Saltworks & Silk-Road Spice Caravan / Qu Malt House (酒曲坊)
        │
        ▼ (Canal Grain Barges · Trading Coaches · Porters · Ice Sleds)
[Dawn Wholesale Market — 五更晓市]
        │  (Real copper-conserving procurement orders driven by shop stock deficits!)
        ▼
[Production Kitchens & Artisans]
  清河酒楼·樊楼灶房 (Head Chef) │ 建盏茶坊 (Tea Master) │ 糖酪茶果铺 (Confectioner) │
  北山酒坊 (Master Brewer) │ 州桥夜市小食摊 (Night-Market Hawkers)
        │
        ▼ (Walk-up Dining · Queueing · 朱漆食盒 Takeout Runners · Guild Banquets)
[6 Live Societal Culinary Activities Across the 12 Song Shichen]
  1. 卯时 · 晓市炊饼早膳 (Dawn street breakfast queues: 武大炊饼, 羊肉汤饼, 杏仁酪)
  2. 巳时 · 建盏斗茶雅会 (Scholar Tea-Whisking Competition: 建盏七汤点茶 + 荷花酥)
  3. 午时 · 酒楼正店午宴 (Midday banquet dining: 蟹酿橙, 东坡焖肉, 宋嫂鱼羹)
  4. 午未时 · 朱漆食盒外卖 (Takeout runners carrying warm lacquer food-boxes across Hongqiao)
  5. 申时 · 北山酒坊开坛 (Brewery tasting & cask delivery: 眉寿黄酒, 流霞琼浆)
  6. 酉戌时 · 州桥夜市烟火 (Lantern-lit night market: 灌浆馒头, 旋煎羊白肠, 冰雪冷元子)
```

Every single copper coin (`文`) and every single ingredient/dish strictly obeys **zero-ex-nihilo conservation**: a patron can only eat `东坡焖肉` or `冰雪冷元子` if the kitchen actually cooked/chilled it from real upstream agricultural/fishery/ice/spice supply!
