# Lore foundation axioms

1. **权限分层**：author、proposal、canon、player、runtime 与 human 是不同状态空间；记录提及不等于授权消费。
2. **确定性**：validator 不随机、不改输入、不生成世界事实；同一字节输入必须产生同一排序、计数与错误集合。
3. **证据闭合**：claim 的 `source_refs` 必须指向同一 workspace 已声明的 source；source identity 不由 claim 文本猜测。
4. **来源完整性**：每个 source 必须有稳定 ID、record class、locator、license 与 provenance scope；缺失字段不是“未知来源”的自动通过。
5. **负证据克制**：没有记录不等于事件为假；foundation 只校验负例边界，不建立通用 `negates` 逻辑。
6. **实体不合并**：拼写、alias、`associated_with` 或相似描述不蕴含 `same_as`、坐标、连续身份或 runtime entity merge。
7. **机器不代裁**：机器通过只表示结构符合 schema；不代表 human validation、canon promotion、player acquisition 或 GameState mutation。
8. **空库合法**：工具必须能在没有 authored corpus 的 current-main baseline 上运行并报告零记录、零错误。
