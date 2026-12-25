# Case: personal-dev-session

> 创建: 2026-12-25 14:20
> 简述: 记录本会话中 Winc 的 upstream 同步、窗口级布局二开、个人发布流程、agentwork 接入和可选本机 tmux 模式。

## 任务列表（按优先级）
- [x] T1 同步 `upstream/dev` 并保留本地二开 | 覆盖: D1 | 依赖: 无 | 完成: 已合并上游基线，并将官方同步改动按应用/编辑器与平台/工具链两批提交 | 验证: 合并历史、冲突标记和关键本地实现核对通过
- [x] T2 完成个人 Release 与自动更新工作流 | 覆盖: D2 | 依赖: T1 | 完成: 记录个人版本号、GitHub Release workflow、安装包签名/公证入口和更新 feed 规则；修复 macOS Sparkle 对 `-r.N` 后缀不比较的问题 | 验证: run `51758642353` 成功发布 `0.3.1030-r.7`；ARM64 DMG 的 `CFBundleVersion` 为 `0.3.1030.7`，appcast 签名通过；Apple 公证未启用
- [x] T3 保持窗口级布局和终端设置独立 | 覆盖: D3 | 依赖: T1 | 完成: 面板尺寸、终端 dock 位置、底部通栏默认值与窗口覆盖状态按窗口保存，不回写全局默认 | 验证: 窗口生命周期和面板实现核对通过；GUI 多窗口实测待补
- [x] T4 增加可选本机 tmux 模式 | 覆盖: D4 | 依赖: T3 | 完成: 设置项可切换，启用前检查 tmux，本机终端进入独立 session，SSH/WSL/其他远端不注入 tmux | 验证: `tmux -V`、假 tmux 参数、zsh/bash 语法和静态 diff 检查通过
- [x] T5 引入 agentwork 工作流基础设施 | 覆盖: D5 | 依赖: 无 | 完成: 加入 `AGENTS.md`、`.shared/` 约束/命令/脚本及多平台适配入口，保留 active Case | 验证: Case audit 和 strict-flow 检查通过
- [ ] T6 完成跨平台构建、发布和 GUI 行为闭环 | 覆盖: D6 | 依赖: T2,T3,T4,T5 | 完成: Rust 构建/测试、Windows GUI/安装/SSH、macOS 公证和 GitHub Actions 实跑均通过 | 验证: 个人 Release Actions 已通过；Rust 本机测试、Windows GUI/安装/SSH、macOS 公证和 Windows ARM64 远端程序仍待完成

## 已确认结论（工作快照）
### 目标
- 在同步官方最新代码的基础上，保留 Winc 原有架构，完成个人发布、窗口级布局和可选本机 tmux 迭代，并为后续继续跟进官方提交留下可接力快照。
### 边界
- In Scope: upstream 同步、个人 Release/自动更新、窗口级面板和终端布局、`terminal.tmux` 配置与安装检查、shell 集成、agentwork 工作流。
- Out of Scope: 不强制推送、不把官方同步大改动与二开混成单一提交；本轮不改 SSH 远端启动、不实现 tmux session 自动恢复或自动清理。
### 约束
- 保留工作区中尚未审阅的官方同步改动；提交按主题拆分，默认不推送，不重置或清理用户工作树。
- 以 `upstream/dev` 为官方更新来源，个人版本可在上游版本号后追加 `r` 标识；全局设置只提供窗口默认值。
- tmux 模式沿用现有 shell integration，开启模式时自动确保集成可用。
### 已选方案
- D1 以 `upstream/dev` 为同步基线，将合并结果保留在未提交工作树。
- D2 Release workflow 跟随上游 `VERSION`，个人构建追加标识，产出 macOS ARM64/Intel 和 Windows x64 包，并保留可选 Apple 签名、公证与自动更新 feed。
- D3 窗口实例持有面板尺寸、终端位置和通栏覆盖状态；全局配置只提供新窗口默认值，关窗后不保留实例状态。
- D4 以 `terminal.tmux: Option<bool>` 作为本机模式开关，启用前通过 `tmux -V` 检查；仅 `host.is_none()` 的本机终端注入 `WINC_TMUX*`，SSH/WSL/其他远端保持非 tmux。
- D5 以仓库内 `.shared/` 为 agentwork 单一规范入口，并通过 Case/audit/commit 记录接力边界；本机 bootstrap 状态不作为项目配置提交。
- D6 Rust 编译、跨平台 GUI、签名公证和 Actions 实跑留待对应工具链、凭据与运行环境可用后完成。
### 关键决策 / 取舍（可选）
- tmux 模式只覆盖本机终端，避免把本机 tmux 可执行性假设传播到 SSH/远端主机。
- 不在本轮改写用户 `~/.tmux.conf`；标题同步通过 Winc 注入的 shell 集成按当前 tmux server 设置。

## 计划摘要（可选）
### 关键文件 / 边界
- `.github/workflows/personal-release.yml`、`release/`、`VERSION`：个人发布、版本推进、签名和更新 feed。
- `crates/winc-app/src/app/workspace/`、`crates/winc-app/src/app/terminal/`、`crates/winc-app/src/app/snapshot/terminal.rs`：窗口级面板/终端布局与快照。
- `crates/winc-config/`、`crates/winc-layout/src/settings/`、`crates/winc-i18n/locales/`：终端配置、设置 UI 和本地化。
- `crates/winc-pty/shell/`、`crates/winc-pty/src/helper.rs`：tmux shell 启动、session 参数和环境传递。
- `AGENTS.md`、`.shared/`、`.cursor/`、`.dsh/`、`.opencode/`、`.pi/`：agentwork 规范和适配入口。
### 执行批次 / 优先级
- 当前会话已完成上游同步、发布与布局二开、agentwork 接入和 tmux 模式并完成分批提交；下一批次补跨平台构建、发布实跑与 GUI/SSH 实测。
### 执行策略（可选）
- standard
### 验证策略
- 核对上游同步和冲突状态，检查关键 diff；运行 zsh/bash 语法检查、tmux 版本探针、假 tmux 参数验证和 `git diff --check`。
### 完成标准（可选）
- T1-T5 已完成且保留未闭环的 T6 风险；T6 在可用工具链、凭据、Actions 和 GUI 环境中完成后再关闭 Case。

## 当前批次工作集（可选）
- 范围: `.github/workflows/` | 主题: 个人 Release workflow 和构建矩阵
- 范围: `release/` | 主题: 版本推进、签名、公证和自动更新 feed
- 范围: `VERSION` | 主题: 上游版本跟随和个人版本标识
- 范围: `crates/winc-app/src/app/workspace/` | 主题: 窗口级面板尺寸与文件树布局
- 范围: `crates/winc-app/src/app/terminal/` | 主题: 终端位置、通栏默认值和窗口覆盖
- 范围: `crates/winc-app/src/app/snapshot/terminal.rs` | 主题: 窗口级终端布局快照
- 范围: `crates/winc-config/` | 主题: tmux 配置字段
- 范围: `crates/winc-layout/src/settings/` | 主题: tmux 设置 UI
- 范围: `crates/winc-i18n/locales/` | 主题: tmux 设置本地化
- 范围: `crates/winc-app/src/app/settings/` | 主题: tmux 安装检查和开关
- 范围: `crates/winc-pty/shell/` | 主题: tmux shell 启动和标题同步
- 范围: `crates/winc-pty/src/helper.rs` | 主题: tmux 环境变量传递
- 范围: `AGENTS.md` | 主题: 仓库级 agentwork 入口
- 范围: `.shared/` | 主题: agentwork 规范、命令、脚本和 Case
- 范围: `.cursor/` | 主题: Cursor 规则适配
- 范围: `.dsh/` | 主题: dsh 技能适配
- 范围: `.opencode/` | 主题: OpenCode 命令适配
- 范围: `.pi/` | 主题: Pi 提示词和技能适配
- 范围: `Cargo.toml` | 主题: workspace 依赖和上游同步
- 范围: `Cargo.lock` | 主题: workspace 锁文件同步
- 范围: `crates/winc-app/` | 主题: 上游应用层、编辑器、Git、LSP、终端和窗口改动
- 范围: `crates/winc-backend/` | 主题: backend 文件、远端和 WSL 同步
- 范围: `crates/winc-editor/` | 主题: 编辑器、Git、shell 和 workspace 同步
- 范围: `crates/winc-i18n/` | 主题: 上游界面文案同步
- 范围: `crates/winc-lsp/` | 主题: LSP/DAP 交互同步
- 范围: `crates/winc-pty/` | 主题: PTY 和 Windows ConPTY 同步
- 范围: `crates/winc-server/` | 主题: server 与远端测试同步
- 范围: `crates/winc-syntax/` | 主题: syntax 同步
- 范围: `crates/winc-vim/` | 主题: Vim 引擎、fixture 和测试同步
- 范围: `crates/winc-watch/` | 主题: 文件监视同步
- 范围: `release/linux/AppRun` | 主题: Linux 发布入口同步
- 范围: `xtask/` | 主题: 开发任务和 Vim case 同步
- 范围: `crates/winc-app/src/app/editor/format/lsp.rs` | 主题: 未跟踪的 LSP 格式化实现，提交前单独审阅

## 产出批次（提交锚点）
- 提交: `3ddf96eff feat(terminal): 增加可选本机 tmux 模式` | 范围: tmux 配置、终端启动和 shell 集成实现 | 验证: tmux 探针、shell 语法和静态检查通过
- 提交: `4172306da fix: keep panel sizes and terminal dock position local to each window` | 范围: 窗口级面板尺寸、终端 dock 位置和布局快照 | 验证: 窗口生命周期与面板实现核对通过
- 提交: `5f309a72c feat: publish signed GitHub auto-updates` | 范围: GitHub Release workflow、自动更新入口和发布界面 | 验证: release 脚本与已有安装包校验通过，Actions 实跑待补
- 提交: `c39924b5a fix: sign final personal packages and support NSIS-only feeds` | 范围: 签名、公证入口和 Windows feed 兼容 | 验证: 打包脚本静态核对通过，Apple 凭据未配置
- 提交: `b54bf73c4 build: track upstream VERSION and number personal updates on dev` | 范围: 上游版本跟随和个人版本标识 | 验证: 版本号和 release 文档核对通过
- 提交: `818065559 ci: use Intel hosts for personal macOS builds during ARM capacity shortage` | 范围: macOS 个人构建 runner 调整 | 验证: workflow diff 核对通过
- 提交: `f27ae98a8` | 范围: 发布工作流合并 | 验证: 合并无冲突
- 提交: `027720732 Merge upstream/dev into dev for the next personal release` | 范围: 官方 upstream/dev 同步基线 | 验证: 合并历史和冲突标记核对通过
- 提交: `194fa39f4 chore(agentwork): 引入 agentwork 工作流基础设施` | 范围: `AGENTS.md`、`.shared/` 及多平台适配入口 | 验证: agentwork strict-flow 通过
- 提交: `9d4ece7aa chore(sync): 同步 upstream/dev 应用与编辑器改动` | 范围: 应用、backend、配置、编辑器和 LSP 同步 | 验证: 162 个路径完成边界检查并提交
- 提交: `fbf851a80 chore(sync): 同步 upstream/dev 平台与工具链改动` | 范围: workspace、PTY、server、syntax、Vim、watch、release 和 xtask 同步 | 验证: 26 个路径完成边界检查并提交
- 提交: `0e42ad454 ci(release): 切换 Intel macOS runner` | 范围: 个人 Release workflow 从 `macos-15-intel` 切换到 `macos-26-intel` | 验证: run `51750263123` 成功完成并发布 `personal-0.3.1030-r.6`

## 风险 / 阻塞
- 当前环境没有 `cargo`/`rustc` 或 `fish`，Rust 编译/测试和 fish 语法检查未运行。
- 个人 GitHub Actions 发布已实际跑通（run `51758642353`）；Mac 本机没有 Developer ID Application 证书和公证凭据，Windows GUI、安装流程、SSH 连接和 Windows ARM64 远端程序尚未实测/构建。
- tmux session 目前按终端独立创建，但本轮不做 Winc 重启恢复或关闭清理。
- SSH 远端明确保持非 tmux；本轮未做 SSH GUI 连接实测。
- 官方同步改动已按应用/编辑器与平台/工具链拆分提交；后续如继续跟进 upstream/dev，仍需沿用相同边界。
- `.agentwork/bootstrap-install-state.json` 是本机 bootstrap 状态，默认不纳入项目提交；当前仅该目录保持未跟踪。

## 审查记录
### 2026-12-25 20:19
- 变更：修复 macOS Finder 启动时 tmux 不在 GUI PATH 导致的启动失败；通过 WINC_TMUX_BIN 传递已验证的绝对路径，并让 bash/zsh/fish 的标题设置复用该路径。修复 Windows ConPTY 零尺寸和空工作目录传入 Win32 导致 OS error 87；补充 BracketMemo 的公开导出以恢复完整应用构建。
- 验证：远端 Windows 原生工具链 cargo check -p winc --target x86_64-pc-windows-msvc 通过；cargo test -p winc-pty --target x86_64-pc-windows-msvc 通过（18+12+2 个测试）；本机 git diff --check、bash/zsh 语法检查通过；fish 未安装，macOS GUI 和 Windows GUI/安装/SSH 尚未实测。
- 结论：tmux 仍只注入本机终端，SSH/WSL/其他远端不改变；Windows 终端启动的两个高概率参数错误已在代码和回归测试中覆盖。
- 风险/待办：待提交并推送后触发下一次个人 Release；发布包仍需实际验证 macOS tmux、Windows GUI/安装和 SSH 连接。

### 2026-12-25 17:43
- 变更：修复 Sparkle 默认比较器忽略 `0.3.1030-r.N` 后缀的问题；macOS 的 `CFBundleVersion` 与 appcast `sparkle:version` 使用数字第四段，显示版本保持 `0.3.1030-r.N`。
- 验证：Node 脚本语法和版本转换断言通过；本机无 `cargo`，Rust 测试未运行；GitHub Actions run `51758642353` 成功，Release `personal-0.3.1030-r.7` 为 Latest，ARM64 DMG/appcast 字段和签名已核对。
- 结论：旧 `r.4` 可识别 `r.7`；后续个人 Release 仍沿用 `r.<run number>`，macOS 更新比较不再依赖非数字后缀。
- 风险/待办：本次仍为 `notarize=false`；GUI 更新安装实测和 Apple 公证验证留待后续。

### 2026-12-25 16:38
- 变更：`macos-15-intel` 连续两次在 15 分钟队列上限取消后，切换到 `macos-26-intel`；个人发布 run `51750263123` 成功完成。
- 验证：GitHub Release `personal-0.3.1030-r.6` 已发布为 Latest，包含 ARM64/Intel DMG、Windows x64 安装/便携包、3 个 appcast 和 `SHA256SUMS`；目标提交为 `0e42ad454`。
- 结论：个人发布流程已实际跑通；本次使用 `notarize=false`，macOS 为非公证签名，T6 的 GUI/SSH 和公证验证仍开放。
- 风险/待办：保留 `.agentwork/` 本机状态不提交；后续配置 Apple 凭据后再单独验证公证发布。

### 2026-12-25 15:11
- 变更：完成 Case、应用/编辑器同步、平台/工具链同步三批提交，回填提交锚点并清理“官方同步仍未提交”的过期描述。
- 验证：提交后工作树无已修改路径，staged 区为空；仅保留本机 `.agentwork/` 状态目录未跟踪。
- 结论：本会话代码和 Case 文档已按计划提交；T6 的构建、Actions、公证和 GUI/SSH 实测仍保持开放。
- 风险/待办：不要提交本机 bootstrap 状态；后续补齐跨平台验证后再关闭 T6。

### 2026-12-25 15:04
- 变更：开始新一轮 `/commit` 盘点；将当前未提交的 workspace、应用层、backend、editor、LSP、PTY、Vim、watch、release 和 xtask 改动补入当前批次工作集，并单列未跟踪的 LSP 格式化文件。
- 验证：暂存区为空；工作树仍保留官方同步改动，未执行暂存、提交或推送。
- 结论：Case 已同步到提交前真实边界；后续只能按明确主题拆分，不能使用 `git add .` 合并全部改动。
- 风险/待办：先审阅各主题 diff 和最小验证，再输出分批提交计划；本机 `.agentwork/bootstrap-install-state.json` 默认不提交。

### 2026-12-25 14:55
- 变更：按用户要求将 Case 从 tmux 单项快照扩展为本会话总快照，补录上游同步、个人 Release/自动更新、窗口级面板布局、agentwork 以及已有提交锚点。
- 验证：核对 `git log`、发布/布局提交统计和当前工作树；保留未提交官方同步改动与本机 bootstrap 状态的排除边界。
- 结论：规格范围已覆盖本会话；质量规范仍受 Rust/GUI/Actions/签名环境限制。
- 风险/待办：后续按工作集拆分审阅未提交官方同步改动，并补齐跨平台构建、发布实跑和 GUI/SSH 实测。

### 2026-12-25 14:43
- 变更：收窄 tmux 注入条件，使用已解析的远端 `host` 判断；SSH/WSL/其他远端目标不再注入 `WINC_TMUX`，且 shell integration 关闭时不被 tmux 模式改变远端行为。
- 验证：zsh/bash 语法、`tmux -V`、`git diff --check` 通过；静态核对确认不再依赖 `launch.remote.is_none()` 判断本地性。
- 结论：规格符合 通过；质量规范 不通过（Rust 编译、fish 检查和 GUI/SSH 实测仍未完成）。
- 问题：[规格] Minor SSH 行为尚未在真实 GUI/连接中实测 | 处置: 转后续；[质量] Important Rust 工具链不可用 | 处置: 转后续。
- 风险/待办：补齐 T4 验证后重新 audit；提交前继续审阅同步上游产生的大范围未提交 diff。

### 2026-12-25 14:24
- 变更：完成一轮 Case audit；清理过期的 `panel_sizes.rs` 工作集条目，并核对 tmux 配置、环境注入、shell 启动和窗口级布局基线。
- 验证：无未解决合并冲突、无 staged 路径；`git diff --check`、zsh/bash 语法、tmux 版本探针和假 tmux session 参数验证通过。
- 结论：规格符合 通过；质量规范 不通过（验证条件尚未完整满足）。
- 问题：[质量] Important Rust 编译/测试和 fish 语法未运行 | 处置: 转后续；[质量] Important 上游同步形成大范围未提交 diff，提交前需分批审阅 | 处置: 转后续。
- 风险/待办：保持 T4 open；补齐 Rust 工具链、fish 检查和 GUI/终端行为实测后重新 audit。

### 2026-12-25 14:20
- 变更：初始化 Case，记录上游同步、tmux 模式实现和未完成验证边界。
- 验证：工作树无未解决合并冲突；shell 语法、假 tmux 参数、tmux 版本探针和 diff 检查已通过。
- 结论：规格符合 通过；质量规范 待 audit。
- 问题：无。
- 风险/待办：等待 audit 给出质量结论，并在 Rust 工具链可用后完成 T4。
