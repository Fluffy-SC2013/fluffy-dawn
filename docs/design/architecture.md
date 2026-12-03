# fluffy-dawn 技术架构（前期设计）

- 日期：2026-12-03
- 状态：设计与早期实现（无 SDK 预览版已可运行）
- 相关文档：[产品篇](overview.md) · [播放集设计](playsets.md) · [主题与配色](theme.md) · [开发计划](development-plan.md) · [界面与交互](ui.md)

---

## 1. 目标、约束与设计前提

### 1.1 设计目标

1. **管理能力独立可用**：模组、存档、诊断、配置管理等全部能力不依赖启动游戏；启动是可选 Provider。
2. **安全第一**：任何写游戏目录或存档的操作都必须可计划、可回读、可回滚、可恢复。
3. **SDK 为格式权威**：`.scmod` 读写、存档读写、依赖/冲突诊断由 `openscp-sdk` 提供；Dawn 不自建二进制解析。
4. **可测试**：领域逻辑与 UI 分离；核心流程可在无游戏、无 GPUI 的环境下测试。
5. **Windows 优先、中文优先**：SimCity 2013 仅 Windows；zh-CN 为默认语言，en-US 同步维护。
6. **离线优先**：MVP 不依赖网络；联网能力（目录、更新）后置且显式触发。

### 1.2 硬约束

| 约束 | 说明 | 设计响应 |
|---|---|---|
| GPUI 处于 pre-1.0 | API 可能变动；Windows 使用 Win32 + DX11 + DirectWrite；IMEs 支持脆弱 | 固定 `gpui-ce` 版本（当前 0.3.0）；UI 隔离在 `dawn-ui`；M0 先做 IME/CJK Spike |
| `openscp-sdk` 尚未交付 | 当前只有 open-scp workspace 内的 `scmod` crate；存档 SDK 在规划 | `dawn-sdk` 适配层；先接 `scmod`，后切换到 SDK；UI 不直接依赖 |
| SimCity 无 Mod Loader | 所有 `.package` 全局加载，无法按实例隔离 | 内容库 + 播放集 + 事务式部署 |
| 包集合变更可能破坏存档绑定 | unit 索引随包集合变化 | 变更前备份、存档关联、风险提示、回滚 |
| 游戏安装目录可能不可写 | Program Files 权限 | 可写性检测、明确指引、不静默提权 |
| 启动拉起机制未定 | EA App / 直接拉起 | `LaunchProvider` 接口；不阻塞管理功能 |
| 存档内部格式未完全逆向 | EGB 只识别外层，内部未解析 | 只做扫描/备份/导入；编辑等 SDK |

### 1.3 非技术目标

不做账号系统、云同步、联机、资产编辑、游戏下载、DRM 绕过。启动 Provider 的具体拉起机制由 OpenSCP 侧逆向结论决定；若结论涉及授权绕过，则不纳入 Dawn。

---

## 2. 总体架构

### 2.1 分层

```text
┌─────────────────────────────── fluffy-dawn (GPUI) ───────────────────────────────┐
│  dawn-ui        视图、组件、主题、输入、路由、i18n 呈现                            │
│       │  typed actions / view model                                             │
│  dawn-app       应用服务：检测、扫描、安装、部署、备份、恢复、诊断、任务中心        │
│       │                                                                          │
│  dawn-domain    纯领域：模型、策略、计划器、状态机、差异计算、风险规则             │
│       │                                                                          │
│  ports (traits)                                                                  │
│   ├── dawn-store      SQLite 库存、部署记录、事务日志、设置                      │
│   ├── dawn-platform   Windows：路径、注册表、进程、权限、回收站、Known Folders    │
│   └── dawn-sdk        openscp-sdk 适配：SCMOD、存档、诊断码                      │
└───────────────────────────────┬──────────────────────────────────────────────────┘
                                │
                    ┌───────────┴───────────┐
                    │     openscp-sdk       │
                    │ scmod / save / dbpf   │
                    └───────────────────────┘
```

依赖方向：`dawn-ui → dawn-app → dawn-domain`；适配器实现 `dawn-domain`/`dawn-app` 定义的端口；`dawn-domain` 不依赖 GPUI、SQLite、Windows API 或 SDK 具体类型。

### 2.2 为什么拆成这些 crate

| crate | 职责 | 不负责 | 可测试性 |
|---|---|---|---|
| `dawn-domain` | 模型、包集合、安装计划、差异、风险、状态机 | IO、UI、SDK 类型 | 纯函数单测，无 IO |
| `dawn-theme` | 色板、语义 token、间距/字号/圆角/动效 token、强调色派生、WCAG 对比度 | GPUI、IO、系统设置 | 纯函数/快照/属性测试 |
| `dawn-app` | 用例编排、任务与取消、进度、事务执行、恢复 | 视图渲染 | 端口 mock 后可端到端测试 |
| `dawn-store` | SQLite schema、迁移、查询、事务 | 业务规则 | 临时 DB 测试 |
| `dawn-scp` | 游戏侧 `.scp` JSON 索引、generation、SHA-256、读取校验 | 游戏包部署、UI、SDK | 合成目录 roundtrip/篡改测试 |
| `dawn-platform` | Windows 集成 | 业务决策 | trait mock + 可选真机测试 |
| `dawn-sdk` | SDK 类型转换、错误映射、宿主上下文 | UI/存储 | 合成 fixture 消费测试 |
| `dawn-ui` | GPUI 视图与组件；`dawn-theme` token 映射 | 文件/格式逻辑、颜色计算 | 视图模型测试 + 冒烟 |
| `apps/dawn` | 组合根、CLI 参数、日志初始化、单实例 | 业务 | 手动/集成 |

未来可增加 `dawn-cli`（无 UI 的扫描/诊断/安装）而不改核心；这也是把核心与 GPUI 解耦的直接收益。

### 2.3 管理优先的架构体现

- `dawn-domain`、`dawn-app`、`dawn-store`、`dawn-sdk` 均不依赖 `dawn-platform::launch`。
- 启动能力放在 `dawn-platform::launch` 与 `dawn-app::launch_service`，通过 `LaunchProvider` 端口注入。
- 测试使用 `FakeLaunchProvider`；CI 不启动游戏。
- UI 在 Provider 不可用时隐藏/禁用启动按钮，其余页面完全可用。

---

## 3. 工程结构

### 3.1 建议目录

```text
fluffy-dawn/
├── Cargo.toml                  # workspace
├── rust-toolchain.toml         # 固定工具链
├── apps/
│   └── dawn/
│       ├── Cargo.toml
│       └── src/main.rs         # composition root
├── crates/
│   ├── dawn-domain/
│   ├── dawn-theme/
│   ├── dawn-app/
│   ├── dawn-store/
│   ├── dawn-scp/
│   ├── dawn-platform/
│   ├── dawn-sdk/
│   └── dawn-ui/
├── locales/
│   ├── zh-CN.json
│   └── en-US.json
├── assets/
│   ├── icons/
│   └── themes/
├── docs/
│   └── design/
└── tmp/                        # gitignored，测试/草稿/日志
```

### 3.2 Workspace 草案

```toml
[workspace]
resolver = "2"
members = [
  "apps/dawn",
  "crates/dawn-domain",
  "crates/dawn-theme",
  "crates/dawn-app",
  "crates/dawn-store",
  "crates/dawn-scp",
  "crates/dawn-platform",
  "crates/dawn-sdk",
  "crates/dawn-ui",
]

[workspace.package]
version = "0.1.0"
edition = "2024"
license = "MIT"
rust-version = "1.85"

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"
rusqlite = { version = "0.40", features = ["bundled"] }
sha2 = "0.10"
semver = "1"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "json"] }
flume = "0.11"
parking_lot = "0.12"
windows = { version = "0.61", features = ["Win32_Foundation", "Win32_System_Threading", "Win32_System_Diagnostics_ToolHelp", "Win32_UI_Shell", "Win32_System_Registry", "Win32_Storage_FileSystem"] }
trash = "5"

# 版本在 M0 锁定，不在设计期固定具体 commit
gpui = { package = "gpui-ce", version = "0.3.0" }
gpui_platform = { package = "gpui_ce_platform", version = "0.3.0" }
```

> 具体版本/commit 在 M0 的依赖基线中锁定；`<PIN>` 不允许浮动。

### 3.3 依赖策略

| 依赖 | 用途 | 策略 |
|---|---|---|
| `openscp-sdk` | SCMOD/存档/资源索引 | 优先 git + rev；联调期可用 path；feature：`distribution`、`save`、`resource-index` |
| `scmod`（过渡） | 当前唯一可用的 SCMOD codec | 仅 `dawn-sdk` 直接依赖；SDK 就绪后删除直接依赖 |
| `gpui` / `gpui_platform` | UI 与窗口 | 使用独立应用维护分支 `gpui-ce 0.3.0` + `gpui_ce_platform 0.3.0`（Win32/DirectX）；固定版本，升级需回归；不在业务 crate 中出现 |
| `gpui-component` / `gpui-kit`（评估） | 文本输入、IME、列表等 | M0 评估许可证、维护状态、IME 行为；必要时自研最小输入组件 |
| `rusqlite` | 本地库存 | bundled SQLite；WAL；单写者 |
| `dawn-scp` | 游戏侧 `.scp` 索引 | 自研纯 JSON；不依赖 SDK/GPUI；安装事务后写入 |
| `windows` | 注册表、进程、Known Folder、权限 | 只在 `dawn-platform` 使用 |
| `trash` | 回收站删除 | 用户显式删除存档/未管理文件时使用 |
| `rfd` | 原生文件/文件夹选择 | 仅在 `dawn-app`；debug 构建可用环境变量注入测试路径；正式构建走系统对话框 |
| `zip` | 存档包导入导出 | 若 SDK 不提供，仅用于 Dawn 自有存档包格式 |
| 颜色计算 | OKLCH/sRGB 转换、对比度 | 优先在 `dawn-theme` 内部实现；若引入 `palette` 等库，锁定版本并纳入对比度测试 |
| 异步运行时 | — | 不引入 Tokio；使用 GPUI executor + 专用阻塞工作线程 |

**禁止：** UI 依赖 `scmod`/`dbpf`/`egb` 类型；业务层直接调用 Windows API；任何 crate 使用 `std::env::temp_dir()` 作为暂存位置。

### 3.4 工具链

- `rust-toolchain.toml` 固定 stable（edition 2024，MSRV ≥ 1.85）。
- 若 GPUI 固定版本要求特定工具链，以对应发行说明为准，并在仓库中显式固定。
- CI 矩阵：Windows x64；后续可加 clippy/fmt/deny。

### 3.5 `dawn-ui` 内部结构

```text
crates/dawn-ui/src/
├── app.rs          # 根视图、导航、全局浮层、任务中心
├── views/          # home / mods / saves / playsets / library / diagnostics / settings
├── components/     # button / card / dialog / drawer / list / progress / toast ...
├── theme/          # 由 dawn-theme 提供 token；亮暗映射、强调色切换
├── i18n/           # locale 加载、key 查找、复数/格式化
└── model/          # view model、展示格式化、筛选状态
```

规则：

- 视图只接收只读快照与发送命令；不直接访问文件系统、SQLite 或 SDK。
- 长任务通过 `OperationHandle` 订阅进度，不阻塞渲染。
- 组件不包含业务判断；“是否允许安装”由 `dawn-app`/`dawn-domain` 决定。
- 所有颜色/字号/间距来自主题 token，禁止散落硬编码。

### 3.6 构建与分发

- 发布构建：`cargo build --release`（Windows x64；游戏本体为 x86，不要求 Dawn 同位数）。
- 安装包：WiX/NSIS 或 `cargo-packager`；同时提供便携 ZIP（配合 `portable.flag`）。
- 运行时无 WebView2/Node 依赖；资源（图标、字体、主题）随二进制分发。
- 代码签名与自动更新（P2）：签名清单 + 哈希 + 回滚；更新失败不破坏当前版本。
- 卸载默认保留用户数据（存档备份、内容库），由用户显式选择是否清理。

---

## 4. 运行时与线程模型

### 4.1 线程划分

| 线程/执行器 | 职责 | 禁止 |
|---|---|---|
| GPUI 主线程 | 渲染、输入、视图状态、短任务调度 | 阻塞 IO、哈希大文件、SQLite 长查询 |
| 应用工作线程 | 扫描、校验、安装、备份、恢复、进程监控 | 直接操作 GPUI 实体 |
| SQLite 访问 | 通过 `Store` 串行化，WAL，busy_timeout | 在 UI 线程长事务 |
| 游戏进程监控 | 等待进程退出、采样状态 | 写游戏目录 |

### 4.2 任务与进度

```rust
pub struct OperationId(pub u64);

pub struct OperationHandle {
    pub id: OperationId,
    pub events: flume::Receiver<ProgressEvent>,
    pub cancel: Arc<AtomicBool>,
}

pub enum ProgressEvent {
    StageChanged { stage: Stage, label_key: &'static str },
    Progress { done: u64, total: Option<u64>, unit: Unit },
    Warning(Diagnostic),
    Finished(OperationOutcome),
}
```

- UI 发起命令后立即返回 `OperationHandle`；视图订阅事件并合并刷新（≥ 30 Hz 节流）。
- 每个操作只允许一个取消点集合；取消后必须回到一致状态（未应用则清理暂存；已应用则走回滚）。
- 操作注册表由 `dawn-app::TaskCenter` 持有；同一游戏目录/播放集同一时间只允许一个写操作。

### 4.3 进程与文件锁

- 使用 Win32 Toolhelp32 / `windows` crate 枚举 `SimCity*.exe`，避免解析 `tasklist` 文本。
- 写操作前检查游戏进程；运行中直接阻断，返回 `dawn.game.running`。
- 每游戏目录维护 `dawn.lock`（JSON：pid、operation id、时间、非敏感路径）；启动时若发现锁：
  - 进程存在且 operation 未完成 → 提示等待/终止进程；
  - 进程不存在 → 进入恢复流程，不暴力删除锁。

---

## 5. 领域模型

### 5.1 核心类型（草案）

```rust
pub struct InstallationId(pub Uuid);
pub struct PlaysetId(pub Uuid);
pub struct DeploymentId(pub Uuid);
pub struct SaveRegionId(pub Uuid);

pub struct ModKey {
    pub id: ModId,          // 小写命名空间 ASCII，来自 SCMOD
    pub version: Version,   // SemVer
}

pub struct GameInstallation {
    pub id: InstallationId,
    pub root: PathBuf,          // 含 SimCityData
    pub data_dir: PathBuf,      // SimCityData
    pub exe: PathBuf,
    pub environment: GameEnvironment,
    pub detection: DetectionEvidence,
    pub active_playset: Option<PlaysetId>, // 每个安装最多一个活动播放集
}

pub struct GameEnvironment {
    pub game_id: String,        // "simcity-2013"
    pub platform: String,       // "windows-x86"
    pub build_id: BuildId,      // 检测成功或 Unknown
    pub products: BTreeSet<String>, // base / ep1 ...
    pub evidence: Vec<GameEvidence>,
}

pub struct Playset {
    pub id: PlaysetId,
    pub name: String,
    pub installation: InstallationId,
    pub members: Vec<PlaysetMember>,
    pub current_deployment: Option<DeploymentId>,
    pub launch: LaunchSettings,
    pub backup: BackupPolicy,
}

pub struct PlaysetMember {
    pub key: ModKey,
    pub enabled: bool,          // 启用状态属于播放集，不属于内容库
    pub added_at: Timestamp,
}

/// 全局内容库条目：同一 Mod 可有多个版本；播放集只引用，不拥有。
pub struct ModLibraryEntry {
    pub key: ModKey,
    pub manifest: ModManifest,      // Dawn 自己的领域类型，由 SDK 转换
    pub archive_sha256: Sha256,
    pub files: Vec<LibraryFile>,
    pub source: ModSource,          // LocalFile / Catalog / Imported
    pub added_at: Timestamp,
    pub health: LibraryHealth,
}

pub enum LibraryHealth {
    Available,
    MissingFiles,
    Modified,       // 文件哈希与清单不符
    Broken(String),
}

/// 播放集视角下的成员状态；同一内容在不同播放集可不同。
pub enum PlaysetModState {
    Enabled,
    Disabled,
    MissingContent,   // 引用的库条目缺失/损坏
    Broken(String),
}

/// 游戏目录中未登记的文件；没有 ModId，不参与依赖求解。
pub struct UnmanagedPackage {
    pub path: PathBuf,
    pub size: u64,
    pub mtime: Timestamp,
    pub sha256: Option<Sha256>, // 按需计算
}

pub struct PackageSet {
    pub hash: PackageSetHash,
    pub entries: Vec<PackageEntry>, // 按 install_name 排序
}

pub struct PackageEntry {
    pub install_name: String,
    pub sha256: Sha256,
    pub owners: Vec<PackageOwner>, // 同一字节可被多个模组/共享运行库引用
}

pub enum PackageOwner {
    Mod(ModKey),
    SharedRuntime(ModKey),
    Unmanaged,
}

pub struct Deployment {
    pub id: DeploymentId,
    pub playset: PlaysetId,
    pub package_set: PackageSet,
    pub state: DeploymentState,
    pub created_at: Timestamp,
    pub finished_at: Option<Timestamp>,
    pub plan: DeploymentPlan,
}

pub enum DeploymentState {
    Planned,
    Staged,
    Preflighted,
    Applying,
    Applied,
    Committed,
    RollingBack,
    RolledBack,
    Failed,
}

pub struct SaveRegion {
    pub id: SaveRegionId,
    pub root: PathBuf,
    pub region_guid: String,   // Games 下的目录名；其语义（区域/用户）待实机确认
    pub box_id: String,
    pub metadata: RegionMetadata,
    pub cities: Vec<SaveCity>,
    pub health: SaveHealth,
    pub updated_at: Option<Timestamp>,
    pub bytes: u64,
}

pub struct SaveCity {
    pub slot: String,           // 目录名，如 "1029"
    pub uid: u32,
    pub claimed: bool,
    pub template: Option<String>,
    pub resources: BTreeMap<String, serde_json::Value>, // 只读展示；未知字段保留
    pub state_files: Vec<StateFileRef>,
}

pub enum AssociationConfidence {
    Known,      // 部署窗口内，且未检测到外部包集合漂移
    Probable,   // 时间接近部署边界，或存在可解释漂移
    Unknown,    // 无部署历史/外部改动/无法判断
}
```

### 5.2 不变量

1. 同一播放集内，同一 `ModId` 只能有一个版本；内容库可以同时保留多个版本。
2. `PackageSetHash = SHA-256(canonical(entries: (install_name, sha256)))`；排序稳定、与文件系统枚举顺序无关。
3. `Deployment` 不可变；播放集只持有“当前部署”指针与历史列表。
4. 库存记录允许与文件系统不一致；不一致状态必须显式呈现，不能自动“修复”为看似正常。
5. 未管理包没有 `ModId`；禁止从 `OpenSCP_<hash>.package` 文件名反推模组身份。
6. 存档关联只是 Dawn 侧推断，不是游戏提供的事实；`Known` 也必须可解释并可追溯。
7. 共享运行库在同一播放集内唯一；从播放集移除模组时，只要 `PackageEntry.owners` 中仍有其它启用所有者，就保留该文件；删除内容库条目之前必须检查所有播放集引用。
8. 禁用、从播放集移除、删除内容是三件事：禁用保留成员关系；移除保留内容；删除内容必须无引用。
9. 每个游戏安装最多一个活动播放集；每次部署必须引用一个播放集，不能存在无主的包集合变更。

### 5.3 状态机

```text
安装/切换事务：
Planned → Staged → Preflighted → Applying → Applied → Committed
                                   │
                                   ├→ RollingBack → RolledBack
                                   └→ Failed（保留现场）

启动（可选）：
Unavailable ──┐
Available ────┼→ Starting → Running → Exited
Unknown ──────┘        └→ LaunchFailed
```

状态转换只能通过领域方法完成；每次转换写入事务日志，日志是崩溃恢复的唯一依据。

---

## 6. 数据存储

### 6.1 目录布局

默认（安装版 / release）：

```text
<用户选择的安装目录>\data\
├── config\
│   └── settings.json
├── data\
│   └── dawn.db
├── content\
│   ├── packages\OpenSCP_<sha256>.package
│   └── scmod\OpenSCP_<sha256>.scmod
├── backups\
│   ├── saves\<region-guid>\<timestamp>-<reason>\
│   └── packages\<sha256>.package
├── staging\<operation-id>\
├── logs\dawn-YYYYMMDD.jsonl
└── diagnostics\
```

直接运行 debug exe 且无标记时使用 `%LOCALAPPDATA%\FluffyDawn`。exe 旁存在 `installed.flag` 或 `portable.flag` 时，即使是 debug 构建也使用 `<exe 所在目录>\data`。release 构建默认使用该目录，不依赖安装器类型。所有路径以 exe 位置为准，不随快捷方式的工作目录改变。

安装器必须确保 data 子目录可写，升级及默认卸载保留用户数据；不得因写入失败静默切换到 AppData。现已提供 MSI 脚本 `scripts/build-msi.ps1`（NSIS 尚未提供），打包约定见[数据目录说明](../testing/data-directory.md)。

游戏根目录额外维护：

```text
<game root>/.scp/
├── manifest.json
├── installed.json
└── playsets/<id>.json
```

`.scp` 是启动器管理的安装/依赖/播放集索引，放在游戏根目录而不是 `SimCityData` 内，避免游戏把它当作资源。详见 [.scp 元数据](scp.md)。

原则：

- 游戏目录只放部署后的 `.package`、`.scp` 元数据与必要的锁/临时文件；不放数据库、缓存、日志。
- 内容库按 SHA-256 去重；包文件不可变。
- 暂存目录由宿主显式提供；不使用 `std::env::temp_dir()`（与 OpenSCP 的 tmp 约束一致）。
- 备份与内容库都记录引用关系；GC 只清理无引用且超过保留期的对象。

### 6.2 SQLite schema（草案）

```sql
PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;
PRAGMA user_version = 1;

CREATE TABLE installations (
  id TEXT PRIMARY KEY,
  root TEXT NOT NULL,
  data_dir TEXT NOT NULL,
  exe TEXT NOT NULL,
  build_id TEXT,
  products_json TEXT NOT NULL,
  evidence_json TEXT NOT NULL,
  last_seen_at INTEGER NOT NULL
);

CREATE TABLE playsets (
  id TEXT PRIMARY KEY,
  installation_id TEXT NOT NULL REFERENCES installations(id),
  name TEXT NOT NULL,
  is_active INTEGER NOT NULL DEFAULT 0, -- 每个安装最多一个活动播放集
  current_deployment_id TEXT,           -- 当前物化部署；部署记录为权威
  launch_json TEXT NOT NULL,
  backup_json TEXT NOT NULL,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL
);
CREATE UNIQUE INDEX one_active_playset
  ON playsets (installation_id) WHERE is_active = 1;

-- 全局内容库：同一 Mod 可有多版本；同版本不同字节拒绝入库
CREATE TABLE mod_library (
  id INTEGER PRIMARY KEY,
  mod_id TEXT NOT NULL,
  version TEXT NOT NULL,
  name_json TEXT NOT NULL,
  manifest_json TEXT NOT NULL,
  archive_sha256 TEXT NOT NULL,
  archive_path TEXT,
  source TEXT NOT NULL,
  installed_at INTEGER NOT NULL,
  health TEXT NOT NULL,
  UNIQUE (mod_id, version)
);

-- 播放集成员：启用状态属于播放集，不属于内容库
-- mod_id 从 mod_library 冗余，用于“同一播放集一个版本”的唯一约束
CREATE TABLE playset_mods (
  playset_id TEXT NOT NULL REFERENCES playsets(id) ON DELETE CASCADE,
  mod_pk INTEGER NOT NULL REFERENCES mod_library(id),
  mod_id TEXT NOT NULL,
  enabled INTEGER NOT NULL DEFAULT 1,
  added_at INTEGER NOT NULL,
  PRIMARY KEY (playset_id, mod_pk),
  UNIQUE (playset_id, mod_id)
);

CREATE TABLE mod_files (
  id INTEGER PRIMARY KEY,
  mod_pk INTEGER NOT NULL REFERENCES mod_library(id) ON DELETE CASCADE,
  release_path TEXT NOT NULL,
  install_name TEXT NOT NULL,
  install_path TEXT NOT NULL,
  sha256 TEXT NOT NULL,
  size INTEGER NOT NULL,
  kind TEXT NOT NULL,
  role TEXT NOT NULL,
  target TEXT NOT NULL,
  shared_runtime INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE deployments (
  id TEXT PRIMARY KEY,
  playset_id TEXT NOT NULL REFERENCES playsets(id),
  package_set_hash TEXT NOT NULL,
  state TEXT NOT NULL,
  plan_json TEXT NOT NULL,
  created_at INTEGER NOT NULL,
  finished_at INTEGER
);

CREATE TABLE deployment_files (
  id INTEGER PRIMARY KEY,
  deployment_id TEXT NOT NULL REFERENCES deployments(id) ON DELETE CASCADE,
  install_name TEXT NOT NULL,
  install_path TEXT NOT NULL,
  action TEXT NOT NULL,            -- add/replace/remove
  new_sha256 TEXT,
  previous_sha256 TEXT,
  backup_path TEXT
);

CREATE TABLE saves (
  id TEXT PRIMARY KEY,
  region_guid TEXT NOT NULL,
  box_id TEXT NOT NULL,
  root_path TEXT NOT NULL,
  region_template TEXT,
  updated_at INTEGER,
  bytes INTEGER NOT NULL,
  fingerprint TEXT,
  health TEXT NOT NULL,
  last_scan_at INTEGER NOT NULL,
  UNIQUE (region_guid, box_id)
);

CREATE TABLE save_backups (
  id TEXT PRIMARY KEY,
  save_id TEXT NOT NULL REFERENCES saves(id),
  path TEXT NOT NULL,
  fingerprint TEXT NOT NULL,
  reason TEXT NOT NULL,
  created_at INTEGER NOT NULL,
  retention_until INTEGER
);

CREATE TABLE save_associations (
  id INTEGER PRIMARY KEY,
  save_id TEXT NOT NULL REFERENCES saves(id),
  deployment_id TEXT NOT NULL REFERENCES deployments(id),
  package_set_hash TEXT NOT NULL,
  confidence TEXT NOT NULL,        -- known/probable/unknown
  observed_at INTEGER NOT NULL,
  evidence_json TEXT NOT NULL
);

CREATE TABLE unmanaged_packages (
  id INTEGER PRIMARY KEY,
  installation_id TEXT NOT NULL REFERENCES installations(id),
  path TEXT NOT NULL,
  size INTEGER NOT NULL,
  mtime INTEGER NOT NULL,
  sha256 TEXT,                     -- 按需计算
  scanned_at INTEGER NOT NULL,
  UNIQUE (installation_id, path)
);

CREATE TABLE transactions (
  id TEXT PRIMARY KEY,
  kind TEXT NOT NULL,
  state TEXT NOT NULL,
  journal_path TEXT NOT NULL,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL
);
```

说明：

- 用户偏好只存在 `config/settings.json`，不进入 SQLite；SQLite 只存库存、部署、存档关联与事务记录。

- `mod_library` 是全局内容库：同一 `mod_id` 可保留多个版本，播放集通过 `playset_mods.mod_pk` 选择版本。
- `playset_mods.mod_id` 是从内容库冗余的列，`UNIQUE (playset_id, mod_id)` 在 DB 层保证同一播放集只有一个版本；写入时必须与 `mod_library.mod_id` 一致。
- `playsets.is_active` 是活动播放集的权威来源；`GameInstallation.active_playset` 只是读取快照。
- `playsets.current_deployment_id` 指向当前物化部署；部署记录本身不可变，回滚以部署记录为准。
- `playset_mods.enabled` 是播放集内启用状态；禁用不删除成员关系，也不删除内容。
- `playsets` 的 `one_active_playset` 唯一索引保证每个安装最多一个活动播放集。
- `mod_library.manifest_json` 保存完整发布清单，便于离线展示与重装；同时保留结构化列用于查询。
- `mod_files.install_name` 与 `release_path` 分开，记录命名策略结果（如 `content-addressed`、`openscp.map-resource-priority-v1`）。
- `deployments.playset_id` 记录本次部署来自哪个播放集；恢复时以计划 + 日志为准，不重新解释当前状态。
- `unmanaged_packages.sha256` 懒计算；扫描只记录 size/mtime，安装碰撞或用户查看详情时再算。

### 6.3 设置文件

`config/settings.json`（原子写入，带 schema 版本）：

```json
{
  "schema": 1,
  "game": {
    "installation": "auto",
    "root": null,
    "save_root": null
  },
  "ui": {
    "locale": "zh-CN",
    "look": "dark",
    "accent": { "preset": "openscp-blue" },
    "font_scale": 1.0,
    "effects": {
      "reduced_motion": "system",
      "glow": false,
      "gradients": false
    }
  },
  "storage": {
    "portable": false,
    "data_dir": null
  },
  "safety": {
    "backup_before_deploy": true,
    "backup_before_restore": true,
    "backup_retention": 10,
    "block_unknown_build": true,
    "confirm_destructive": true
  },
  "launch": {
    "provider": "auto",
    "windowed": false,
    "resolution": null,
    "extra_args": []
  },
  "update": {
    "channel": "stable"
  }
}
```

规则：

- 设置只存偏好，不存库存真值。
- 默认外观：深色 + 强调色 `#0878FE`（OpenSCP 品牌色）；`look` 可取 `dark | light | system`。
- `accent` 可为 `{ "preset": "openscp-blue" }` 或 `{ "custom": "#RRGGBB" }`；解析与对比度调整在 `dawn-theme`，UI 只保存用户选择。
- 路径使用绝对路径；展示时可用 `%USERPROFILE%` 归一化。
- 未知字段保留（向前兼容）；非法值报错并回退到安全默认，不静默改写。

### 6.4 游戏侧 `.scp` 元数据

- 路径：`<game root>/.scp/`；结构、JSON 合同与对账规则见 [.scp 元数据](scp.md)。
- `manifest.json` 是提交点：`generation` + `installed.json`/播放集文件哈希；数据文件先写，manifest 最后写。
- 读取必须校验格式、版本、哈希、ID 与相对路径；失败返回 `scp_invalid_layout` / `scp_hash_mismatch` / `scp_unsupported_format`，不静默信任。
- 写入由安装/卸载/启停/播放集切换事务在提交后触发；失败不回滚包部署，但标记需要重同步。
- 操作真相仍是启动器 DB + 实际文件；`.scp` 是镜像与恢复证据。DB 与 `.scp` 不一致时必须报告，不自动覆盖任一方。
- `.scp` 不保存游戏内容、存档内容、绝对路径或 EA 凭据。
- 原生 package 记录使用 `origin: native-package`、本地 ID `local.<sha256>`；播放集成员 `dependencies_ok = null`。

---

## 7. SDK 集成边界

### 7.1 职责划分

| 能力 | `openscp-sdk` | fluffy-dawn |
|---|---|---|
| SCMOD 读取/校验/写入 | ✅ | 调用、展示、编排 |
| 清单 schema、ID、SemVer 范围 | ✅ | 转换领域模型 |
| 依赖候选与求解 | ✅（目标） | 提供库存/环境快照，呈现结果 |
| DBPF 资源索引 | ✅ | 触发扫描、缓存结果、展示重叠 |
| 存档识别/读取/写入 | ✅（目标） | 扫描、备份、导入导出、风险决策 |
| 存档族身份/指纹 | ✅（目标） | 关联、体检、恢复计划 |
| 游戏安装检测 | ❌ | ✅ |
| 包集合计划与事务执行 | ❌ | ✅ |
| 库存、部署历史、播放集 | ❌ | ✅ |
| 游戏侧 `.scp` 索引 | ❌ | ✅ |
| UI、i18n、启动 Provider | ❌ | ✅ |

SDK 不强制 Dawn 使用其 SQLite 路径或状态；Dawn 通过适配层传入显式路径、预算、取消与进度。

### 7.2 适配层 `dawn-sdk`

```rust
pub trait ScmodPort: Send + Sync {
    fn preview(&self, path: &Path) -> Result<ArchivePreview, SdkDiagnostic>;
    fn verify(
        &self,
        path: &Path,
        staging: &Path,
        cancel: &AtomicBool,
        progress: &dyn Fn(Progress),
    ) -> Result<VerifiedArchive, SdkDiagnostic>;
    fn resolve(&self, request: ResolveRequest) -> Result<Resolution, SdkDiagnostic>;
    // 具体写入目标以 SDK 合同为准（当前 scmod writer 需要 Read + Write + Seek）
    fn write(&self, spec: &PackageSpec, target: &mut std::fs::File) -> Result<WriteReport, SdkDiagnostic>;
}

pub trait SavePort: Send + Sync {
    fn identify(&self, root: &Path) -> Result<SaveIdentity, SdkDiagnostic>;
    fn inspect(&self, root: &Path) -> Result<SaveReport, SdkDiagnostic>;
    fn fingerprint(&self, root: &Path, progress: &dyn Fn(Progress)) -> Result<Fingerprint, SdkDiagnostic>;
    fn read(&self, request: SaveReadRequest) -> Result<SaveReadResult, SdkDiagnostic>;
    fn write(&self, request: SaveWriteRequest) -> Result<SaveWriteResult, SdkDiagnostic>; // 仅 SDK 支持字段
}
```

设计要点：

- `dawn-sdk` 把 SDK 类型转成 `dawn-domain` 类型，避免 SDK 类型泄漏到 UI。
- SDK 错误保留原始 code/phase/path/source，并映射为 Dawn 诊断；不丢失 cause。
- 所有 SDK 调用都是同步的；由 `dawn-app` 放到工作线程。
- SDK 版本固定在 `Cargo.toml`；升级需要跑消费者 fixture 回归。
- 过渡期：`dawn-sdk` 内部使用 `scmod` crate 实现 `ScmodPort` 的读取/校验；`SavePort` 先提供 JSON 元数据 + 文件层实现，EGB 深度读写等待 SDK。
- 禁止在 `dawn-ui`/`dawn-app` 直接 `use scmod::...`。

### 7.3 版本与兼容

- SDK 升级遵循 SemVer；Dawn 记录 `sdk_version` 到诊断与部署记录。
- 清单 `format_version` 未知 → 拒绝安装；`required_features` 未知 → 拒绝。
- 游戏构建未知 → 默认阻断需构建声明的安装，返回可解释诊断。
- 存档 SDK 不支持的操作 → 明确 `unsupported`，不退化为文件复制。

---

## 8. 启动 Provider 边界（不阻塞管理）

### 8.1 接口

```rust
pub trait LaunchProvider: Send + Sync {
    fn id(&self) -> &'static str;
    fn probe(&self, installation: &GameInstallation) -> ProviderStatus;
    fn launch(&self, request: &LaunchRequest) -> Result<LaunchedGame, LaunchDiagnostic>;
}

pub enum ProviderStatus {
    Available,
    Unavailable { reason: String },
    Unknown { reason: String },
}

pub struct LaunchRequest {
    pub installation: GameInstallation,
    pub extra_args: Vec<String>,
    pub working_dir: PathBuf,
    pub save_backup: Option<BackupId>,
}

pub struct LaunchedGame {
    pub pid: u32,
    pub started_at: Timestamp,
    pub provider: &'static str,
}
```

### 8.2 Provider 类型

| Provider | 说明 | 状态 |
|---|---|---|
| `EaAppProvider` | 通过 EA App 官方入口启动；负责给出登录/授权指引 | P1，可先实现探测与引导 |
| `DirectExeProvider` | 直接拉起 `SimCity.exe`；具体机制等待 OpenSCP 逆向 | 预留；接口就绪，实现后置 |
| `FakeLaunchProvider` | 测试用，不启动真实进程 | P0，测试 |

设计约束：

- 启动能力可选：`dawn-app::LaunchService` 在无 Provider 时返回 `LaunchUnavailable`，UI 禁用按钮并说明“管理功能不受影响”。
- 启动失败与安装失败分开诊断；不得把启动问题误报为模组损坏。
- 不管理 EA 账号、不读取令牌、不实现授权绕过；若逆向结论属于绕过授权，则该 Provider 不纳入 Dawn。
- 启动参数：`-w`、`-r:WxH` 等已确认参数；未知参数原样传递但不做语义承诺。

### 8.3 进程生命周期

- `launch` 返回 PID；`dawn-app` 启动监控线程，等待退出或超时。
- 退出后触发存档重扫与关联更新（只读），并提示“本次运行期间存档有变化”。
- 启动前可选备份；备份失败默认阻断启动（与“默认安全”一致），可显式跳过。

---

## 9. 核心流程设计

### 9.1 游戏安装检测（只读）

探测顺序：

1. 用户上次选择（设置）。
2. 注册表：
   - `HKLM\SOFTWARE\Maxis\SimCity` / `HKLM\SOFTWARE\WOW6432Node\Maxis\SimCity` 的 `Install Dir`；
   - `HKLM\SOFTWARE\WOW6432Node\Origin Games\<id>` 中 `DisplayName == "SimCity"` 的 `Install Dir`；
   - 同时检查 32/64 位视图与 HKCU 覆盖。
3. 常见路径：`C:\Program Files (x86)\Origin Games\SimCity` 等。
4. 手动选择。

校验签名：

- 存在 `SimCityData` 目录；
- `SimCity.exe` 位于以下之一：
  - `<root>\SimCity.exe`
  - `<root>\SimCity\SimCity.exe`
  - `<root>\SimCityUserData\Patches\UpdatedApp\SimCity.exe`
- 读取 exe 文件版本/产品信息；检测 EP1 产品文件（如 `SimCityDataEP1.package`）。
- 记录检测证据（来源键、路径、版本、产品），用于诊断。

构建识别：

- `BuildCatalog`（仓库内维护）将 `(exe file version, product set, optional sha256)` 映射到稳定 `build_id`。
- 识别失败 → `BuildId::Unknown`；需要 `build_ids` 的 `.scmod` 默认阻断安装，展示“无法确认游戏版本”。
- EA App 更新后重新检测；若构建变化，标记所有播放集中依赖该构建的成员为“需复检”，不自动移除。

存档根：

- `SHGetKnownFolderPath(FOLDERID_Documents)` + `\SimCity\Games`；处理 OneDrive/重定向。
- 用户覆盖优先；校验目录可读；不自动创建空目录。

### 9.2 `.scmod` 导入与安装

```text
选择/拖入
  → 预检查（扩展名、大小、路径、游戏未运行）
  → SDK 完整校验（容器 + 清单 + 逐文件）
  → 选择目标播放集（默认当前活动播放集）
  → 环境兼容（平台/构建/产品）
  → 依赖求解（requires/optional/conflicts；共享运行库；嵌入依赖）
  → 冲突扫描（与已装内容/未管理包；资源索引验证）
  → 存档影响（关联 + 备份策略；仅目标为活动播放集时）
  → 生成计划（纯函数，可预览/可测试）
  → 用户确认
  → 目标为活动播放集：暂存 → 预检（权限/磁盘/锁） → 应用 → 回读 → 提交
  → 目标为非活动播放集：仅内容入库 + 成员关系，不写游戏目录
  → 加入播放集（默认启用）；失败：回滚；崩溃：下次启动恢复
```

**两种安装落点：**

| 目标播放集 | 内容入库 | 写入游戏目录 | 存档影响 | 事务 |
|---|---|---|---|---|
| 当前活动播放集 | ✅ | ✅ 事务部署 | 需要检查/备份 | 完整部署事务 |
| 非活动播放集 | ✅ | ❌ | 无 | 仅库存事务 |
| 仅加入内容库（P1） | ✅ | ❌ | 无 | 仅库存事务 |

- 非活动播放集只修改配方；等该播放集被设为活动时，才执行包集合切换与存档影响检查。
- 安装向导必须明确显示“仅加入播放集，不改变当前游戏加载的包集合”。
- 内容入库本身也要校验哈希、原子写入内容库、更新 `mod_library`/`mod_files`/`playset_mods`；不能只写 DB。

计划模型：

```rust
pub struct DeploymentPlan {
    pub playset: PlaysetId,
    pub actions: Vec<FileAction>,
    pub package_set_before: PackageSetHash,
    pub package_set_after: PackageSetHash,
    pub dependency_report: DependencyReport,
    pub conflict_report: ConflictReport,
    pub save_impact: SaveImpact,
    pub backups: Vec<BackupRequest>,
    pub blockers: Vec<Diagnostic>,
}

pub enum FileAction {
    Add { install_name: String, sha256: Sha256, source: PathBuf },
    Replace { install_name: String, sha256: Sha256, source: PathBuf, previous_sha256: Sha256 },
    Remove { install_name: String, previous_sha256: Sha256, reason: RemoveReason },
}

pub struct SaveImpact {
    pub known: Vec<SaveRegionRef>,
    pub probable: Vec<SaveRegionRef>,
    pub unknown: Vec<SaveRegionRef>,
    pub removal_risks: Vec<RemovalRisk>, // 存档使用过、但目标播放集未启用的内容
    pub requires_backup_by_default: bool,
}

pub struct RemovalRisk {
    pub save: SaveRegionRef,
    pub mod_key: ModKey,
}
```

关键规则：

- 安装名由清单 `naming_policy` 决定，Dawn 只接受 SDK 注册的策略；未知策略阻断。
- 不允许清单指定任意安装路径；目标目录由宿主补齐。
- 未管理包同名冲突：必须显式确认；确认后先归档再替换。
- 资源共享：内容库按 `(mod_id, version)` 唯一；同版本不同哈希 → 冲突。
- 安装完成后内容进入内容库，并加入目标播放集（默认启用）；同一内容可被多个播放集引用。
- 存档族文件：MVP 仅允许 `Target::None` 或未声明安装；`Target::SaveFamily` 在 SDK 支持前拒绝，并给出明确原因。
- 依赖求解结果必须包含选择依据；不在解析失败时“猜一个版本”。

执行细节：

1. 在目标目录写入 `.<install_name>.dawn-tmp-<opid>`（`create_new`），流式复制 + SHA-256 + `sync_all`。
2. 校验临时文件哈希与清单一致。
3. 旧文件先复制到 `backups/packages/<sha>.package` 并校验；再 `rename` 临时文件覆盖目标（同卷原子）。
4. 每个文件动作后写 journal；全部完成后回读目标文件哈希。
5. 更新 DB（事务）：mod_library、mod_files、playset_mods、deployments、deployment_files。
6. 同步游戏侧 `.scp`（best-effort；失败标记需要重同步，不回滚已部署包）。
7. 清理临时/暂存；释放锁。
8. 任何失败：按 journal 逆序恢复旧文件；恢复失败则保留现场并提示诊断包。

崩溃恢复：

- 启动时扫描 `transactions` 中非终态记录 + journal。
- `Applying`：逐个文件核对目标哈希；全部匹配 → 继续提交；不匹配 → 回滚。
- `RollingBack`：继续回滚；失败则标记 `Failed` 并保留证据。
- 不自动删除 journal；由用户显式清理已完成的旧记录。

### 9.2.1 原生 package 兼容安装

历史社区 Mod 大量是裸 `.package`，没有 `.scmod` 清单。Dawn 在 SDK 安装器之外提供兼容入口：

```text
Mods 页“安装原生 .package”
  → 选择 .package 源文件
  → 用户选择游戏根目录内的目标文件夹（不能是 .scp）
  → 校验源文件与目标（同名不覆盖）
  → 复制到目标目录临时文件 → SHA-256 → rename
  → 写入 .scp（origin=native-package, local.<sha256>）
  → Toast 警告兼容性未知
```

- 身份：`local.<sha256>`，版本 `0.0.0-local`；不伪造 SCMOD ID、依赖或发布者。
- 依赖：不做求解；`dependencies_ok = null`，UI 显示“兼容性未知”。
- 目标：用户显式选择；启动器只校验目录边界，不猜测游戏加载目录。
- 移除：文件先备份到启动器数据目录 `backups/native/`，再清理 `.scp` 记录；写盘失败时尝试恢复文件。
- 风险提示：Toast 明确说明没有清单/依赖/冲突信息，建议先备份存档。
- 后续增强：DBPF 资源扫描、重复 TGI 报告、原生 Mod 启用/禁用（需要内容库保存被禁用文件）。

---

### 9.3 启用 / 禁用 / 移除 / 删除内容

| 操作 | 数据语义 | 文件/包集合语义 | 前置 |
|---|---|---|---|
| 启用 | `playset_mods.enabled = 1` | 若为活动播放集，内容进入包集合 | 依赖/冲突/构建检查 |
| 禁用 | `enabled = 0`，保留成员关系 | 若为活动播放集，从包集合移除 | 存档影响检查 |
| 从播放集移除 | 删除 `playset_mods` 行，内容保留在库 | 若为活动播放集，从包集合移除 | 存档影响检查；共享运行库引用检查 |
| 删除内容 | 删除 `mod_library` 条目 | 无（必须先无任何播放集引用与部署备份引用） | 全局引用检查；显式确认 |

- 禁用/移除/删除都不改扩展名或隐藏文件；包集合变化通过事务部署完成。
- 共享运行库：从播放集移除某成员时，若仍有其它成员依赖，保留；删除内容前检查所有播放集。
- 用户修改过的文件（哈希不符）单独列出，需显式处理；不自动覆盖。
- 所有操作复用同一事务引擎与存档影响检查；不提供绕过检查的“快速模式”。

### 9.4 播放集切换

- 目标播放集生成目标 `PackageSet`；与当前部署比较得到 diff。
- 先跑播放集兼容报告：阻断项（缺失依赖、版本冲突、未知构建、不支持格式）必须先解决；警告项（资源重叠、共享运行库不匹配、存档移除风险）需展示。
- diff 为空 → 仅更新活动播放集指针，不写文件。
- diff 非空 → 走部署事务；部署记录绑定 `playset_id`；更新活动指针与存档关联基线。
- 切换前若存在待恢复事务 → 阻断并先恢复；游戏运行中 → 阻断。
- UI 必须说明“这不是文件系统隔离；切换会改变游戏加载的全部包”。
- 失败回滚到切换前包集合；活动播放集指针不变。

### 9.5 存档扫描与体检（只读）

区域识别：

- 根：`Documents\SimCity\Games\<GUID>\<boxId>\`。
- 必需：`misc/MetaData`（JSON，大小上限 8 MiB）。
- 解析 `boxes[]`：`uid`、`type`、`isClaimed`、`regionTemplateName`、`resources`、`created/updated`。
- 城市槽位：数字目录（如 `1029/`）；`state_file_<n>_<unix_ms>.egb`；`.mfs` 增量；JSON 键值表。
- `updated_at` 取最新 `state_file_*` 的时间戳；`bytes` 为区域目录总大小（懒计算/增量更新）。

健康状态：

| 状态 | 判定 |
|---|---|
| `Healthy` | MetaData 可解析；至少一个城市槽位；最新 state 文件存在且 gzip 魔数正确 |
| `Incomplete` | 缺 MetaData / 城市目录 / state 文件 / `.mfs` 配套；给出具体缺失项 |
| `Unreadable` | 权限、路径、JSON 损坏；保留错误证据 |
| `Unknown` | SDK 无法识别或版本不支持；不猜测 |

注意：

- 单个 `state_file_*.egb` 不等于完整城市；备份单位是区域。
- 不把“文件存在”当作“可运行”；不把“解析成功”当作“游戏内可用”。
- 城市名称若元数据未提供，显示槽位/UID 占位，不编造。

指纹：

- `Fingerprint = SHA-256(canonical(path, size, sha256)*)`，排序稳定。
- 扫描默认只记录 size/mtime；备份、恢复、导出、诊断时计算完整指纹。
- 大区域（数 GB）流式计算，支持取消与进度。

### 9.6 存档备份、恢复、导入、导出

备份单位：区域目录。

内部备份布局：

```text
backups/saves/<region-guid>/<timestamp>-<reason>/
├── manifest.json
└── files/... (保持原始相对路径)
```

`manifest.json`：

```json
{
  "format": "fluffy-dawn.save-backup",
  "format_version": 1,
  "created_at": "2026-12-03T00:00:00Z",
  "app_version": "0.1.0",
  "sdk_version": "...",
  "region": { "region_guid": "...", "box_id": "...", "template": "Confluence" },
  "fingerprint": "<sha256>",
  "playset_id": "<uuid|null>",
  "deployment_id": "<uuid|null>",
  "package_set_hash": "<sha256|null>",
  "files": [
    { "path": "misc/MetaData", "size": 123, "sha256": "..." }
  ],
  "reason": "before-deploy",
  "note": "用户备注"
}
```

规则：

- 写入暂存目录；逐文件哈希；整体完成后再原子重命名到最终目录。
- 备份完成必须回读校验；失败不登记。
- 保留策略：按区域保留最近 N 份 + 按天/周；永不自动删除最后一份。
- 原生 `.scmod` 存档族安装策略（`new-save-import` / `save-update`）在 SDK 验证前不执行。

恢复：

1. 校验备份 manifest 与逐文件哈希。
2. 校验目标区域身份：`region_guid`/`box_id` 一致，或用户明确选择“恢复到新区域”。
3. 自动备份当前区域（不可跳过，除非当前区域不存在）。
4. 逐文件暂存 → 校验 → 替换/新增 → 回读。
5. 失败回滚；成功后更新指纹与关联。
6. 多文件不是整体原子事务；用 journal + 备份保证可恢复，不宣称瞬时原子。

导出：

- 将备份目录打包为 ZIP（`fluffy-dawn.save-bundle`），包含 manifest 与文件；默认不带用户绝对路径。
- 导出后回读 ZIP 校验（如使用 zip crate，逐条目核对）。

导入：

- 接受 ZIP/目录；必须含本格式 manifest；校验全部哈希。
- 目标：新建区域目录；不合并进现有区域。若目标已存在，要求用户改名或显式替换（替换前备份）。
- 新区域 GUID 生成策略待实机验证；在验证前，导入只允许“复制到用户指定目录”模式，不自动写入 `Games`。

### 9.7 未管理包与 OpenSCP 互操作

- 扫描 `SimCityData` 顶层 `*.package`；记录 size/mtime；哈希按需计算。
- 未管理包只读展示：文件名、大小、修改时间；不显示伪造的模组名/版本/依赖。
- 冲突：计划中列出将被替换的未管理文件；默认阻断，用户确认后归档再替换。
- OpenSCP 台账：读取 `SimCityData/.openscp-installations.json`（大小上限 16 MiB，路径/哈希校验）；作为 `external` 记录导入，来源标记 `openscp`。
- 不写回 OpenSCP 台账；若 Dawn 与 OpenSCP 同时管理同一文件，检测为 `external-conflict`，要求用户选择一侧管理。
- 裸 package 不自动“认领”为 SCMOD 模组；用户可标记为“本地包”，但不参与依赖求解。

### 9.8 诊断与恢复

健康检查项：

1. 游戏检测与路径可读。
2. `SimCityData` 可写性。
3. 游戏进程状态。
4. 待恢复事务/锁。
5. 内容库文件完整性（缺失/修改/哈希不符）。
6. 共享运行库在活动播放集内的唯一性与引用。
7. 存档健康与备份最近时间。
8. 磁盘空间（内容库/备份/游戏盘）。
9. SDK 版本与格式支持。
10. 未管理包数量与潜在碰撞。
11. 内容库中未被任何播放集引用的条目（可清理提示）。

诊断包导出：

- 包含：诊断 JSON、操作日志（脱敏）、部署历史、播放集报告、库存快照、存档健康摘要。
- 不包含：EA 令牌、完整存档内容、用户文档全文；路径归一化。
- 用户可选择包含指定存档/模组样本（显式勾选）。

### 9.9 播放集兼容报告

输入：

- 活动/目标播放集的启用成员与版本选择。
- 内容库清单（依赖、冲突、内容类型）。
- 游戏环境（构建、产品、平台）。
- 资源索引（实际 DBPF TGI + payload 哈希）。
- 存档关联。
- 可选在线目录元数据（P2）。

输出分级：

| 级别 | 示例 | 自动修复 |
|---|---|---|
| 阻断 | 缺失必需依赖、同 ID 多版本、未知构建、不支持格式、待恢复事务 | 仅安全修复；否则阻断激活 |
| 警告 | 资源重叠、共享运行库版本不匹配、存档移除风险、未管理包碰撞、弃用版本 | 不自动；给出选择 |
| 信息 | 可选依赖缺失、未使用内容 | 可忽略/可清理提示 |

安全修复边界（与 [播放集设计](playsets.md) §6 一致）：

- 只启用库中已存在且满足范围的依赖。
- 只在候选唯一时选择版本。
- 只从播放集移除不兼容成员，不删除内容。
- 任何删除内容、选择冲突版本、联网下载都必须用户确认。
- “一键修复全部”只应用安全修复，并展示预览。

报告模型：

```rust
pub struct PlaysetReport {
    pub playset: PlaysetId,
    pub package_set_hash: PackageSetHash,
    pub findings: Vec<Finding>,
    pub safe_fixes: Vec<FixAction>,
    pub unresolved: Vec<Finding>,
}
```

---

## 10. 安全、可靠性与权限

### 10.1 路径与文件安全

- 安装名只允许 SDK 生成的单段文件名；拒绝分隔符、`..`、绝对路径、Windows 保留名、ADS、尾点/空格。
- 目标路径 `canonicalize` 后必须位于 `SimCityData` 根内；拒绝符号链接/重解析点。
- 写入使用 `create_new` 临时文件；`sync_all`；同卷 `rename`。
- 不跟随目标树中的链接；备份/恢复逐级检查。
- 长路径支持（`\\?\`）在平台层统一处理。

### 10.2 事务与恢复

- 所有写操作：计划 → 暂存 → 预检 → 应用 → 回读 → 提交。
- 事务日志为 JSONL，逐条 `fsync`；记录操作前哈希、临时路径、备份路径、状态。
- 事务 ID + 游戏目录锁防并发。
- 崩溃恢复在启动时自动检测，但必须用户确认“继续/回滚”，不静默猜测。

### 10.3 游戏运行与文件锁

- 安装、启停、切换、恢复前检查 `SimCity*.exe` 进程；运行中阻断。
- 进程检测使用 Win32 API；不依赖本地化 `tasklist` 输出。
- 文件被占用时重试有限次数，失败给出“关闭游戏/杀毒软件后重试”的明确提示。

### 10.4 权限

- 默认不提权；检测游戏目录可写性。
- 不可写时：
  - 说明原因（Program Files/EA 安装位置）；
  - 提供“以管理员身份重启”或“更换可写安装目录”的指引；
  - 不静默创建计划任务/服务/注册表后门。
- 便携模式不要求管理员权限（除非游戏目录本身需要）。

### 10.5 数据完整性

- 内容库与备份均记录 SHA-256；读取/恢复前校验。
- 清单中的资源索引不信任；需 SDK 从实际 payload 重扫后才能用于冲突判断。
- 不把 mtime/size 当作完整性证明；只用于缓存失效提示。
- 游戏构建变化后，所有播放集中受影响成员标记“需复检”，不自动重装/移除。

### 10.6 合规

- 不重分发游戏文件；不下载游戏本体；不绕过授权。
- 模组内容遵循作者许可；安装页展示许可证（若清单提供）。
- EA App 是账号与授权的官方入口；诊断与提示不得引导用户规避授权。

---

## 11. 诊断与错误模型

```rust
pub struct Diagnostic {
    pub code: &'static str,          // dawn.game.running / dawn.install.hash_mismatch ...
    pub stage: Stage,
    pub severity: Severity,
    pub title_key: &'static str,     // i18n
    pub detail_key: &'static str,    // i18n
    pub detail: DiagnosticDetail,    // 路径、条目、TGI、期望/实际
    pub source: Option<SourceRef>,   // ModKey / SaveRegion / SDK code
    pub cause: Option<Box<Diagnostic>>,
}

pub enum Severity { Info, Warning, Error, Blocking }
```

规则：

- 错误码稳定、命名空间化；UI 只按 code 翻译，不拼接英文句子。
- 未知状态保留证据（SDK code、phase、path、entry ordinal）。
- 日志 JSONL：`ts, level, op_id, stage, code, source, detail`；路径按 `%USERPROFILE%` 归一化。
- 诊断包可离线生成；不自动上传。
- 任何“成功”必须基于回读校验；不能仅凭写入返回值。

---

## 12. 测试策略

| 层 | 方式 | 关键用例 |
|---|---|---|
| `dawn-domain` | 纯单测/proptest | 包集合哈希、diff、依赖约束、风险规则、保留策略、播放集合并/排除 |
| `dawn-theme` | 纯单测/快照/proptest | 色板、强调色派生、WCAG 对比度、确定性 |
| `dawn-app` | 端口 mock + 临时目录 | 安装成功/失败/取消/崩溃恢复；启停；播放集切换；合并/排除；跨播放集批量；原生 package 安装/移除（debug 路径注入） |
| `dawn-store` | 临时 SQLite | 迁移、事务、并发读、崩溃后一致性 |
| `dawn-scp` | 临时目录 roundtrip | manifest/installed/playset 写入、哈希篡改、路径/ID 校验 |
| `dawn-platform` | trait mock；可选 Windows 集成 | 注册表探测、路径归一化、进程检测、可写性 |
| `dawn-sdk` | 合成 `.scmod` fixture；SDK 消费测试 | 清单、哈希、路径安全、错误映射、未知 feature |
| `dawn-ui` | 视图模型测试 + GPUI 冒烟 | 状态渲染、空状态、错误展示、i18n 切换 |
| 恢复 | 故障注入 | 每个事务阶段注入失败；重启后继续/回滚 |
| 性能 | 基准 | 500 MB 包流式校验；1000 个存档元数据扫描 |

约束：

- CI 不启动游戏、不读取真实游戏目录；真实样本测试用环境变量显式开启。
- 测试临时目录统一在仓库 `tmp/` 下，遵循 OpenSCP 的 `tmp/<task>-<date>/` 约定。
- 合成 `.scmod` 使用 SDK/`scmod` writer 生成，不把专有游戏文件纳入仓库。
- 存档 fixture 使用合成目录（JSON + 假 EGB 头），真实存档样本只在本机可选测试。

---

## 13. 性能预算

| 场景 | 目标 | 策略 |
|---|---|---|
| 冷启动首帧 | ≤ 800 ms | 先渲染壳；扫描后台进行；DB 预热 |
| 模组列表 | ≤ 100 ms（1000 条） | 结构化列 + 索引；虚拟列表 |
| 存档列表 | ≤ 1 s（50 区域，元数据） | 只读 MetaData；指纹懒计算 |
| `.scmod` 校验 | 磁盘带宽上限 | 流式 SHA-256；进度；可取消 |
| 安装 100 MB | ≤ 5 s（不含校验） | 流式复制 + 同卷 rename |
| 区域备份 1 GB | 磁盘带宽上限 | 顺序 IO；有限并发；进度 |
| 主题切换 | 首帧 ≤ 16 ms | 只更新全局 token 并重绘；不重建窗口、不重载数据 |
| 内存常驻 | ≤ 300 MB | 不整包加载；分块缓冲 |

大文件操作全部后台执行；UI 只接收聚合进度，避免每字节刷新。

---

## 14. 国际化、主题与可访问性

- i18n：`locales/zh-CN.json`、`locales/en-US.json`；默认 zh-CN；错误码到文案的映射集中在 UI 层。
- 所有用户可见文本（按钮、提示、错误、空状态、无障碍名称）必须走 i18n；禁止硬编码。
- 主题：默认深色 + OpenSCP 蓝 `#0878FE`；支持浅色/跟随系统与强调色切换（预设 + 自定义 HEX）；颜色、圆角、间距、字体全部 token 化。
- 主题 token 来自纯 Rust `dawn-theme`，`dawn-ui` 只做 GPUI 映射；组件禁止硬编码颜色；切换即时生效、不重建窗口。
- 对比度：主按钮白字 ≥ 4.5:1，强调色在背景上 ≥ 3:1，焦点环 ≥ 3:1；每个预设与自定义色都跑 WCAG 测试。
- 字体：优先 `Microsoft YaHei UI`，回退 `Noto Sans SC` / 系统 sans；等宽用于哈希。
- GPUI 当前无成熟无障碍支持：键盘导航、焦点环、对比度、避免仅靠颜色表达状态作为补偿；在 M0 评估社区组件。
- IME：文本输入全部使用经过验证的组件；输入法组合期间暂停全局快捷键（Enter/Esc/Tab 等）；M0 必须验证中文输入、候选窗、失焦提交。

---

## 15. 风险与缓解

| 风险 | 影响 | 缓解 |
|---|---|---|
| GPUI API 变动/停止维护 | 升级成本、功能受限 | 固定 commit；UI 隔离；每季度评估；核心不依赖 GPUI |
| GPUI 中文 IME 缺陷 | 搜索/重命名不可用 | M0 Spike；社区组件；必要时自研最小输入；限制输入场景 |
| `openscp-sdk` 延迟 | 存档读写/依赖求解受限 | `dawn-sdk` 适配层；先做文件层；不伪造能力 |
| 构建 ID 无法识别 | `.scmod` 无法判定兼容 | 构建目录 + 未知即阻断；提供诊断与手动升级指引 |
| 直接拉起不可行/不合规 | 启动按钮不可用 | Provider 可插拔；EA App 兜底；管理功能不受影响 |
| 存档关联误判 | 用户误以为安全 | 只报告可能/未知；默认备份；保留证据；不承诺兼容 |
| 包集合变更损坏存档 | 玩家数据损失 | 运行中阻断、默认备份、回滚、部署历史 |
| 播放集切换误操作 | 玩家切换后存档不兼容 | 差异预览、兼容报告、默认备份、回滚 |
| 游戏目录不可写 | 安装失败 | 可写性检测、明确指引、不静默提权 |
| 杀毒/文件锁 | 安装中断 | 重试、清晰错误、恢复流程 |
| 存档格式未知 | 编辑能力受限 | 只读/备份先行；SDK 验证后再开放写入 |
| 双启动器冲突 | 文件被覆盖 | 检测 OpenSCP 台账；外部冲突阻断；不写对方台账 |
| 原生 package 无清单 | 兼容性/依赖/冲突未知 | 安装 Toast 警告；不参与依赖求解；移除保留备份；后续资源扫描增强 |
| `.scp` 与 DB/文件漂移 | 错误展示已安装 | 读取校验哈希；三方对账；不静默覆盖；不一致必须报告 |
| 自定义强调色对比度不足 | 可读性/无障碍 | 自动调整明度；WCAG 测试；无法满足时拒绝并提示 |

---

## 16. 关键决策记录（ADR 摘要）

| 编号 | 决策 | 理由 | 代价 |
|---|---|---|---|
| ADR-1 | 管理优先，启动可插拔 | 启动机制未定；管理是核心价值 | 首页启动按钮可能暂时不可用 |
| ADR-2 | SDK 是格式唯一权威 | 避免双实现漂移；共享诊断 | 依赖 SDK 交付节奏 |
| ADR-3 | 播放集是逻辑配方，不是隔离 | SimCity 无加载器/单安装 | 切换有全局副作用，需要风险提示 |
| ADR-4 | 存档以区域为最小单元 | 城市状态依赖区域元数据/文件族 | 城市级独立备份后置 |
| ADR-5 | 内容寻址库 + 事务部署 | 去重、可回滚、可审计 | 磁盘占用与实现复杂度 |
| ADR-6 | GPUI 固定版本（gpui-ce 0.3.0）+ UI 隔离 | 降低 pre-1.0 风险；Windows 后端已可用 | 升级需要专门回归 |
| ADR-7 | SQLite 库存 + JSON 设置 | 结构化查询/事务 vs 易读可迁移 | 两套存储需同步边界 |
| ADR-8 | 默认备份、显式跳过 | 存档损失不可逆 | 磁盘与时间成本 |
| ADR-9 | 未管理文件不自动认领 | 避免伪造身份/误删 | 玩家需手动整理 |
| ADR-10 | 不自动提权 | 安全与可预期 | 部分安装需用户手动处理 |
| ADR-11 | 内容库与播放集成员分离（Skyve 模式） | 同一 Mod 多播放集复用、多版本并存、禁用不影响其它播放集 | 数据模型与 UI 复杂度上升 |
| ADR-12 | 兼容报告只自动应用安全修复 | 资源重叠/加载顺序无法可靠推断，自动修复可能造成破坏 | 部分问题需要玩家手动选择 |
| ADR-13 | 默认 OpenSCP 蓝 `#0878FE`，支持强调色切换 | 品牌连续 + 玩家个性化；Horizon 已证明 GPUI 主题切换可行 | 自定义色需要派生与对比度测试 |
| ADR-14 | `.scp` 是游戏侧镜像，不是操作真相 | 换启动器/重装后可读；DB + 实际文件仍是权威 | 需要三方对账与冲突报告 |
| ADR-15 | 原生 package 使用 `local.<sha256>`，不伪造 SCMOD 身份 | 历史 Mod 无 ID/依赖；伪造会导致错误管理 | 无依赖求解；UI 明确未知 |

---

## 17. 里程碑技术出口

| 里程碑 | 技术出口 |
|---|---|
| M0 | GPUI 中文输入/主题切换 Demo；SDK/`scmod` 读取报告；游戏检测原型；存档扫描只读原型；依赖基线锁定 |
| M1 | 管理闭环（内容库 + 默认播放集；导入/安装/移除/启停/备份/恢复/诊断；`.scp` 索引同步；原生 package 兼容安装/移除），可在无游戏启动下验收；主题默认 OpenSCP 蓝 + 强调色切换；事务故障注入通过 |
| M2 | 多播放集与切换、合并/排除、兼容报告、依赖/冲突、共享运行库、存档关联、LaunchProvider 接口与 EA App 探测；直接拉起按逆向结论接入 |
| M3 | 在线目录、播放集分享、SDK 存档编辑、自更新、协议唤起 |

---

## 18. 附录：端口与适配器清单

| 端口 | 定义位置 | 实现 |
|---|---|---|
| `InventoryPort` | `dawn-domain::ports` | `dawn-store` |
| `GameProbePort` | `dawn-domain::ports` | `dawn-platform::game` |
| `ProcessPort` | `dawn-domain::ports` | `dawn-platform::process` |
| `FileSystemPort` | `dawn-domain::ports` | `dawn-platform::fs`（受控路径） |
| `ClockPort` | `dawn-domain::ports` | `dawn-platform::clock` |
| `ScmodPort` / `SavePort` | `dawn-app::ports` | `dawn-sdk` |
| `LaunchProvider` | `dawn-app::ports` | `dawn-platform::launch` / fake |
| `DiagnosticSink` | `dawn-app::ports` | 日志 + UI 事件 |

端口保持窄接口；领域层不感知 Windows、GPUI、SQLite、SDK 具体类型。
