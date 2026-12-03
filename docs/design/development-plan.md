# fluffy-dawn 开发计划

- 日期：2026-12-03
- 状态：执行计划，未开工
- 顺序原则：**后端基础 → SDK 接口封装 → SQLite 数据库设计 → 前端 UI 开发**
- 相关文档：[产品篇](overview.md) · [播放集设计](playsets.md) · [技术架构](architecture.md) · [主题与配色](theme.md) · [界面与交互](ui.md)

> 2026-12-03 进度：P0 已完成（workspace、`dawn-theme`、GPUI Windows Spike）；P1 的领域模型、游戏/包/存档只读扫描、主题 token 已完成；`.scp` codec、显式同步与原生 package 兼容安装/移除已提前实现（SCMOD 安装事务接入待 SDK）；P2–P4 其余未开始。为提前验证 Windows/GPUI 路径，先构建了一个无 SDK 的只读管理预览版；它不改变后续 SDK 优先的集成顺序。

---

## 1. 计划原则

1. **严格按依赖顺序推进**：没有稳定的领域模型和端口，不做 SDK 适配；没有稳定的 SDK 合同和库存接口，不做数据库；没有可测试的 Store，不做完整 UI。
2. **管理优先，启动后置**：本计划只覆盖“不启动游戏也能完成”的管理闭环；`LaunchProvider` 不在本计划内。
3. **每一阶段有出口闸门**：出口条件不满足不进入下一阶段；可以并行做技术 Spike，但不能用 Spike 代替验收。
4. **先纯函数，后 IO**：领域规则、包集合差异、兼容报告、主题对比度都先做成无 IO 的纯函数并测试。
5. **所有写操作可回滚**：事务日志先于数据库落地；数据库设计必须能承载部署/恢复/回滚记录。
6. **UI 不解析二进制、不直连 SQLite、不硬编码颜色**：UI 只依赖 `dawn-app` 用例与 `dawn-theme` token。

---

## 2. 总览

| 阶段 | 内容 | 预估（单人） | 主要产物 |
|---|---|---|---|
| **P0** | 项目基线、日志/错误/配置、GPUI 风险 Spike | 3–5 天 | 可编译 workspace、CI、可运行空窗口 |
| **P1** | 后端基础：领域模型、端口、Windows 平台、游戏检测、存档扫描、事务骨架、主题 token | 8–10 天 | 无 UI 可测试的核心库 |
| **P2** | `dawn-sdk`：SCMOD/存档接口封装、错误映射、fixture | 7–10 天 | 独立消费 SDK 的适配层 |
| **P3** | SQLite 数据库 + `.scp` 索引 + 原生 package 兼容：schema、迁移、Store/Repository、恢复 | 5–7 天 | 可持久化库存、部署记录、`.scp` 镜像与历史 Mod 管理 |
| **P4** | 前端 UI：主题系统、壳、组件、页面、核心流程 | 15–20 天 | 可操作的管理界面 |
| **P5** | 联调、故障注入、性能、打包 | 5–7 天 | 管理 MVP 可交付 |

**总计约 8–10 周**（1 名熟悉 Rust 的开发者；GPUI/SDK 风险按 M0 Spike 结果调整）。

```text
P0 基线
  ↓
P1 后端基础 ──────────────┐
  ↓                       │
P2 SDK 封装               │（P2/P3 在接口冻结后可短时并行）
  ↓                       │
P3 SQLite 设计 ───────────┘
  ↓
P4 UI 开发
  ↓
P5 联调验收
```

---

## 3. P0：项目基线（3–5 天）

**目标：** 建立可编译、可测试、可扩展的 Rust workspace；把 GPUI 与 IME 风险提前暴露。

| 任务 | 内容 | 出口 |
|---|---|---|
| B0.1 workspace | 创建 `apps/dawn`、`dawn-domain`、`dawn-app`、`dawn-store`、`dawn-platform`、`dawn-sdk`、`dawn-theme`、`dawn-ui`；统一 edition/版本 | `cargo check --workspace` 通过 |
| B0.2 工具链与 CI | `rust-toolchain.toml` 固定版本；fmt、clippy `-D warnings`、test；Windows x64 CI | CI 全绿 |
| B0.3 错误与诊断 | `Diagnostic`、稳定 code、stage、severity、cause；i18n key 约定 | 单测覆盖序列化/映射 |
| B0.4 配置 | `settings.json` schema v1、原子写入、未知字段保留、非法值回退 | 读/写/迁移测试 |
| B0.5 日志 | `tracing` JSONL、轮转、路径归一化、操作 ID | 日志文件可生成、脱敏 |
| B0.6 临时目录约束 | 测试/草稿统一 `tmp/<task>-<date>/`；禁止 `std::env::temp_dir()` | 代码审查 + clippy 自定义规则（可后补） |
| B0.7 GPUI Spike（时间盒 3 天） | 空窗口、中文渲染、IME 输入、DPI/缩放、主题切换、打包 | 结论写入 `docs/spikes/`；有明确规避方案 |

**P0 出口条件：**

- workspace 可编译，CI 可跑。
- 空窗口在 Windows 启动；中文文本正常显示；中文输入法可输入并有候选窗行为结论。
- 主题切换 Demo 不重启窗口；颜色来自 token。
- 若 GPUI IME 不可用：记录具体限制、社区组件评估（`gpui-component`/`gpui-kit`）与备选方案，不阻塞 P1–P3。

---

## 4. P1：后端基础（8–10 天）

**目标：** 在没有 UI、没有数据库、没有真实游戏的情况下，把领域模型、规则、平台探测和只读扫描做对。

### 4.1 领域模型与规则

| 任务 | 内容 | 关键验收 |
|---|---|---|
| B1.1 领域类型 | `GameInstallation`、`GameEnvironment`、`ModLibraryEntry`、`Playset`、`PlaysetMember`、`PackageSet`、`PackageEntry`、`Deployment`、`SaveRegion`、`SaveCity`、`UnmanagedPackage` | 与架构篇 §5 一致；不可变类型/ID 明确 |
| B1.2 包集合 | `PackageSetHash`、排序、差异（add/replace/remove）、多所有者（共享运行库） | 顺序无关；相同输入稳定哈希；proptest |
| B1.3 播放集规则 | 同播放集一个 Mod 一个版本；禁用/移除/删除三态；合并/排除差异 | 纯函数；冲突/歧义返回结构化结果 |
| B1.4 风险与备份 | 存档关联置信度、移除风险、默认备份策略、保留策略 | 已知/可能/未知不被混淆 |
| B1.5 兼容报告 | 缺失依赖、版本冲突、资源重叠、构建未知、存档移除风险；安全修复选择 | 只产出“可安全自动修复”清单 |

### 4.2 端口与平台

| 任务 | 内容 | 关键验收 |
|---|---|---|
| B1.6 端口 | `InventoryPort`、`GameProbePort`、`ProcessPort`、`FileSystemPort`、`ClockPort`、`ScmodPort`、`SavePort`、`DiagnosticSink` | 端口窄接口；domain 不依赖 Windows/GPUI/SDK |
| B1.7 Windows 平台 | Known Folder、注册表 32/64、进程枚举、路径安全（链接/保留名/ADS）、可写性、单实例 | 平台层单测 + 手动验证 |
| B1.8 游戏检测 | Maxis/Origin 注册表、默认路径、目录签名、exe 版本、产品集、构建目录 | 检测结果含证据；未知构建可解释 |
| B1.9 存档扫描 | 区域目录、`MetaData` JSON、城市槽位、state 文件、`.mfs`、健康状态、惰性指纹 | 只读；损坏/缺失有具体诊断 |
| B1.10 事务骨架 | 状态机、JSONL journal、暂存策略、取消/进度、恢复入口 | 故障注入：每个阶段失败可回到一致状态 |

### 4.3 主题基础（纯 Rust）

| 任务 | 内容 | 关键验收 |
|---|---|---|
| B1.11 `dawn-theme` token | OpenSCP 浅/深 token；默认 `#0878FE`；语义 token 完整 | 与 `theme.md` 一致 |
| B1.12 强调色 | 预设 + 自定义 HEX；OKLCH/HSL 派生；对比度自动调整 | WCAG 测试通过；属性测试 |
| B1.13 主题解析 | `ThemeSettings + system_look → ResolvedTheme`；确定性 | 快照测试；无 IO |

**P1 出口条件：**

- `dawn-domain`/`dawn-app` 可在无 GPUI、无 SQLite、无真实游戏下运行全部单测与故障注入。
- 游戏检测、存档扫描、包集合差异、主题对比度均有测试。
- 没有任何写游戏目录的代码路径（本阶段只读）。

---

## 5. P2：SDK 接口封装（7–10 天）

**目标：** 把 `openscp-sdk` / 当前 `scmod` crate 的能力封装成稳定、可测试的 `dawn-sdk`，让上层不感知 SDK 具体类型。

| 任务 | 内容 | 关键验收 |
|---|---|---|
| S1 端口实现 | 实现 `ScmodPort`/`SavePort`；Domain 类型转换；错误映射 | UI/app 不出现 SDK 类型 |
| S2 SCMOD 读取 | `preview`、完整 `verify`、文件流复制、限制/预算/取消/进度 | 合成 `.scmod` 全部通过；坏容器/超限有稳定 code |
| S3 依赖/冲突 | 转交 SDK 求解；未交付时只返回 `unsupported`，不伪造结果 | 缺失依赖/冲突/未知构建可解释 |
| S4 存档适配 | 存档识别、文件族检查、指纹；EGB 读写按 SDK 能力 feature-gated | JSON 元数据 + 文件层可用；EGB 深度读写明确标注未支持 |
| S5 fixture | 合成 `.scmod`、合成存档目录；消费者测试脱离 OpenSCP/Tauri | 同一 fixture 结果稳定；无源码树依赖 |
| S6 版本策略 | 固定 `openscp-sdk`/`scmod` 版本；feature 矩阵；升级检查清单 | `Cargo.toml` 锁定；SDK 升级回归通过 |

**P2 出口条件：**

- `dawn-sdk` 可独立编译、独立测试；不依赖 `dawn-store`/`dawn-ui`。
- 所有 SDK 错误保留原始 code/phase/path/cause，并映射为 Dawn 诊断。
- 未实现能力返回 `unsupported`，不静默降级为文件复制。

---

## 6. P3：SQLite 数据库设计（5–7 天）

**目标：** 用 SQLite 承载库存、播放集、部署、存档关联与事务记录；实现 `InventoryPort`；同时完成游戏侧 `.scp` 索引与对账。

| 任务 | 内容 | 关键验收 |
|---|---|---|
| D1 schema v1 | `installations`、`playsets`、`mod_library`、`playset_mods`、`mod_files`、`deployments`、`deployment_files`、`saves`、`save_backups`、`save_associations`、`unmanaged_packages`、`transactions`；用户偏好仍用 `settings.json` | 与架构篇 §6 一致；外键/唯一索引生效 |
| D2 迁移 | `user_version` 迁移；从空库到 v1；备份/失败不破坏旧库 | 迁移测试；重复执行幂等 |
| D3 Store/Repository | 各聚合的读写 API；单写者；WAL；busy_timeout | 并发读、串行写测试 |
| D4 一致性 | DB 与文件系统 reconcile；内容库引用计数；部署/备份生命周期；未使用内容清理 | 缺失/修改/孤立记录可诊断 |
| D5 恢复 | 事务表 + journal 对账；启动恢复查询；不自动猜状态 | 故障注入后继续/回滚正确 |
| D6 测试 | 临时 DB、迁移、回滚、引用完整性、崩溃后一致性 | `cargo test -p dawn-store` 全绿 |
| D7 `.scp` 索引 | `dawn-scp`：manifest/installed/playset JSON、generation、SHA-256、原子提交、读取校验 | 合成目录 roundtrip、哈希篡改、路径/ID 拒绝；安装事务后同步 |
| D8 原生 package 兼容 | 源文件+用户目标文件夹、复制校验、`local.<sha256>`、`origin=native-package`、Toast、移除备份 | 安装/移除实机通过；无依赖求解；同名不覆盖 |

**P3 出口条件：**

- `InventoryPort` 的完整实现通过用例测试。
- schema 能表达内容库多版本、播放集成员、活动播放集、部署历史、存档关联、事务恢复。
- `.scp` 可写入/读取/校验，且与 DB 对账状态明确（in_sync / scp_only / db_only / drift）。
- 数据库迁移失败不会破坏已有数据；备份策略明确。
- 不在 SQLite 中保存完整存档内容或游戏文件。

---

## 7. P4：前端 UI 开发（15–20 天）

**目标：** 在稳定的 app/Store 之上实现可操作的 GPUI 界面；主题默认 OpenSCP 蓝，支持即时强调色切换。

### 7.1 主题与壳

| 任务 | 内容 | 关键验收 |
|---|---|---|
| U1 主题接入 | `dawn-theme` → GPUI token；全局 Theme；运行时切换；设置持久化 | 切换不重启；首帧 ≤16ms；无硬编码颜色 |
| U2 应用壳 | 侧栏、页面路由、标题栏（或原生回退）、任务中心、Toast/Banner | 1024×680 可用；键盘可达 |
| U3 i18n/IME | zh-CN/en-US；输入法组合保护；字体回退；缩放 | 中文输入、候选窗、失焦提交 |
| U4 外观设置 | 深/浅/跟随系统；强调色预设 + 自定义 HEX；预览；恢复默认 | 对比度检查、错误提示、即时预览 |

### 7.2 组件与页面

| 任务 | 内容 | 关键验收 |
|---|---|---|
| U5 组件库 | Button、Switch、Card、ListRow、Chip、Banner、Dialog、Drawer、Progress、Tabs、Search、Select、DropZone、CompatReport、DiffList、Timeline | 统一 token；无障碍名称；键盘操作 |
| U6 页面 | 首页、模组、存档、播放集、诊断、设置；内容库占位 | 空状态/加载/错误完整；不显示假数据 |
| U7 安装向导 | 检查 → 计划 → 安装 → 完成；目标播放集；活动/非活动分支 | 失败保留步骤；取消一致 |
| U8 存档流程 | 扫描、区域详情、备份、恢复、导入、导出、时间线 | 区域级单位；恢复前自动备份 |
| U9 播放集流程 | 列表、详情、启停、版本选择、切换预览、合并/排除、兼容报告、安全修复 | 三态语义清晰；预览准确 |
| U10 诊断 | 健康检查、部署历史、日志、恢复入口、诊断包 | 错误可定位、可复制、可导出 |

**P4 出口条件：**

- 使用 mock 数据可完整走通 UI；接入真实 Store 后不改变交互。
- 主题切换不丢状态、不闪烁、不重建窗口；所有颜色来自 `dawn-theme`。
- 中文/英文切换无布局溢出；IME 可用或有已记录的规避方案。
- 安装/切换/恢复的关键路径有明确风险提示与禁用态。

---

## 8. P5：联调与验收（5–7 天）

| 任务 | 内容 | 关键验收 |
|---|---|---|
| V1 管理闭环 | 导入 → 安装（活动/非活动播放集）→ 原生 package 安装/移除 → 启停 → 删除内容 → 备份/恢复 → 诊断 | 全程不启动游戏 |
| V2 故障注入 | 每个事务阶段失败、取消、崩溃、磁盘不足、文件占用 | 可继续/回滚；无半成品 |
| V3 性能 | 冷启动、列表、扫描、500 MB 包校验、1 GB 备份 | 达到架构篇 §13 预算 |
| V4 打包 | 安装包/便携 ZIP；`portable.flag`；卸载保留数据 | 干净机器可启动 |
| V5 真实夹具（可选） | 本机真实游戏目录只读测试、真实存档副本 | 不写游戏目录；用户验收 |

**P5 出口条件：**

- 管理 MVP 可交付：不依赖启动游戏，不依赖网络。
- 所有写操作有 journal；崩溃后可恢复。
- 文档、诊断、i18n、主题与实现一致。

---

## 9. 依赖与排期

| 依赖 | 说明 |
|---|---|
| P0 → P1 | workspace/CI/诊断/配置必须先稳定 |
| P1 → P2 | 领域类型与端口冻结后再写 SDK 适配 |
| P2 → P3 | SDK 错误/类型稳定后再设计持久化字段；D 可在接口冻结后与 S3/S4 并行 |
| P3 → P4 | Store/InventoryPort 可测试后再接 UI |
| P4 → P5 | UI 主流程完成后再联调 |

**可并行项：**

- P0 的 GPUI Spike 与 B0.1–B0.6 并行（时间盒 3 天）。
- P2 的 S2（SCMOD）与 S4（存档）可并行。
- P3 的 schema 评审可与 P2 后半段并行，但落库必须等 P2 接口冻结。
- P4 的 U1 主题与 U5 组件可先行；页面依赖 Store 用例。

**建议提交节奏：**

- 每个任务一个可回滚提交；提交信息用 Conventional Commits。
- 阶段出口合并为一个里程碑标签（如 `m0-backend`、`m1-store`、`m2-ui`）。
- 不把“UI 看起来能点”当作后端验收。

---

## 10. 完成定义（DoD）

每个任务完成必须满足：

1. 有单测或 fixture 测试；纯规则用 proptest。
2. 错误使用稳定 code + 结构化 detail，不拼接英文句子。
3. 所有写操作有事务/回滚或明确的只读声明。
4. 不新增 `std::env::temp_dir()`、不写死用户路径、不硬编码颜色/文案。
5. 相关设计文档同步更新（至少 `docs/design/` 对应章节）。
6. `fmt`、`clippy -D warnings`、目标 crate 测试通过。

---

## 11. 风险与缓解

| 风险 | 阶段 | 缓解 |
|---|---|---|
| GPUI 中文 IME 不可用 | P0/P4 | Spike 先行；社区组件评估；输入场景收敛；记录规避方案 |
| GPUI API 变动 | P0/P4 | 固定 commit；UI 隔离；核心不依赖 GPUI |
| `openscp-sdk` 延迟 | P2 | `dawn-sdk` 适配层；先用 `scmod`；未实现能力返回 `unsupported` |
| SDK 存档读写能力不足 | P2/P4 | 先文件层 + 元数据；EGB 读写 feature-gated；不伪造 |
| SQLite schema 反复 | P3 | 先冻结领域模型；迁移脚本；不把 UI 需求直接塞进 schema |
| 播放集/存档语义复杂 | P1/P4 | 三态、关联置信度、风险分级先纯函数测试；UI 只呈现 |
| 主题自定义色不可读 | P1/P4 | 自动调整 + WCAG 测试；无法满足时拒绝并提示 |
| UI 范围膨胀 | P4 | 严格按 P0/P1 范围；内容库/启动/在线目录不进本计划 |
| 写游戏目录权限/杀软 | P5 | 可写性检测、清晰错误、重试、不静默提权 |

---

## 12. 本计划不包含

- `LaunchProvider` 的实际拉起实现（EA App/直接拉起）——等待 OpenSCP 逆向结论，管理功能不阻塞。
- 在线内容目录、下载、更新检查。
- SDK 存档编辑（EGB 深度写入）。
- 启动器自动更新、协议唤起。
- 播放集分享/导入导出。
- GPU 玻璃/模糊等重特效。

这些属于后续里程碑（产品 M2/M3），不进入管理 MVP 的关键路径。

---

## 13. 与产品路线图的映射

| 产品里程碑 | 本计划阶段 |
|---|---|
| M0 技术验证 | P0 + P1 前半 + P2 前半 |
| M1 管理 MVP | P1 + P2 + P3 + P4 + P5 |
| M2 播放集与启动 | P4 的播放集 UI + 后续 `LaunchProvider` |
| M3 生态 | 在线目录、播放集分享、SDK 存档编辑、自更新 |
