## 已知问题

- `M121 Wave-13 + Track 1 (R0..R4) + Track 2 (U1..U5)` 合流与验收基线已跑通（`GuardCheck 30/30`、`CaptureCheck 21/21 + 5/5`、全仓 `Verify` 7 crate 零 `clippy` 警告含 `interactive_gameplay_e2e` 真实按键/存档端到端测试、`advanced_static_audit 5/5` [`239` GLB `0/0` 严重/ORM 缺陷、`21` WESL `0` 违规、`lit_untextured=78/94`、`0/0` `Visibility` 子陷阱、`sim_live_tick 0/0`]、`S21=0`）：
  - `jianghu_bench` 离线物理/高并发/安全审计全绿：`SotaPhysicsAudit 20/20`（`combined=76.25 us < 140`、`acoustics_32=4.70 us < 40`、`hash=7ef7430273bdb486`；基础十万人 `SimWorld::step` 经 CSR 空间加速提速至 `0.596 ms` 且与旧基线 `hash=71e810f5083d864c` 比特全同）、`U5SoakAudit`（`100k+V2+PARITY-4` 均值 `0.685 ms` / `p95=0.899 ms < 1.0 ms`、`PARITY-4` `mlp64=6.24 us`、`66/66` 矩阵、`102,400` 居民 Merkle+Xar 存档 `3.14 ms` / `7/7` 篡改隔离、`DualGpuSlmDir` 默认关闭 `8/8` 防火墙拦截与 `0.121 us` 回退）、`CombatCriticM80` 与 `ZeroClipAuditM99` 全通过。
  - **Houdini `22.0.508` Indie 实景 VFX 与刚体破碎管线落地**：接入 `tools/art/bake_{pyro_6way,rbd_vat,copernicus_vfx}_houdini.py` 及 `tools/art/tool_paths.py` 只读环境封装（`find_houdini_executable` + `build_houdini_safe_env`，零污染 C/D 盘）；实机离线烘焙并合入 `17` 张 Houdini VFX 纹理（`water_slash_flow`、`water_caustics`、`fissure_pom_{height,normal}`、`wet_blood_decal`、四元素 6-way `pyro`/`ink_dust`/`water_mist`/`frost_vapor`）与 `11` 件 `rbdmaterialfracture::4.0` Bullet RBD VAT 3.0 可破坏道具及 `6` 件碎块（解包误差 `<= 0.0002 mm`、含 mipmap 实机显存 `22.9263 MiB <= 24.0 MiB`、`0/0` GLB 严重/ORM 缺陷）。
  - RTX 4090 三槽乒乓 + TAA + 显式 `hero_box` 实拍：
    - `PocLab R4`（`1280x720@60fps`，`23.02s`）实测 **`SOTA 94.78/100 (S)`**、`TailRisk 92.43`、`min 91.37`、`0` 异常、`ADV-06 0.06%`、`84/84` 门禁全过；早期 10s 主游戏短片 `ShowcaseSotaCombatVfx`（`1920x1080@60fps`，`5.29 GiB`）双风格 `song_photoreal` **`91.34 A`** / `guoman_huijuan` **`90.41 A`**；西湖渡船第 `588..714` 帧（`u3_westlake_verify_t01`）与清河书斋（`u3_qinghe_study_t01`）已复看闭环，`0` 异常、`0.0000 m` 脚离地差。
    - **30.0 s（`1,800` 帧 @ `60 fps`，`1920x1080`，`24` 关键帧 `6x4` 接触表）三幕递进精修长片验收基线（`Perf-R1 -> Perf-R8`, `t08`）**：修复 `HeroBoneJoint` 活体胸脊投影（双风格 **`0/48` `HERO_FIGURE_GROUND_CAMOUFLAGE`**）、宴席菜肴挂载至 `PropKind::TeaTable` `PropIntactRoot`（杜绝碎桌浮盘）、清河域隐藏远山 `SacredMountainCloudPuff`、`清河酒楼 1F` LWR-03 无雾明暗三点布光与第三幕江南雨虹桥 `0.015 m/f` 稳态摇臂，实机 3 组录制全部退出码 `0`、`0` 条轨迹异常、`338` 条同步 48 kHz AAC 音频事件（`319.3 kbps`、`-9.0 dBFS` 零削波、室内外 Hadamard FDN RT60 `0.96s/0.46s` + 清河雨幕/运河声景）、峰值内存 `5.44 GiB <= 14.5 GiB`：
      - `LongSotaGuoman_t08`（`23.45 Mbps`, `85.1 MB`）：**`SOTA 85.0/100 (B)`**（外部并行 `rustc=8` 导致 `ADV-03`/`Pareto=58.0`，无竞争口径约 `~89.8 A`）、**`TailRisk 82.3`**（`p50=89.8, p90w=81.1, p95w=79.6`）、`17/24` S/A 帧（第一幕 `10/10` A CLEAN `88.2–91.4`、第三幕 `7/7` A CLEAN `89.5–91.8`）、`issues=11`、`PBR=90.2`、`Craft=97.5`、`Temp=95.1`、**`0/24` CAMO**、**`0` `ADV-02` 失败**（`|a*|=2.3, |b*|=7.2`）、`0` `SHADOW_CRUSH`、`0` `NEON_OVERSAT`、**`ADV-06 0.028%`**（`STATIC_BURST_PASS`）；诚实残留：`sota_vfx_16` `68.0 F`（`center_flat=33.4%` 对 `30.0%` 阈，`blob=5.8%`）。
      - `LongSotaPhotoreal_t08`（`21.81 Mbps`, `79.17 MB`）：**`SOTA 84.54/100 (B)`**（外部并行 `rustc=4` 导致 `Pareto=58.0`，无竞争口径约 `~89.4 A`）、**`TailRisk 83.60`**（`p50=87.18`）、`12/24` S/A 帧（第三幕 `7/7` A/S CLEAN `90.9–93.3`）、`issues=16`、`Craft=97.2`、`Temp=93.5`、**`0/24` CAMO**、**`0` `ADV-02` 失败**（`|a*|=4.28, |b*|=7.05, p90_b*=20.57`）、`0` `SHADOW_CRUSH`、`0` `NEON_OVERSAT`、**`ADV-06 0.028%`**（`STATIC_BURST_PASS`）；`23/24` 帧达 `82.5–93.3`，诚实残留：`sota_vfx_16` `68.0 F`（`center_flat=31.2%` 对 `30.0%` 阈）。
      - `QaProbeFast_Sota_t08`（`--qa-probe-fast`）：**`SOTA 84.76/100 (B)`**、**`TailRisk 83.86`**、`issues=13`、**`ADV-02=0` 失败**、**`ADV-06 0.065%`（`5/5` burst 全过）**（外部 `rustc=9`）。
- `M112` 基线 SSOT 对账保持单调不降级（`tools/critic_policy.json` 原有 21 项锁定轴零松动，保留 `sota_combat_vfx_gates` 并增量记录 `perf_r8_houdini22_long_3act_t08` 实测基线；`completion_ledger.rs` 诚实总进度 `8,935 bps` / `89.4%`，深度均值 `8,768 bps` / `87.7%`，尾险 `8,500 bps` / `85.0%`，`0` 关键 / `0` 高优 / `7` 中度 / `1` 轻度，`independent_human_sessions = 0`）。
- 仍诚实保留未外部闭环项：31 域外部独立真人盲测仍为 **`independent_human_sessions = 0`**（严禁脚本伪造，待 `>=5` 位外部真人志愿者按 `docs/BLIND_PLAYTEST_PROTOCOL.md` 使用 `tools/record_human_playtest.py` 实录）、18 座外域宏城与 10 座地下暗窟独立建筑/首领骨骼精雕变体、132 名 HM08 全量切换 72 关节定制骨骼与皮肤毛孔法线、十万 Tier-2 GPU 蒙皮回读、实机列传任务志完整 UI 与可选本地 SLM 权重、以及双 GPU DX12 分工捕获。

## 下次建议

- 组织外部独立真人盲测（`--record-playtest` + `tools/record_human_playtest.py --interactive --telemetry ... --out ...`，遵守 `docs/BLIND_PLAYTEST_PROTOCOL.md`）以实质推进 `DUAL_TRUTH_QA_CRITICS` 与 `independent_human_sessions >= 5`。
- 在无外部 `rustc` 并发争抢的静默主机窗口复测 `ShowcaseSotaCombatVfx` 30s 三幕长片以恢复无干扰 `ADV-03`/`Pareto` 读数，并微调 `sota_vfx_16` 背景暗面结构压低 `center_flat` 至 `<30.0%`，向 `>=94.0 S` 持续演进。
- 推进 18 座外域宏城与 10 座地下暗窟的独立地标/首领精雕资产与实机列传任务志 HUD。

## 不要做

- 本机避开 C、D 盘。勿并发构建、烘焙和录制，勿按名称终止进程或放宽守护。务必区分角色存档和世界恢复。
- 不用瞬移、减人、删道具、放宽半径、改输入或取消失败样本来解决穿模。不以哈希一致、短片编码帧率、单一外观分数或合成盲测记录宣告完成。
