# ADR-0001：引擎 = Godot 4.6 + 纯 GDScript，版本钉死

状态：accepted · 2026-07-02

## 决策

- 引擎 **Godot 4.6.2**，锁定 `v4.6.2.stable.official [71f334935]`（2026-07-03 S0a 安装并验证；与 gamecraft-runner:4.6.2 容器镜像同版，已核对 `docker images`）。**本机与容器必须同版**；升引擎是一条新 ADR。
  - 本机安装：官方 zip（SHA512 已校验）解压至 `%LOCALAPPDATA%\Programs\Godot\4.6.2-stable\`；`godot` 命令 = `%USERPROFILE%\.local\bin` 里的两个 shim（`godot.cmd` 供 PowerShell/cmd、无扩展名 sh 脚本供 Git Bash），均指向 console exe。**勿重命名 console exe**——它靠自身文件名去掉 `_console` 后缀来定位主 exe。
- 语言 **纯 GDScript**，不引入 C# / Rust GDExtension。工具链（linter、golden diff）用 Python 写在 tools/。
- 测试框架 **GUT，锁定 9.6.0**（2026-07-03 S0b 装入 `godot/addons/gut/`，MIT）。**不用 9.7.0+**：9.7.0 起面向 Godot 4.7，`godot_singletons.gd` 引用 4.7-only 的 `AccessibilityServer`、`stub_params.gd` 用 StringName sentinel 触发 4.6.2 的严格返回类型检查——两文件在 4.6.2 下 parse error。9.6.0 全 82 文件 `--check-only` 全绿、double/stub 子系统实测可用。升 GUT 与升引擎绑定（同一条新 ADR 里一起动）。
- 渲染器 `gl_compatibility`（像素 2D 够用，且是 Android 低端机推荐后端，避免后期迁移）。
- 基准分辨率（暂定，Asset Kitchen 立项时可修订）：viewport 640x360，`stretch=canvas_items`，桌面窗口放大显示——移动可用的 16:9 像素基准。
- 开发主循环用**本机 Godot console 版**（headless import / GUT / --sim 原生跑）；Docker 容器只用于录 demo、正式导出、未来 CI。

## 理由

标称模拟规模（400 tile tick、回合制战斗、离线千场模拟）在 GDScript 性能量级内（Lab1-S8 会 benchmark 验证这个前提）；GDExtension 意味着双目标交叉编译和 AI 单语言可编辑性丧失。core 保持 Node-free（ADR-0002）作为未来移植的逃生门。

## 后果

- GDScript 无编译期检查 → 每次编辑后必须过编译门 `python tools/check_gd.py`（每文件 `--check-only`，S0d 起 hook 强制）。**实测（4.6.2）`--import` 对语法错误沉默通过（连 class_name 坏脚本也不报），不能当编译门**；`--import` 只用于资源/全局类注册。
- class_name 全局命名空间 → prototype 类名带 lab 前缀，废弃目录放 `.gdignore`。
- 存档与内容数据用 JSON（不用 .tres+load()——Resource 反序列化可执行内嵌脚本）；`JSON.parse_string` 数字全为 float64，load 后按 schema 做 int 归一化；存档写盘必须原子（temp + rename + 轮转备份）。
