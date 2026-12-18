# M106 — Outer Wave 4–5B Bespoke Boss Encounters & Secret Underground Crypts Audit (外域十城首领战与暗窟审计)

- **Verdict (总验结论)**: **PASS** | **Cities Covered**: `10/10` (`R22–R31`, Waves 4–5B) | **StateHash**: `f77b1a37d49192c6`
- **Boss Encounters (专属首领)**: `10/10` passed | `26` total phases | Min Arena Radius: `12.80 m` (`>= 10.00 m`) | Skilled vs Novice Mean Win Rate: **`100.0%` vs `3.3%`**
- **Secret Underground Crypts (地下暗窟)**: `10/10` passed | `37` BFS-connected subterranean rooms | `77` destructible physics props | Min Depth: `8.80 m` (`>= 6.00 m`) | Min Doorway Separation: `47.36 m` (`>= 3.00 m`)
- **Anti-Tautology Negative Controls (反同义反复负控)**: **ALL PASS (6/6)** (Zero-Weakness=true, Cramped-Arena=true, Doorway-Overlap=true, Missing-Shortcut=true, Unbeatable-Curve=true, Novice-Trivialized=true)

## 1. Per-City Bespoke Boss & Secret Crypt Matrix (`R22–R31`)

| Region | Wave | Bespoke Boss (EN / ZH) | Phases | Counters | Arena R | Skilled / Novice | Secret Crypt (Trigger) | Depth | Rooms | Props | Door Sep | Status |
|---|:---:|---|:---:|---|---:|:---:|---|---:|:---:|:---:|---:|:---:|
| R22 `HengshanYuelu` | W4 | Crimson Zhurong Sword-Dean · Duanmu Chi (祝融焚剑山长 · 端木赤) | 3 | Deflect, JumpVault, SeeThrough | 14.00 m | 100.0% / 0.0% | Zhurong Ember-Stele Secret Crypt (`BellResonance`) | 11.50 m | 4/4 | 8 | 49.06 m | **PASS** |
| R23 `JianmenPass` | W4 | Iron-Plank Halberd Warden · Yan Tieguan (铁栈断崖戟将 · 严铁关) | 3 | Mikiri, Deflect, JumpVault | 14.50 m | 100.0% / 0.0% | Golden-Ox Cliff Arsenal Catacomb (`MechanismLever`) | 13.20 m | 4/4 | 8 | 54.62 m | **PASS** |
| R24 `BaidiThreeGorges` | W4 | Qutang Chain-Breaker · Gongsun Lang (瞿塘锁江悍将 · 公孙浪) | 3 | JumpVault, SeeThrough, Deflect | 15.00 m | 100.0% / 8.3% | Submerged Eight-Trigram Gorge Crypt (`PressurePlate`) | 14.80 m | 4/4 | 8 | 47.76 m | **PASS** |
| R25 `JingdezhenKiln` | W5 | Dragon-Kiln Glaze-Fiend · Tao Qingbai (龙窑影青釉煞 · 陶青白) | 2 | Deflect, SeeThrough | 13.50 m | 100.0% / 0.0% | Sunken Qingbai Celadon Kiln-Vault (`OpticalMirror`) | 9.60 m | 3/3 | 7 | 48.28 m | **PASS** |
| R26 `WuchangYellowCrane` | W5 | Yellow Crane Cloud-Flute Sovereign · Cui Lingxiao (黄鹤云笛剑尊 · 崔凌霄) | 3 | SeeThrough, Mikiri, Deflect | 14.00 m | 100.0% / 16.7% | Chu Bronze-Bell Riverbed Sanctum (`BellResonance`) | 12.40 m | 4/4 | 8 | 49.24 m | **PASS** |
| R27 `LushanWhiteDeer` | W5 | Five-Elders Ink-Brush Hermit · Bai Luyuan (五老峰墨笔剑隐 · 白鹿渊) | 2 | Deflect, Mikiri | 13.00 m | 100.0% / 0.0% | White Deer Grotto Sutra-Spring Cavern (`OpticalMirror`) | 10.80 m | 3/3 | 7 | 50.14 m | **PASS** |
| R28 `BianheCanalLock` | W5 | Grand Sluice Iron-Winch Overseer · Cao Zhahe (汴河复闸铁枭 · 曹闸河) | 2 | Mikiri, JumpVault | 13.50 m | 100.0% / 0.0% | Bianhe Under-Sluice Contraband Vault (`MechanismLever`) | 8.80 m | 4/4 | 8 | 52.00 m | **PASS** |
| R29 `CangzhouSaltGranary` | W5 | Bohai Iron-Lion Salt-Lord · Shi Canghai (沧州铁狮盐枭 · 石沧海) | 3 | SeeThrough, Deflect, JumpVault | 14.50 m | 100.0% / 0.0% | Cast-Iron Lion Subterranean Salt-Cistern (`PressurePlate`) | 10.40 m | 4/4 | 8 | 53.03 m | **PASS** |
| R30 `LuzhouTeaPost` | W5 | Tea-Horse Ghost-Courier · Ma Qianli (茶马夺命急使 · 马千里) | 2 | Mikiri, SeeThrough | 12.80 m | 100.0% / 8.3% | Huainan Post-Road Courier Catacomb (`MechanismLever`) | 9.20 m | 3/3 | 7 | 47.36 m | **PASS** |
| R31 `ZigongSaltWell` | W5 | Deep-Bore Fire-Well Sovereign · Zhuo Yanlong (卓筒火井尊主 · 卓炎龙) | 3 | JumpVault, Deflect, Mikiri | 15.50 m | 100.0% / 0.0% | Zhuotong Deep-Bore Brine & Methane Cavern (`OpticalMirror`) | 18.00 m | 4/4 | 8 | 49.06 m | **PASS** |

## 2. Anti-Tautology Negative Controls Verification

1. **Control (a) Boss Counter & Arena Gate**: Zero-weakness boss rejected = `true`; Cramped `4.50 m < 6.00 m` arena rejected = `true`.
2. **Control (b) Crypt Doorway & Shortcut Gate**: Doorway-overlapping (`0.80 m < 2.00 m`) crypt rejected = `true`; Missing exit shortcut rejected = `true`.
3. **Control (c) Difficulty-Curve Gate**: Trivially unbeatable boss rejected = `true`; Novice-trivialized boss rejected = `true`.
