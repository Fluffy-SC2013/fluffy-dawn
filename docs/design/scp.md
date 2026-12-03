# 游戏侧 `.scp` 元数据目录

- 日期：2026-12-03
- 状态：v1 已实现（`dawn-scp` crate + 显式同步入口）；SDK 安装事务接入待 `openscp-sdk`
- 相关文档：[产品篇](overview.md) · [播放集设计](playsets.md) · [技术架构](architecture.md) · [主题与配色](theme.md) · [界面与交互](ui.md)

---

## 1. 定位

安装 `.scmod` 的过程是：校验容器 → 解压 → 按发布清单把原生包移动到 `SimCityData`。包本身是游戏的加载单位，但**包集合没有可读的依赖说明**。为了让安装结果在游戏侧可追溯，增加 `.scp` 目录：

> `.scp` 是游戏根目录下的元数据索引：记录已安装 Mod 的名称、类型、内容物、安装路径、依赖与播放集归属。它不保存游戏内容，不参与游戏加载。

类比 Minecraft 的 `.minecraft`：`.minecraft` 同时承载游戏文件、Mod、存档和配置；`.scp` 只承载 **启动器/安装器的状态索引**，实际内容仍在 `SimCityData`。

### 1.1 为什么放在游戏侧

- 换一台机器或重装启动器后，仍能从游戏目录读出“装了什么、依赖什么、属于哪个播放集”。
- 播放集不再只存在于启动器私有数据库；游戏安装目录本身携带可移植的状态。
- OpenSCP / 其他工具未来可以只读 `.scp` 了解安装结果，而不必解析启动器数据库。

### 1.2 为什么不在 `SimCityData` 内

- `SimCityData` 是游戏加载包的目录；`.scp` 不是包，放在其中可能被游戏扫描或被误认为资源。
- 放在游戏根目录，与 `SimCityData`、`SimCityUserData` 平级，边界清晰。
- 路径：`<game root>/.scp/`。

---

## 2. 目录布局

```text
<game root>/
├── SimCity.exe
├── SimCityData/                 # 游戏加载的 .package
├── SimCityUserData/
└── .scp/                        # 启动器管理的元数据索引
    ├── manifest.json            # 提交点：generation、哈希、活动播放集
    ├── installed.json           # 已安装 Mod 的内容/路径/依赖索引
    └── playsets/
        ├── default.json         # 与播放集同步的成员/启用状态
        └── <playset-id>.json
```

- `.scp` 只写 JSON；不写脚本、不写可执行文件。
- 路径在 JSON 中一律使用相对游戏根目录的 `/` 分隔路径（如 `SimCityData/OpenSCP_<sha>.package`），不写绝对路径、盘符或用户名。
- `.scp` 由启动器写入；游戏不需要读取它。

---

## 3. JSON 合同

所有文件为 UTF-8、无 BOM、`serde_json` pretty 格式；`format_version` 独立于启动器版本。

### 3.1 `manifest.json`

```json
{
  "format": "fluffy-dawn.scp",
  "format_version": 1,
  "generation": 2,
  "generated_at_ms": 1796267599454,
  "generated_by": "fluffy-dawn/0.1.0",
  "game": {
    "id": "simcity-2013",
    "data_dir": "SimCityData",
    "products": ["base", "ep1"]
  },
  "active_playset": "default",
  "package_set_hash": "<64 lowercase hex>",
  "installed_sha256": "<64 lowercase hex>",
  "playset_sha256": {
    "default": "<64 lowercase hex>"
  }
}
```

- `generation` 每次成功写入递增；是提交顺序，不是启动器版本。
- `installed_sha256` / `playset_sha256` 针对实际文件字节，用于读取时校验。
- `package_set_hash` 由该播放集实际部署的安装名 + 文件哈希计算；空播放集使用稳定的空集合哈希。
- `active_playset` 可空；播放集 ID 必须存在于 `playset_sha256`。

### 3.2 `installed.json`

```json
{
  "format": "fluffy-dawn.scp.installed",
  "format_version": 1,
  "mods": [
    {
      "id": "org.example.hope-building",
      "version": "1.0.0",
      "name": { "zh-CN": "希望大厦", "en-US": "Hope Building" },
      "content_kinds": ["building"],
      "dependencies": {
        "requires": [
          { "id": "org.openscp.panel-runtime", "version": ">=1.0.0 <2.0.0" }
        ],
        "optional": [],
        "conflicts": []
      },
      "files": [
        {
          "release_path": "payload/packages/OpenSCP_<sha>.package",
          "install_name": "OpenSCP_<sha>.package",
          "install_path": "SimCityData/OpenSCP_<sha>.package",
          "sha256": "<64 lowercase hex>",
          "size": 123456,
          "kind": "dbpf-package",
          "role": "building-main"
        }
      ],
      "playsets": ["default", "architecture"]
    }
  ]
}
```

- `name` 至少保留一个语言；缺失时回退 `id`。
- `dependencies` 只记录**运行依赖**，不混入工程内部节点依赖或原版源包。
- `files[]` 是内容物的真相：发布路径、安装名、安装路径、哈希、大小、类型、角色。
- `playsets` 是去规范化的提示；成员/启用状态的权威在 `playsets/<id>.json`。
- `origin` 取 `scmod` 或 `native-package`；原生 package 的记录见 §3.4。
- 同一 `id` 只能出现一次；不同版本共存由播放集选择，不在同一安装里重复记录。
- 空安装允许 `mods: []`（当前无 SDK 预览版会写入空索引）。

### 3.4 原生 package 记录（兼容历史 Mod）

没有 `.scmod` 清单的历史原生 `.package` 也可以由 Dawn 安装和管理。它使用**本地 ID**，不伪造 SCMOD 身份：

```json
{
  "id": "local.<sha256>",
  "version": "0.0.0-local",
  "origin": "native-package",
  "name": { "zh-CN": "TestLegacyMod", "en-US": "TestLegacyMod" },
  "content_kinds": ["mixed"],
  "dependencies": { "requires": [], "optional": [], "conflicts": [] },
  "files": [{
    "release_path": "TestLegacyMod.package",
    "install_name": "TestLegacyMod.package",
    "install_path": "DawnNativeTest/TestLegacyMod.package",
    "sha256": "<64 lowercase hex>",
    "size": 41942,
    "kind": "native-package",
    "role": "legacy-package"
  }],
  "playsets": ["default"]
}
```

- `id` 固定为 `local.<sha256>`；哈希变化就是另一个内容身份，不把文件名当模组 ID。
- 依赖为空且 `dependencies_ok` 为 `null`：原生 package 没有清单，无法判断依赖/冲突。
- `install_path` 记录用户选择的目标文件夹下的相对路径。
- 安装前由启动器显示兼容性 toast；移除时文件先备份到启动器数据目录 `backups/native/`，再清理 `.scp` 记录。

### 3.3 `playsets/<id>.json`

```json
{
  "format": "fluffy-dawn.scp.playset",
  "format_version": 1,
  "playset": {
    "id": "default",
    "name": "原版体验",
    "active": true,
    "updated_at_ms": 1796267599454,
    "package_set_hash": "<64 lowercase hex>",
    "members": [
      {
        "mod_id": "org.example.hope-building",
        "version": "1.0.0",
        "enabled": true,
        "install_paths": ["SimCityData/OpenSCP_<sha>.package"],
        "dependencies_ok": true
      }
    ]
  }
}
```

- `members` 记录该播放集的成员、启用状态与安装路径。
- `enabled=false` 的成员保留在配方中，但不应出现在当前包集合。
- `dependencies_ok` 是上次求解结果，不是永久保证；启动器每次切换仍重新检查。原生 package 没有依赖信息，写入 `null`（未知）。
- 播放集文件与启动器数据库中的播放集一一对应；删除播放集时清理对应文件。

---

## 4. 同步规则

### 4.1 触发时机

| 事件 | 是否写入 `.scp` |
|---|---|
| `.scmod` 安装事务提交成功 | 是（SDK 接入后） |
| 卸载 / 从播放集移除 / 删除内容 | 是 |
| 启用 / 禁用 / 切换播放集 | 是 |
| 显式“写入 / 刷新 .scp” | 是（当前预览版入口） |
| 原生 package 安装 / 移除 | 是（用户指定目标文件夹后） |
| 仅扫描 / 打开页面 | 否 |
| 游戏运行中 | 否（阻断） |
| `.scp` 已损坏 | 否（先报告，不静默覆盖） |

### 4.2 写入流程

```text
检查游戏未运行
  → 校验现有 .scp（若存在）
  → generation = old + 1
  → 写 installed.json 与 playsets/*.json 的临时文件（create_new + sync）
  → 逐个替换数据文件
  → 写 manifest.json（最后，提交点）
  → 清理不再引用的 playset 文件
```

- 数据文件先落盘，`manifest.json` 最后提交；崩溃时旧 manifest 与新文件哈希不一致，读取会报告 `scp_hash_mismatch`，不会把半成品当成有效状态。
- 写入失败不回滚已完成的包部署；数据库仍是操作真相，`.scp` 标记为需要重同步。
- `.scp` 不存在时创建；存在但无有效 manifest 时拒绝覆盖，要求先处理现有目录。

### 4.3 读取与对账

读取顺序：

1. 校验 `manifest.json` 的 format/version/generation。
2. 校验 `installed.json` 与每个 `playsets/*.json` 的 SHA-256。
3. 校验 ID、相对路径、哈希格式与成员引用。
4. 报告：`active_playset` 缺失、未列出的 playset 文件等警告。

对账输入：

- 启动器 SQLite 库存（版本、所有权、部署历史）。
- 实际 `SimCityData` 文件（存在性、大小、SHA-256）。
- `.scp` 索引。

输出状态：

| 状态 | 含义 | 处理 |
|---|---|---|
| `in_sync` | DB、文件、`.scp` 一致 | 正常 |
| `scp_missing` | 没有 `.scp` | 可从 DB 重建；不视为未安装 |
| `scp_only` | 有 `.scp` 但 DB 无记录 | 仅作证据；校验文件后才可导入 |
| `db_only` | DB 有记录但 `.scp` 缺失/过期 | 重新同步 |
| `file_missing` | `.scp` 声明但文件不存在 | 标记缺失；不要报告已安装 |
| `file_modified` | 文件哈希与 `.scp` 不符 | 标记手动修改/漂移 |
| `hash_mismatch` | `.scp` 自身文件哈希不符 | 损坏；拒绝信任并报告 |
| `unsupported` | 格式/版本不认识 | 不写、不降级解析 |

**权威顺序：** 实际文件与启动器 DB 是操作真相；`.scp` 是镜像与恢复证据。任何不一致都必须显式报告，不能静默覆盖任一方。

---

## 5. 安全与限制

- `.scp` 只包含 JSON；读取器不执行任何内容。
- 单文件大小上限：manifest 1 MiB、installed 8 MiB、playset 4 MiB。
- ID 只允许小写 ASCII、数字、`-`、`.`；播放集 ID 用作文件名，必须安全。
- 路径必须为相对路径、`/` 分隔、无 `..`/`.`/空段/盘符/反斜杠；安装名不能含分隔符。
- 哈希为完整 64 位小写 SHA-256；不接受截断值。
- 写入前检查游戏未运行；与包部署共享操作锁。
- 原生 package 的源文件必须是 `.package`；目标文件夹必须位于游戏根目录内，且不能是 `.scp`；同名目标文件不覆盖。
- `.scp` 可能被 EA App 修复/更新删除；缺失不等于未安装，启动器从 DB 重建。
- `.scp` 不保证游戏可运行，也不替代包集合验证、存档关联或游戏内验收。
- 不保存 EA 令牌、账号、绝对用户路径或存档内容。

---

## 6. 与播放集、SDK 的关系

- **播放集**：每个播放集一个 JSON；成员与启用状态由播放集配方生成；活动播放集记录在 manifest。
- **内容库**：`.scp` 只记录已安装内容，不保存 `.scmod` 容器或可回滚内容；内容库仍在启动器私有目录。
- **`openscp-sdk`**：SDK 负责 `.scmod` 校验、依赖求解、存档读写；安装事务成功后调用 `dawn-scp` 写入索引。SDK 不直接写 `.scp`，避免两个实现漂移。
- **OpenSCP 互操作**：OpenSCP 可以只读 `.scp` 了解安装结果；不得把 `.scp` 当作 SCMOD 清单或工程文件。
- **存档**：`.scp` 不记录存档内容；存档关联仍在启动器 DB / 部署历史中。

---

## 7. 与 `.minecraft` 的差异

| 维度 | `.minecraft` | `.scp` |
|---|---|---|
| 内容 | 游戏文件、Mod、存档、配置 | 仅安装/依赖/播放集索引 |
| 谁读取 | 游戏、加载器、启动器 | 启动器、诊断、未来工具 |
| 路径 | 游戏数据根 | 游戏根目录下的隐藏式元数据目录 |
| 可删除性 | 删除后游戏内容丢失 | 删除后可由启动器 DB 重建 |
| 原子性 | 无统一合同 | generation + 哈希 + manifest 提交点 |

---

## 8. 验收要点

1. 空 `.scp` 初始化：写入 manifest/installed/playset，generation=1。
2. 再次同步：generation 递增；旧文件被替换；旧哈希不再通过校验。
3. 篡改 `installed.json` 一个字节：读取返回 `scp_hash_mismatch`。
4. 播放集删除：对应 `playsets/<id>.json` 被清理；manifest 不再引用。
5. 游戏运行中同步：阻断，不改文件。
6. `.scp` 缺失但 DB 有记录：报告 `scp_missing`，可重建。
7. 文件缺失/手动修改：报告 `file_missing` / `file_modified`，不报告“已安装”。
8. 路径 `../`、绝对路径、盘符、Windows 保留名：拒绝写入。
9. 损坏的旧 `.scp`：拒绝覆盖并报告，不静默修复。
10. 原生 package：安装到用户指定文件夹，显示兼容性 toast；`.scp` 记录 `origin: native-package` 与 `dependencies_ok: null`。
11. 原生 package 移除：文件进入 `backups/native/`，`.scp` 中记录与成员被清理。

当前实现已覆盖 1、2、3、9 的 codec 部分，以及 10、11 的原生 package 安装/移除闭环；SCMOD 安装事务与原生 Mod 启用/禁用随 SDK/后续接入补齐。

---

## 9. 开放问题

| 问题 | 说明 | 计划 |
|---|---|---|
| `.scp` 是否应包含 `deployments` 历史 | 目前只保留当前状态 | 评估；历史仍以 DB 为准 |
| 是否支持 `.scp` 导入恢复 | 新启动器只有游戏目录时 | P1：校验文件后导入 |
| 是否给 `.scp` 设置 Windows hidden 属性 | 避免玩家误删 | 评估；不影响格式 |
| 与 OpenSCP 台账的职责边界 | OpenSCP 已有 `.openscp-installations.json` | 明确为不同消费者；不互相写 |
| 多游戏安装共用 `.scp` | 每个安装根独立 | 保持每安装一份 |
| 原生 package 启用/禁用 | 需要内容库保存被禁用文件 | P1；当前支持列表、定位、移除备份 |
| 原生 package 依赖/冲突 | 无清单，只能做有限资源扫描 | 以 SDK/DBPF 扫描为后续增强 |
