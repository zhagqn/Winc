# Case: personal-dev-session

> 创建: 2026-12-25 14:20
> 简述: Winc 个人分支维护与手动上游合并接力。2026-12-26 仅审查计划并预演，尚未合并；下次由用户主动加载并明确授权执行。

## 任务列表（按优先级）
- [x] T1 建立历史上游合并基线 | 覆盖: D1 | 依赖: 无 | 完成: 保留原有 merge 历史与个人改动 | 验证: 最近一次同步为 `3faf29447`，不能视为已包含本次官方增量
- [x] T2 建立个人发布与更新渠道 | 覆盖: D2 | 依赖: T1 | 完成: 个人构建编号、安装包与签名更新源 | 验证: r.22 发布、下载及摘要核验通过
- [x] T3 实现窗口级布局和项目恢复 | 覆盖: D3 | 依赖: T1 | 完成: 分离全局默认、窗口覆盖和项目布局 | 验证: 布局与会话测试通过，GUI 复验见 T6
- [x] T4 实现可选本机 tmux 和 SSH 隔离 | 覆盖: D4 | 依赖: T3 | 完成: 区分断开和主动关闭，保护共享客户端 | 验证: 真实隔离 tmux 及应用层回归通过
- [x] T5 接入 Agentwork 与接力记录 | 覆盖: D5 | 依赖: 无 | 完成: 工作流入口与安装清单已入库 | 验证: 本机 73 项摘要匹配
- [x] T7 审查手动同步计划 | 覆盖: D1,D5,D7 | 依赖: T1,T2,T3,T4,T5 | 完成: 标明本地基线、冲突、保护行为、验收与停止条件 | 验证: Git 只读预演及本轮 Case 审查
- [ ] T8 手动合并并在本地审查结果 | 覆盖: D1,D2,D3,D4,D5,D7 | 依赖: T7 | 完成: 用户授权后在隔离分支合并当时确认的官方提交，逐项验证二开行为并报告 | 验证: 以当轮实际差异、测试和新审查结论为准，不沿用预演结论
- [ ] T6 补齐跨平台实机验证 | 覆盖: D6 | 依赖: T2,T3,T4,T5 | 完成: 核验窗口、更新安装、Windows GUI/SSH 及按需签名公证 | 验证: 记录实测平台、结果及未测边界；Apple 公证须先具备凭据

## 已确认结论（工作快照）
### 目标
- 由用户决定何时同步 `upstream/dev`，在本地审查官方增量、合并结果与个人功能。接力入口：`$case load 20261225-1420-personal-dev-session`。加载只恢复上下文；另行明确要求合并才启动 T8。
### 边界
- In Scope: 这次只更新当前 Case。下一轮可在明确授权范围内手动同步、解决冲突、本地测试及复审。
- Out of Scope: 不新增 `$sync`、脚本、定时任务、工作流或单独保护清单，不启用 rerere，不自动提交、推送或发版。既有个人发布流程不变。
### 约束
- 保留现有提交、未提交改动和暂存边界。发现其他改动、未完合并或远端分叉先说明，不自动 stash、重置、重写历史或覆盖文件。本 Case 本身可能未提交，不应混入合并提交。
- 2026-12-26 21:54 快照：本地 `dev=94bf30803`，`origin/dev=f0151524e`（zhagqn/Winc），领先两笔：SSH 套接字隔离、Agentwork 安装清单，均未推送且不在 r.22。写入本 Case 前工作树干净，暂存区为空。若以后推送 dev，这两笔也会随行。
- 官方 DEEIX-AI/Winc 的 `upstream/dev=6dc07308e`，已核对远端；仅作读取来源。共同祖先 `0aec6da98`，两侧 VERSION 均为 `0.3.1030`。分叉计数为本地独有 41、上游独有 192（含合并提交，不等于 192 个功能）；上游相对祖先改动 456 个文件，双方重叠 40 个。所有数字均需在执行前重算。
### 已选方案
- D1 沿用 merge 保留官方与个人提交血缘，不 rebase 已发布历史，不用 squash 或逐文件复制替代上游合并。临时集成分支验证后才考虑快进 dev；提交、推送、发布是独立决策。
- D2 保持官方 `VERSION`；仅 Personal release 用运行号追加 `-r.N`，不手工猜测下一版。Sparkle 比较用数字第四段，显示版本保留后缀。更新源只指向个人仓库 Latest，保持既有更新签名密钥；不把凭据写入仓库。默认自托管 Mac，离线时手选托管 runner，不是自动回退。
- D3 全局设置只给默认值。多窗口独立调整文件栏宽度、终端高度/宽度和 bottom/right，项目重开恢复已保存布局；底部全宽横箭头仅覆盖当前窗口，关闭后不写回全局、不长期保存。核对 Markdown 目录宽度拖动保存。
- D4 本机自选 tmux，检查可执行路径和 shell 集成；SSH/WSL 等远端不注入。只改 Winc 管理的会话标题和状态栏，不修改用户全局 tmux 配置。隐藏、切项目、关窗、退出和更新只断开，服务仍在时重连；不承诺电脑重启后恢复进程。主动关闭分屏、编辑区或最后一个标签才结束对应会话，最后一个不再恢复；按设置检查真实前台命令，未知保守询问，不误杀其他客户端。
- D5 保留 `AGENTS.md`、`.shared/`、适配入口和已提交的 `.agentwork/bootstrap-install-state.json`。清单非安装包，73 项中 18 项属本机忽略的 .claude/.codex；不强制跟踪这些目录或临时工件。
- D6 个人桌面目标为 macOS ARM64、Windows x64 安装及便携包，不构建 Intel 桌面版；离线 SSH helper 覆盖 Linux、macOS、Windows 各 x64/ARM64。更新签名不等同于 Apple 公证或 Windows 代码签名。
- D7 优先适配官方新架构；有同等官方功能先对照行为、配置迁移和旧会话兼容性。无法判断是否应替换个人实现时，列出差异请用户决定，不直接整文件选 ours/theirs。

## 计划摘要（可选）
### 关键文件 / 边界
- 只读 `git merge-tree --write-tree --name-only --no-messages dev upstream/dev` 预演（临时对象目录）返回 1，以下两处文本冲突；尚未改动分支、工作树代码或索引。
- `crates/winc-app/src/app/workspace/session.rs`：个人 `restore_terminal_layout(None)` 与官方 `panels.tree.scans = Default::default()` 分别处理布局和旧扫描状态。检查清空/切换项目的顺序，保留两个效果，验证旧扫描结果不会带入新项目。
- `crates/winc-layout/src/settings/pages.rs`：按官方 `PluginValue(_, _, _, page) => page` 和 LSP 新结构接入 `TerminalTmux`，保留终端设置归属。当前官方布局代码已无 `AddLspLanguage`，不直接拼回旧分支；同时核对设置搜索、开关和双语文案。
- 另有 38 个双方改过但未报文本冲突的文件，不能视为已验证。优先核对 winc-app 生命周期、terminal/helper、会话恢复；winc-config 状态兼容；winc-backend 保存、UID 和 SSH；winc-pty 的 Unix/ConPTY；xtask 的 dmg、Sparkle 版本。复查 `.github/workflows/personal-release.yml`、`release/README.md` 和更新地址，即使没有冲突也要验证个人边界。
### 执行批次 / 优先级
1. 授权后先核对 `git status -sb`、暂存区和 remotes，获取两端 dev，检查 origin 是否分叉。记录本地 dev 及官方 tip 的完整 SHA；用 `git merge-base dev upstream/dev`、`git rev-list --left-right --count dev...upstream/dev`、双向三点 diff 的路径交集和 merge-tree 重新预演。以本地 dev 而非较旧的 origin/dev 为起点。已包含上游则不创建空合并。
2. 选择一种隔离方式：建议用 `git worktree add -b sync/upstream-YYYYMMDD ../Winc-sync-YYYYMMDD dev`（替换日期并确认分支/路径未占用），在新工作树确认 HEAD 与记录的 dev 一致；或仅在原工作树干净时切临时分支。明确授权后在集成分支 `git merge --no-ff --no-commit <已核对的上游SHA>`。合并本身会改变该工作树索引；不得误用原工作树。未提交 Case 不会自动出现在新工作树，接力以原 Case 为准。
3. 按模块审查官方增量与两侧改动。解决冲突后逐路径确认，只暂存获授权的解决项；检查 `git diff --name-only --diff-filter=U`、`git diff --cached --check`、`git diff --cached HEAD` 和 `git diff --cached MERGE_HEAD`，另查未暂存差异。两侧视角分别核对引入的上游变化和保留的二开，不只看冲突标记。
4. 本地回归并重新 `$audit`，先交付结果，不自行提交。获准创建 merge commit 后可用 `git show --remerge-diff HEAD` 复查手工处理；仅在 dev 基线未变、原工作树干净且用户确认时 `git merge --ff-only <集成分支>`。若 dev 已变化先重新评估；推送或发布另等指令。
### 执行策略（可选）
- standard
### 验证策略
- 合并候选上运行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked --no-fail-fast`。区分上游基线失败与合并回归，不顺手改无关代码。
- 定向：`cargo test --locked -p winc-app --lib -- tmux terminal_area:: full_width_bottom_terminal`、`cargo test --locked -p winc-pty --test shells tmux_survives`、`cargo test --locked -p winc-backend`。确保实际装有 tmux、用隔离 socket，不触碰现有会话；覆盖多客户端两种关闭顺序、外部连接、最后标签、确认取消和布局恢复。
- 平台：Mac 本地检查双窗口和切换项目；Windows 原生工具链验证 ConPTY 零尺寸/空 cwd、Unix 专属测试条件编译及 GUI 启动；按需用第二台 Mac 验证更新。SSH 检查非 tmux、私有目录权限及无法复用时的回退；不自动登录其他设备。
### 完成标准（可选）
- 输出两端 SHA、变更与冲突处理、保护项逐项结果、实际测试/跳过项和剩余风险。无未解决冲突、无未处置 Critical/Important、合并结果的规格与质量均通过后才建议纳入 dev；本轮仅放行计划，不放行合并或发布。

## 当前批次工作集（可选）
- 范围: `.shared/case/20261225-1420-personal-dev-session.md` | 主题: 收敛当前会话快照和手动合并计划

## 产出批次（提交锚点）
- 提交: `94bf30803` | 范围: Agentwork 安装状态清单 | 验证: 73 项摘要一致，未强制加入忽略文件
- 提交: `721646c4a` | 范围: SSH 复用目录迁移至 ~/.ssh/winc、共用有效 UID、目录权限与回退 | 验证: backend 64 项、格式、Clippy 通过；父目录可写分支可补测
- 提交: `fe6a224c5, f0151524e` | 范围: tmux 显式关闭、重连、前台确认、客户端保护；后一笔仅给 Unix 录制测试加平台限制 | 验证: 前者为 r.22 发布目标（run 51949250341）；后者 Windows/Linux CI 通过，托管 macOS 未获容量
- 提交: `deaf187eb, bd3240037, d549b9b63, 44d4c3283, e5306dc44` | 范围: tmux 重启和关窗恢复、Unix 条件、动态标题、布局恢复、退出断开与局部隐藏状态栏 | 验证: 第二台 Mac 曾验证恢复；r.22 回归覆盖核心路径
- 提交: `3faf29447` | 范围: 最近一次合并官方 dev，保留布局与 tmux 隔离 | 验证: merge 历史及共同祖先已核对
- 提交: `3121cb730, 2fb00c7dd, e944f9e17, 284dff605, 4d501e9c0` | 范围: Rust 与远端缓存、原生矩阵、cache action 和超时 | 验证: r.22 三平台远端缓存命中
- 提交: `62b653c8f, 5f36dc55d, 32fb12134, 11874f967` | 范围: 个人包矩阵、runner 选择演进和发布权限 | 验证: r.22 本机 Mac 与托管 Windows 构建成功，当前回退需手选
- 提交: `dd5f9fb27, 77f1c45f7, dda5022be` | 范围: GUI 下 tmux 路径、ConPTY OS error 87、BracketMemo 导出和 Markdown 目录宽度 | 验证: Windows 原生 check、PTY 测试及后续构建通过
- 提交: `5f309a72c, c39924b5a, b54bf73c4, ff5f897c3` | 范围: 个人更新、最终包签名、NSIS feed、版本派生与 Sparkle 修订号比较 | 验证: r.7 数字第四段与签名、r.22 公开更新源核验
- 提交: `818065559, f27ae98a8, 0e42ad454` | 范围: 早期 Intel runner 及工作流合并 | 验证: r.6 发布成功，矩阵以后续方案为准
- 提交: `027720732, 9d4ece7aa, fbf851a80` | 范围: 早期官方合并及分批移植应用/编辑器、平台/工具链 | 验证: 合并历史及 162、26 路径边界核对
- 提交: `4172306da, 3ddf96eff, 194fa39f4` | 范围: 早期窗口级布局、本机 tmux 与 Agentwork 入口 | 验证: 布局、shell 探针及工作流结构核对
- 历史: `2026-12-25 Case 初建、扩展到整个会话并回填同步和发布记录` | 提交: `7ed8e9115`、`681216cf4`、`6cac21ecf`、`685381798`、`ca7d6200a`、`bbe2c31e4` | 范围: 本 Case 历史文档

## 风险 / 阻塞
- T8 未执行。官方 dev 持续前进，文本无冲突不等于语义兼容；不能沿用旧测试绿灯。若发现状态格式迁移、更新源/签名变更、二开等价性不清或基线改变，暂停并给出取舍，不自动回滚或清理工作树。
- 已发布 `personal-0.3.1030-r.22`，非公证 Mac、未签名 Windows。未配置 Developer ID 和公证凭据；Windows 安装/GUI/SSH、双窗口与 GUI 更新完整流程、Windows ARM64 helper 真机运行待验。当前未找到 fish；不把可跳过的 shell 测试计为对应平台实测。
- r.22 个人发布成功与独立 CI 结果不同：CI #29 因托管 macOS 容量不足而整体失败，不是 Windows 构建失败。旧版 tmux 标题刷新能力可能不同；前台确认不是后台任务保护，也不保证查询后进程不变化。

## 审查记录
### 2026-12-26 21:54
- 变更：按用户要求将自动化提案收敛为手动接力；更新窗口、tmux、发布与 SSH 事实，移除 33 条过期工作集，保留历史与未验项。
- 验证：核对 Git 状态、提交血缘、官方远端 tip、差异交集、隔离 merge-tree 预演和两处冲突上下文。仅做计划审查，没有合并候选或新构建。
- 结论：规格符合 通过；质量规范 通过。仅适用于修订后的计划和 Case。
- 问题：[规格] Important 原方案包含暂不需要的自动化，旧快照误述状态和发布范围 | 处置: 本轮修复
- 问题：[质量] Important 原计划未区分提交前双侧差异和提交后 remerge 审查，且可能漏掉本地领先提交 | 处置: 本轮修复
- 风险/待办：用户主动加载后重新取证；T8 本地合并与审查、T6 实测均未完成。本轮未授权提交或发布。

### 2026-12-26 21:21
- 变更：审查 SSH 私有控制套接字和 Agentwork 清单。用户随后决定分别提交，替代先前仅本地保留清单的建议。
- 验证：后端测试 64 项、Clippy、格式通过；清单文件哈希 73/73 匹配。两笔在本地，未进入 r.22。
- 结论：规格符合 通过；质量规范 通过。
- 问题：[质量] Minor 父目录组或其他用户可写的回退及子目录属主分支缺少独立断言 | 处置: 转后续。
- 风险/待办：真实 SSH 连接与非 macOS 运行待验证；清单不能替代实际安装。

### 2026-12-26 20:30
- 变更：复审 19:43 发现的错误前台判断、双客户端反序关闭残留以及最后标签未验证停止消息。按会话查询实际命令，核对唯一连接和实例，验证 Stop 在 Close 之前且只发一次。
- 验证：本机 1481 项通过、18 忽略，Clippy 与格式通过；隔离 Bash/Zsh、两个关闭顺序及外部连接通过。随后 r.22 三包及两个更新源摘要通过，Windows 测试条件修正后 Windows/Linux 检查通过。
- 结论：规格符合 通过；质量规范 通过。
- 问题：[规格] Important 前台任务漏确认 | 处置: 本轮修复
- 问题：[质量] Important 会话残留 | 处置: 本轮修复
- 问题：[质量] Minor 末标签断言不足 | 处置: 本轮修复
- 风险/待办：GUI 确认、真实更新安装与其他环境仍需复验。

### 历史审查摘要（2026-12-25 14:20 至 20:19）
- 14:20–15:11：由 tmux 单项扩展为个人开发总 Case。原生远端排除、标题与布局经探针核对；当时规格通过、质量因工具链缺失及待审差异未通过。早期同步已分批提交；Rust 验证由次日补齐，fish 和 GUI 边界仍见 T6。
- 16:38–17:43：托管 runner 排队取消后更换 Intel 主机，r.6（51750263123）发布成功；r.7（51758642353）验证数字构建号 0.3.1030.7，修正 r.4 比较问题。未公证，旧 Intel 双桌面构建不再是当前目标。
- 20:19：修复 Finder 路径与 Windows ConPTY 启动，Windows 原生 check 和 PTY 18+12+2 项通过，bash/zsh 语法通过；未替代 GUI/SSH 实测。历史详情可由本 Case 在本轮修改前的 Git 版本追溯。
