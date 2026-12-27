## 已知问题

- `M121 Wave-13 + Track 1 (R0..R4) + Track 2 (U1..U5)` 合流与验收基线已跑通（`GuardCheck 30/30`、`CaptureCheck 21/21 + 5/5`、全仓 `Verify` 7 crate 零 `clippy` 警告含 `interactive_gameplay_e2e` 真实按键/存档端到端测试、`advanced_static_audit 5/5` [`239` GLB `0/0` 严重/ORM 缺陷、`20` WESL `0` 违规、`0/0` `Visibility` 子陷阱、`sim_live_tick 0/0`]、`S21=0`）：
  - `jianghu_bench` 离线物理/高并发/安全审计全绿：`SotaPhysicsAudit 20/20`（`combined=76.25 us < 140`、`acoustics_32=4.70 us < 40`、`hash=7ef7430273bdb486`；基础十万人 `SimWorld::step` 经 CSR 空间加速提速至 `0.596 ms` 且与旧基线 `hash=71e810f5083d864c` 比特全同）、`U5SoakAudit`（`100k+V2+PARITY-4` 均值 `0.685 ms` / `p95=0.899 ms < 1.0 ms`、`PARITY-4` `mlp64=6.24 us`、`66/66` 矩阵、`102,400` 居民 Merkle+Xar 存档 `3.14 ms` / `7/7` 篡改隔离、`DualGpuSlmDir` 默认关闭 `8/8` 防火墙拦截与 `0.121 us` 回退）、`CombatCriticM80` 与 `ZeroClipAuditM99` 全通过。
  - RTX 4090 三槽乒乓 + TAA + 显式 `hero_box` 实拍：`PocLab R4`（`1280x720@60fps`，`23.02s`）实测 **`SOTA 94.78/100 (S)`**、`TailRisk 92.43`、`min 91.37`、`0` 异常、`ADV-06 0.06%`、`84/84` 门禁全过；主游戏 `ShowcaseSotaCombatVfx`（`1920x1080@60fps`，`62.4s`，`5.29 GiB` 峰值内存）双风格 `song_photoreal` **`91.34 A`**（`min 85.29` 零 F/C 帧、`dL*=11.87`、`229.2 fps`、`ADV-06 0.194%/0.068%`、`0.00%` 过曝）与 `guoman_huijuan` **`90.41 A`**（`p50 90.93`、`dL*=13.57`、`230.5 fps`、`ADV-06 0.191%/0.127%`、`0.01%` 过曝），两风格 `12/12` 室外帧 100% CLEAN（诚实记录：室内酒馆 `guoman_huijuan` `sota_vfx_08` 受水墨平滑近景烟雾影响报 `68.0 F NEAR_CAMERA_OCCLUSION`，主游戏 `ShowcaseSotaCombatVfx` 当前距 `>=94.0 S` 目标仍有室内烟雾与高光结构提升空间）；`--qa-probe-fast`（`QaProbeFast`）已实机跑通（`25s`、`279 fps`、`playtest_telemetry.json` 落盘，注：其 90% 末尾段 `burst_end_seg` 恰好落在雷击闪光运动段触发局部频闪提示，全片 60fps MP4 的 `ADV-06` 实测 `0.19%` 稳定通过）；西湖渡船第 `588..714` 帧（`u3_westlake_verify_t01`）与清河书斋（`u3_qinghe_study_t01`）已复看闭环，`0` 异常、`0.0000 m` 脚离地差。
- `M112` 基线 SSOT 对账保持单调不降级（`tools/critic_policy.json` 原有 21 项锁定轴零松动，并增量锁定 `sota_combat_vfx_gates`；`completion_ledger.rs` 诚实总进度 `8,935 bps` / `89.4%`，深度均值 `8,768 bps` / `87.7%`，尾险 `8,500 bps` / `85.0%`，`0` 关键 / `0` 高优 / `7` 中度 / `1` 轻度，`independent_human_sessions = 0`）。
- 仍诚实保留未外部闭环项：31 域外部独立真人盲测仍为 **`independent_human_sessions = 0`**（严禁脚本伪造，待 `>=5` 位外部真人志愿者按 `docs/BLIND_PLAYTEST_PROTOCOL.md` 使用 `tools/record_human_playtest.py` 实录）、18 座外域宏城与 10 座地下暗窟独立建筑/首领骨骼精雕变体、132 名 HM08 全量切换 72 关节定制骨骼与皮肤毛孔法线、十万 Tier-2 GPU 蒙皮回读、实机列传任务志完整 UI 与可选本地 SLM 权重、以及双 GPU DX12 分工捕获。

## 下次建议

- 组织外部独立真人盲测（`--record-playtest` + `tools/record_human_playtest.py --interactive --telemetry ... --out ...`，遵守 `docs/BLIND_PLAYTEST_PROTOCOL.md`）以实质推进 `DUAL_TRUTH_QA_CRITICS` 与 `independent_human_sessions >= 5`。
- 针对 `ShowcaseSotaCombatVfx` 室内酒馆 `guoman_huijuan` `sota_vfx_08` 的近景烟雾平滑遮挡与 `FastProbePlan` 90% 采样锚点避开雷击闪光帧继续精细打磨，把主游戏 `ShowcaseSotaCombatVfx` 双风格进一步推向 `>=94.0 S`。
- 推进 18 座外域宏城与 10 座地下暗窟的独立地标/首领精雕资产与实机列传任务志 HUD。

## 不要做

- 本机避开 C、D 盘。勿并发构建、烘焙和录制，勿按名称终止进程或放宽守护。务必区分角色存档和世界恢复。
- 不用瞬移、减人、删道具、放宽半径、改输入或取消失败样本来解决穿模。不以哈希一致、短片编码帧率、单一外观分数或合成盲测记录宣告完成。
