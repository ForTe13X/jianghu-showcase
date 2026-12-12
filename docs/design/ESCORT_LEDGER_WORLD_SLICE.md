# 废镖局账房：探索、交战与回场

2026-10-18。当前源码全量、native24、640补充与中文媒体技术检查已关闭；媒体取样图已阅、发布身份另由交付记录维护，统一见[当前状态](../../godot/game/STATUS.md)。[整屏概念及来源](E:/Jianghu/design_review/escort_indoor_20261018_v1/README.md)先于本轮实现；概念像素不进入运行素材。活动根为`godot/`，不自动同步`standalone/`。

## 玩家路径

实际废镖局院落门口→共享24×18账房→同一地形上的实时ACT→实际终局落点回场→账桌发现／学习／牌组应用→物理离开／再入。主厅柱群和货架保留绕行，两处宽梯通往H1东侧回廊，泥地改变实际步时；追风纵可沿作者连接跨过缺口。跟随视口保持不旋转的正交2.5D格网与方向键屏幕轴。

战斗是实时走位与动作承诺；理招时暂停，先选取／调整牌序，交战时X出招、Y切牌。紧凑HUD只常驻资源、当前目标和必要提示，主角头顶保留小牌堆；原始参数按需查看。敌方缺失步态保留明确标注的静帧回退，主角使用已有方向步态。这不是最终美术或物理手柄验收。

## 来源与权威

`enc.qinghe.escort_ledger`／`encounter.qinghe.escort_ledger`仅用于作者账房现场，不加入旧旅行随机表。守门刀客、回廊弩手是新遭遇角色，不是旧锁链手、墓贼或演练角色改名；其身份、基础资源和RT职责来自显式内容。重复普通遭遇不表示常住居民死亡／复活。

探索和RT共用地面、阻挡、楼面、楼梯、地表与轻功连接；图片、Node位置、相机或显示名不决定合法格、命中、所有权、牌序和奖励。Save20新增室内visit／progress，active10／receipt9绑定实际来源、重放和终局端点。腾空、普通移动与弹道排空后，所属Tx将实际消耗、普通遭遇收益、一次记录与物理回场原子写入；Main保持唯一保存／CAS拥有者。完成格点、确定步时与本地插值分开，既有RNG流和旧pending身份保留。

## 实际持有与轻功

清场后在真实账桌旁只发现一次《追风纵要诀》；必须实际持有并消耗一册才能学得追风纵。再加入有序牌组并应用，开战理招时准备，才可出招。它沿合法作者连接耗气8、最远3格／升1层／降1层，并保留12／18／12刻的起势、腾空与落地收势；此轻功配置不按普通攻击速度缩放。

旧目录默认路径与旧存档来源不变，新所有权由显式V2消费者处理。旧来源对未映射的已选轻功拒绝，不能从M3／M4演练牌组取得权限。持有构筑变更后可再次入场，但编辑器中的比较焦点或单条录像不等于受控数值平衡对照。

## 当前证据与边界

[full24](E:/Jianghu/validation/escort_indoor_20261018_v1/world_candidate24_full_v1/receipt.json)完成import、58个改动脚本编译、204个focused用例与4,528用例／285套件全量；[strict V4](E:/Jianghu/validation/escort_indoor_20261018_v1/strict_full_candidate24_v2/report.json)记录1,581／1,581预期错误、2项预期警告，零致命／未分类／意外警告。qualifier的外部导演编译项是V4，不视为V7走读证明。

[native24](E:/Jianghu/evidence/escort_indoor_20261018_v1/native_candidate24_v1/capture_supervisor.json)以6,992原帧／60fps记录116.533秒：隔离New91庭院位置fixture之后，普通合成输入完成门口进入、两次交锋、同引擎Main待续恢复、实际回场、取书学习、牌组应用与付费跨障；不是从宏观地图长途旅行的证明。[记录复核](E:/Jianghu/validation/escort_indoor_20261018_v1/actual_native24_record_peer_v1/review.json)核对33份Save20和结算／持有算术，未重跑reducer；[实际帧对齐](E:/Jianghu/validation/escort_indoor_20261018_v1/raw_alignment_native24_v1/report.json)实测偏移0，保留39处静帧歧义。另由单独引擎进程复制已结算存档作[640补充及三图审阅](E:/Jianghu/validation/escort_indoor_20261018_v1/root_native640_image_review_v1/review.json)。

终局排空不等于所有普通攻击已完成收势。轻功自身的起势／腾空／收势确实依次完成；片尾生活时间从500正常推进到502，不是第二次结算。编辑器选中追风纵不当作比较弹窗或平衡对照，选帧审阅不当作全片／最终美术验收。

[中文1×媒体技术收据](E:/Jianghu/evidence/escort_indoor_20261018_v1/media_candidate24_v2/media_receipt.json)已关闭：14条实测旁白fit，全部6,992原帧／116.533秒保留，1280×880含独立160px字幕带，严格完整AV解码通过。[Root已实际查看14张字幕中点及10张阶段原图](E:/Jianghu/validation/escort_indoor_20261018_v1/root_final_media_image_review_v1/review.json)，未观察到主要裁切或HUD遮盖。[独立14张字幕图审阅](E:/Jianghu/validation/escort_indoor_20261018_v1/final_caption_visual_peer_v1/review.json)也未观察到句子裁切或HUD覆盖。抽样观察不等于全片／最终美术或听音验收。 首次媒体cue08超窗失败、旧native22及full23失败保留；不剪原帧、补冻结或变速塑造结果。模拟刻、原始帧与现实耗时分开。B01人工hold、稳定平衡／性能、人类手柄／听音／ASR与更广文明范围未由本切片完成。
