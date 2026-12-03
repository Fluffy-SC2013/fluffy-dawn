# 贡献指南

感谢你愿意改进 fluffy-dawn（DAWN）。本指南说明开发环境、分支、Commit、Pull Request、测试与文档约定。提交贡献即表示你同意以 [MIT](LICENSE) 许可发布。

> 参与本项目即表示你同意遵守 [行为准则](CODE_OF_CONDUCT.md)。安全问题请走 [安全策略](SECURITY.md)，不要在公开 Issue 中披露。

---

## 1. 先读什么

- [README.md](README.md)：当前可用功能与运行方式
- [docs/design/](docs/design/)：产品、播放集、`.scp`、主题、架构与 UI 设计
- [AGENTS.md](AGENTS.md)：AI/自动化协作时的项目上下文约定（如适用）

设计文档包含尚未实现的目标；**当前可用范围以 README 的“当前功能”章节为准**。

---

## 2. 当前范围

DAWN 是 Windows 10/11 x64 的早期预览版：

- 已实现：本地内容管理、区域存档扫描、原生 `.package` 安装/移除、`.scp` 元数据、主题与 zh-CN/en-US 切换。
- 播放集：支持按实例新建、克隆、查看详情、编辑和删除配方；只更新 `.scp` 元数据，不部署或切换游戏文件。
- SDK 0.1.1 已接入：SCMOD 校验/基础安装与展示媒体、声明依赖/冲突检查、存档元数据、直接游戏启动。
- 未实现：自动依赖求解、完整资源冲突扫描、播放集切换、存档编辑/备份、在线目录；地图优先加载命名和存档族部署暂不支持。
- 格式、依赖与存档深度读写由 `openscp-sdk` 适配层提供；UI 不解析 DBPF/EGB/SCMOD 二进制。

请在 Issue/PR 中明确区分“设计目标”和“本次实现”，不要把设计文档中的未来能力写成已完成。

---

## 3. 开发环境

| 要求 | 说明 |
|---|---|
| 操作系统 | Windows 10/11 x64 |
| Rust | stable，edition 2024（MSRV 见 `Cargo.toml`） |
| 构建工具 | Visual Studio 2022（MSVC）与 Windows SDK |
| UI | `gpui-ce 0.3.0` + `gpui_ce_platform 0.3.0`（固定版本） |
| 网络 | 首次构建需要拉取 Cargo 依赖；GPUI 编译耗时取决于硬件与缓存 |

```bash
cargo run -p dawn
```

首次构建会编译 GPUI 及相关依赖，可能需要数分钟。

### 3.1 仓库结构

```text
apps/dawn/                 可执行入口、窗口与组合根
crates/dawn-domain/        领域模型与纯规则
crates/dawn-theme/         颜色/间距/字号/动效 token
crates/dawn-store/         本地设置与持久化
crates/dawn-scp/           .scp JSON 索引 codec
crates/dawn-platform/      Windows 路径、注册表、进程、游戏/存档扫描
crates/dawn-sdk/           openscp-sdk 适配边界（分发/存档/启动）
crates/dawn-app/           用例编排、安装/移除、状态
crates/dawn-ui/            GPUI 视图、组件、i18n
docs/design/               设计文档
```

---

## 4. 开发流程

1. **先开 Issue**（缺陷除外可先复现）：说明问题、期望行为和影响范围。
2. **Fork / 新建分支**：不要直接向 `master` 推送。
3. **小步提交**：一个 Commit 只做一件逻辑上的事；格式化、重构、功能分开。
4. **本地验证**：见 §7。
5. **发起 PR**：填写 `.github/PULL_REQUEST_TEMPLATE.md`，关联 Issue。
6. **评审与合并**：至少 1 名维护者批准，CI/检查通过，对话解决。
7. **合并方式**：默认 **Squash and merge**，PR 标题即最终提交标题；维护者可对整理好的提交使用 rebase。

### 4.1 分支命名

从最新的 `master` 创建：

```text
feat/<short-topic>       新功能
fix/<short-topic>        缺陷修复
refactor/<short-topic>   重构
perf/<short-topic>       性能
test/<short-topic>       测试
docs/<short-topic>       文档
build/<short-topic>      构建/打包
ci/<short-topic>         CI
chore/<short-topic>      维护
```

示例：`feat/scp-native-origin`、`fix/ui-theme-refresh`、`docs/contributing`。

---

## 5. Commit 规范

采用 [Conventional Commits 1.0.0](https://www.conventionalcommits.org/)：

```text
<type>(<scope>): <subject>

<body>

<footer>
```

### 5.1 标题

```text
feat(scp): record native package origin and install paths
fix(ui): keep title bar controls visible after theme switch
docs(contributing): define commit and pull request conventions
```

- 使用英文、祈使语气、全小写开头（专有名词除外）。
- 不超过 72 个字符；结尾不加句号。
- 冒号后保留一个空格。
- PR 的 squash 标题必须与最终提交标题一致。

### 5.2 类型

| 类型 | 用途 |
|---|---|
| `feat` | 用户可见的新功能 |
| `fix` | 缺陷修复 |
| `refactor` | 不改变行为的重构 |
| `perf` | 性能优化 |
| `test` | 测试新增/调整 |
| `docs` | 文档 |
| `style` | 仅格式/空白/排序，不改变逻辑 |
| `build` | 构建、依赖、打包、图标/清单 |
| `ci` | CI 配置 |
| `chore` | 维护性杂项 |
| `revert` | 回滚某次提交 |

### 5.3 Scope

使用受影响的主要区域，保持短小：

`app`、`ui`、`theme`、`scp`、`store`、`platform`、`sdk`、`domain`、`content`、`i18n`、`windows`、`docs`、`ci`。

示例：

```text
feat(scp): add generation-based manifest commit
fix(i18n): keep English labels within the settings row
build(windows): embed the launcher icon and manifest
test(scp): isolate roundtrip directories for parallel runs
```

### 5.4 Body 与 Footer

- Body 说明 **为什么** 改、行为差异、风险与回滚方式；每行建议不超过 72 字符。
- 关联 Issue：`Closes #123`、`Fixes #123`、`Refs #456`。
- 破坏性变更：标题加 `!` 或 Footer 写 `BREAKING CHANGE: ...`。
- 不要用 Body 粘贴整段 diff 或无上下文的工具日志。

### 5.5 规则

- 一个 Commit 一个逻辑变更；不要在同一提交里混合格式化与行为修改。
- 不要提交 `target/`、`tmp/`、`.context/`、日志、绝对路径、密钥或 EA 凭据。
- 不要提交游戏原始包、专有资产或用户存档。
- 不要用 `--no-verify` 跳过检查；不要 force push `master`；不要改写已推送的提交。
- 如果使用 AI 辅助，提交者必须理解并能解释全部改动，对结果负责。

---

## 6. Pull Request 规范

### 6.1 发起前

- 从最新 `master` 分支开发；一个 PR 只解决一个问题。
- 尽量控制在可评审的规模（建议 ≤ 400 行有效 diff）；过大时拆分。
- 运行 §7 的相关检查，并保留真实结果，不粘贴未运行的结果。
- UI 变更附深/浅主题截图；涉及语言切换的附 zh-CN/en-US 截图。
- 涉及 `.scp`、库存、主题 token、i18n 的变更，在描述中写清兼容性影响。

### 6.2 标题与描述

- 标题：`<type>(<scope>): <subject>`，与最终 squash 提交一致。
- 使用 PR 模板，包含：摘要、关联 Issue、变更类型、具体改动、验证、截图、风险与回滚、检查清单。
- 未完成的 PR 请使用 Draft；不要用“待补测试”作为可合并状态。

### 6.3 评审与合并

- 至少 1 名维护者批准。
- 检查必须通过；新增失败需要解释或先修复。
- 所有 review conversation 必须解决或有明确结论。
- 分支需与目标分支保持可合并；冲突由作者解决。
- 默认 **Squash and merge**；删除已合并分支。
- 维护者可以直接推送 `master` 的范围仅限发布/紧急修复；普通改动走 PR。

### 6.4 PR 检查清单

见 [.github/PULL_REQUEST_TEMPLATE.md](.github/PULL_REQUEST_TEMPLATE.md)。重点：

- 未提交被忽略路径或敏感数据；
- 行为变化已同步文档；
- 写文件操作有路径边界与回滚；
- 新增 UI 文案同时有 zh-CN/en-US；
- 新增颜色/尺寸来自 `dawn-theme` token；
- 未在测试中启动游戏或修改真实存档。

---

## 7. 测试与验证

### 7.1 必跑基线

```bash
cargo fmt --all --check
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p dawn-app -p dawn-store -p dawn-theme -p dawn-scp -p dawn-platform
```

UI 相关变更建议额外运行：

```bash
cargo test -p dawn-ui
```

### 7.2 手动 UI 检查

- 1024×680 最小窗口与默认窗口；
- 深色/浅色主题、强调色切换、减少动画；
- zh-CN/en-US 切换，长文本不溢出；
- 原生 `.package` 安装/移除 Toast、目标目录校验、同名文件拒绝；
- `.scp` 状态在设置/诊断中可读，重启后不丢；
- 游戏运行时写操作被阻断。

### 7.3 游戏与存档安全

- 不启动游戏；真实游戏/存档验收由项目所有者执行。
- 不提交专有游戏文件；测试使用合成 `.scmod`、合成存档目录与临时目录。
- 测试临时目录放在仓库 `tmp/<task>-<date>/`，不要使用系统临时目录。
- 不要在测试中改动真实 `SimCityData` 或存档，除非明确获得授权并说明回滚方式。

---

## 8. 代码与设计约定

- **Rust**：edition 2024；先 `fmt` 再 `clippy -D warnings`；错误使用 `thiserror`，不吞掉 cause。
- **领域边界**：`dawn-domain` 保持纯逻辑；UI 不直接解析 DBPF/EGB/SCMOD；SDK 类型不泄漏到 UI。
- **UI token**：颜色、间距、字号、圆角、动效使用 `dawn-theme` token；不硬编码颜色或尺寸。
- **i18n**：所有用户可见文案同时维护 zh-CN 与 en-US；错误码与文案分离。
- **文件写入**：先校验路径边界；暂存/临时文件；回读或回滚；不静默覆盖未登记文件。
- **`.scp`**：schema 变化必须更新 [docs/design/scp.md](docs/design/scp.md)；不兼容变更提升 `format_version` 并提供迁移/拒绝策略；补充 roundtrip 与哈希篡改测试。
- **原生 package**：使用 `local.<sha256>` 本地身份，不伪造 SCMOD ID；依赖/冲突未知时显示未知，不声称已满足。
- **主题**：任何新增强调色/主题 token 都要跑对比度测试；默认保持 DAWN Blue/OpenSCP 蓝的连续性。

---

## 9. Issue 规范

- **Bug**：使用 Bug report 模板；提供版本/提交、Windows 版本、复现步骤、期望/实际、日志与截图（脱敏）。
- **功能**：使用 Feature request 模板；说明要解决的问题、使用场景、建议方案与替代方案。
- **文档**：使用 Documentation 模板；标注文件/章节与建议修改。
- **提问**：使用 Question 模板；先查 README/docs/已有 Issue。
- **安全**：不要公开；按 [SECURITY.md](SECURITY.md) 私密报告。

不要在 Issue 中粘贴 EA 令牌、账号凭据、完整用户路径或专有游戏文件。

---

## 10. 许可与行为

- 贡献以 [MIT](LICENSE) 发布。
- 参与即表示同意 [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)。
- 对行为准则的举报请通过 GitHub 私信维护者 `@FluffyChi-Xing`，不要公开讨论个人事件。

---

## 11. 维护者清单

合并前维护者确认：

- [ ] PR 标题/最终 squash 标题符合 Conventional Commits
- [ ] 变更范围与 Issue 一致，没有无关改动
- [ ] 相关测试/手动检查有真实记录
- [ ] 未提交敏感数据、游戏文件或被忽略路径
- [ ] 文档、`.scp` schema、i18n、主题 token 已同步
- [ ] 合并后删除分支，并在需要时更新路线图/发布说明
