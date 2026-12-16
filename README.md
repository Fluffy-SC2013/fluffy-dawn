<p align="center">
  <img src="crates/dawn-ui/assets/dawn-logo.png" alt="DAWN" width="112" height="112">
</p>

**简体中文** | [English](README.en.md)

# fluffy-dawn

Dawn 是为 SimCity (2013) 玩家制作的第三方 Windows 启动器。你可以在同一个窗口里管理地图和模组、查看城市存档，或继续上次的游戏。

**当前预发布版本** [0.2.13-beta.1](docs/releases/0.2.13-beta.1.md) · [下载安装包](https://github.com/Fluffy-SC2013/fluffy-dawn/releases) · [安装 8K 地图](#安装-8k-地图)

## 界面预览

以下截图来自中文版 Dawn，使用示例游戏、模组和存档数据。点击图片可查看原图。

| 首页 · 启动游戏，查看最近的区域 | 模组 · 筛选内容，查看文件详情 |
| :--- | :--- |
| [![首页 · 启动游戏，查看最近的区域](docs/screenshots/zh-CN-home.webp)](docs/screenshots/zh-CN-home.webp) | [![模组 · 筛选内容，查看文件详情](docs/screenshots/zh-CN-mods.webp)](docs/screenshots/zh-CN-mods.webp) |

| 存档 · 查看城市数据，继续游戏 | 播放集 · 为不同玩法整理模组 |
| :--- | :--- |
| [![存档 · 查看城市数据，继续游戏](docs/screenshots/zh-CN-saves.webp)](docs/screenshots/zh-CN-saves.webp) | [![播放集 · 为不同玩法整理模组](docs/screenshots/zh-CN-playsets.webp)](docs/screenshots/zh-CN-playsets.webp) |

| 诊断 · 检查 8 km 大地图兼容性 | 设置 · 调整主题、强调色和动效 |
| :--- | :--- |
| [![诊断 · 检查 8 km 大地图兼容性](docs/screenshots/zh-CN-diagnostics.webp)](docs/screenshots/zh-CN-diagnostics.webp) | [![设置 · 调整主题、强调色和动效](docs/screenshots/zh-CN-settings.webp)](docs/screenshots/zh-CN-settings.webp) |

## 当前功能

首次启动会先显示语言与强调色引导，保存后进入首页。选择仅作为初始偏好，之后仍可在右上角和设置中修改。已有有效配置的用户不会重复看到引导。

- **自定义实例图标**：在实例设置的预设图标后点击 `+` 选择 PNG/JPEG/WebP；图片会保留完整比例并缓存，保存实例后随配置恢复。
- **游戏实例**：先创建实例，填写名称、版本备注、已有游戏根目录和存档目录，再从左侧选择实例。游戏扫描、模组安装、`.scp` 与启动目标都绑定当前实例。实例不可用时不会回退到其他安装；移除实例记录不删除文件。旧版已明确配置的游戏路径迁移为一个实例，未配置路径的用户先创建实例。
- **玩家界面**：沉浸式标题栏、完整 DAWN Logo、Windows 应用图标、随窗口铺满的布局，以及使用游戏截图的玻璃首页卡片。
- **内容管理**：统一展示扫描文件与 `.scp` 登记内容，提供全部 / 地图 / 资产 / 模组 / 原版 / 其他分类、详情面板、名称 / 大小 / 更新时间排序及每页 10 / 20 / 50 项分页。
- **分类依据**：优先使用 `.scp` 的 `content_kinds`，不根据文件名猜测；无明确类型记录的原生 `.package` 归入“原版”。登记内容与扫描路径去重，多文件模组显示为一个条目。
- **SCMOD**：先导入并校验，再在详情中预览多语言名称/介绍、作者、许可、头像与可选画廊；确认后将内容寻址的 package 安装到 SimCityData 并更新 `.scp`。媒体仅保存在 Dawn 缓存中。画廊以 3×3 缩略图展示；超过九张时第九格显示省略入口，点击后在大图弹窗浏览全部图片，支持左右键与 Esc。安装检查声明依赖/冲突与产品要求，不自动下载依赖；游戏构建兼容性显示为未验证。
- **城市地图** 在「存档」展开城市详情，第一张图显示根据存档和当前游戏地形生成的城市地图。点击可放大，再用方向键查看资源图。缺少匹配地形时仍可查看资源图。
- **城市与启动**：使用 SDK 读取区域和城市名称、人口、资金、市长支持率与槽位身份。首页启动到主菜单；城市页使用城市 Box ID 继续指定城市，槽位 UID 不作为启动参数。缺失字段显示为未知。
- **原生包操作**：选择文件与目标目录后安装 `.package`，维护 `.scp` 元数据；移除 Dawn 登记的原生包时保留备份。未登记文件不会被静默删除或覆盖。
- **存档与环境**：扫描区域 / 城市存档，查看状态、定位目录并检查本地环境。
- **语言与外观**：右上角切换简体中文 / English 并保存偏好；默认 Dawn Blue `#0878FE`，支持深浅外观、主题预览、各主题强调色记忆、减少动画及渐变 / 柔光开关。主题决定页面和卡片底色，强调色用于按钮与选中状态，切换主题时保留深浅外观。

下文的播放集部署、存档自动备份与兼容性报告属于设计目标，并非当前已完成的功能。

## 系列定位

| 项目 | 面向 | 职责 |
|---|---|---|
| [fluffy-open-scp](https://github.com/FluffyChi-Xing/fluffy-open-scp) | Mod 开发者 | SimCity 2013 资产工作台，构建并发布 `.scmod` |
| **fluffy-dawn** | 普通玩家 | 安装/管理 `.scmod`、备份与导入存档、启动游戏 |

两者共享 `openscp-sdk`：`.scmod` 读写、存档读写、依赖与冲突诊断由 SDK 提供；启动器不自建二进制格式解析。

## 核心设计

- **管理优先**：模组、存档、诊断、播放集管理全部不依赖启动游戏；启动是可插拔的 `LaunchProvider`。
- **内容库 / 播放集 / 部署**：内容全局共享并可多版本共存；播放集是启用配方；部署是事务式包集合，失败可回滚。
- **存档安全**：切换播放集前默认备份；存档与包集合关联分级为已知/可能/未知；移除内容前提示存档风险。
- **主题色**：默认 OpenSCP Blue `#0878FE`、深色外观；已支持浅色与预设强调色切换；跟随系统与自定义 HEX 尚未实现。
- **统一设计 token**：间距、字号、圆角、控件尺寸与动效统一由 `dawn-theme` 提供；页面切换与 hover 使用克制的过渡。
- **游戏侧索引**：安装后在游戏根目录维护 `.scp/` JSON，记录 Mod 名称、类型、文件路径、依赖与播放集；缺失时可由启动器重建。
- **原生 package 兼容**：可直接安装历史 `.package` 到用户指定文件夹，toast 提示兼容性未知；以 `local.<sha256>` 纳入 Dawn 管理与 `.scp` 索引，支持移除到备份。
- **SDK 边界**：格式、依赖、兼容诊断以 `openscp-sdk` 为准；UI 不解析 DBPF/EGB/SCMOD 二进制。
- **桌面技术栈**：Rust（edition 2024）+ GPUI；Windows 10/11 x64；离线优先。

播放集按游戏实例保存在 `.scp` 中，可新建空配方、选择 Dawn 已登记的模组、克隆并编辑配方。保存不会自动启用，也不会移动模组或存档；当前播放集可改名；编辑成员时将现有加载集合另存为“当前游戏配置”，修改后的配方不自动部署。删除当前播放集也会保留现有加载配置及全部文件。[手动验收用例](docs/testing/playsets.md)。

右上角通知中心按模组、游戏、系统及结果筛选，保留最近 200 条本地消息。SCMOD 安装会显示处理中、成功或失败通知；无法核实清单声明的依赖时会说明登记/版本/文件状态，用户可明确选择仍然安装，依赖保持未验证。文件校验、路径和覆盖保护不会跳过。

正式 release 版本的数据目录为 `<安装目录>\data`，配置、导入内容、图片缓存、通知和备份均跟随安装位置。直接运行 debug exe 时保留 `%LOCALAPPDATA%\FluffyDawn`；exe 旁有 `installed.flag` 或 `portable.flag` 时也使用旁边的 `data`。安装器约定与手动验收见[数据目录说明](docs/testing/data-directory.md)。

## 安装 8K 地图

如果游戏里的 `d3d9.dll` 与地图需要的文件冲突，想玩新地图可选「备份并切换」。原画面效果可能暂时失效，卸载最后一个使用新文件的模组后会恢复原文件。选择「保留原文件」会继续安装，但地图可能无法运行。也可以取消安装。

同一游戏目录中的原生 8K 地图共用一份运行库。Dawn 可直接识别 R5 至 R12，允许跨版本升级。例如，安装一张带 R11 的地图后，原有 R10 地图也会使用 R11，无需逐张重装。重装旧地图或卸载带 R11 的地图时，只要仍有地图需要这份运行库，就会保留 R11。

首次遇到兼容的新版本时，Dawn 会显示文件指纹（SHA-256）。请与 OpenSCP 发布者独立公布的指纹核对，无法确认时选择取消。确认后，同一 Windows 用户再次安装使用相同版本和文件的地图时无需重复确认。版本相同但文件不同，或安装接口不兼容时，Dawn 会停止安装。

## MSI 安装包

在 Windows 构建环境执行 `powershell -ExecutionPolicy Bypass -File scripts/build-msi.ps1`，生成中文安装包；英文包添加 `-Culture en-US`。输出为 `target/msi/DAWN-0.2.13-beta.1-x64-zh-CN.msi`，安装时可选择目录，升级或卸载保留 data。打包说明和手测步骤见 [Windows 安装包](packaging/windows/README.md)。

## 运行

环境：Windows 10/11 x64、Rust stable、Visual Studio 2022（MSVC）与 Windows SDK。

```bash
cargo run -p dawn
```

首次构建需要编译 GPUI 依赖，耗时取决于硬件与缓存。默认深色 + OpenSCP Blue；设置页可切换深/浅与强调色。

扫描本身为只读；显式安装原生包会修改游戏目录并更新 `.scp`；SCMOD 按 SDK 安装计划写入游戏或存档目标，游戏数据载荷登记到 `.scp`。游戏运行时禁止安装写入。多个实例选择相同存档目录时会共享存档；实例配置不会重定向游戏自身的存档写入位置。真实游戏启动由用户手动验收，自动测试只检查启动参数。SCMOD 的文件命名、安装器能力、存档族与回滚由 SDK 0.3.12 安装计划处理；Dawn 校验安装目标并登记游戏数据载荷。存档写入、播放集切换、自动依赖求解和完整资源冲突扫描尚未开放。启动成功仅表示已创建游戏进程，不保证城市加载成功。

## 设计文档

当前设计文档为中文：

- [产品前期设计](docs/design/overview.md)：定位、范围、信息架构、用户旅程、路线图
- [播放集设计](docs/design/playsets.md)：内容库 / 播放集 / 部署三层模型、兼容报告、存档风险
- [游戏侧 .scp 元数据](docs/design/scp.md)：安装/依赖/播放集索引、同步、对账与安全边界
- [主题与配色](docs/design/theme.md)：默认 OpenSCP 蓝、强调色切换、WCAG 对比度
- [开发计划](docs/design/development-plan.md)：后端基础 → SDK 封装 → SQLite → UI
- [技术架构](docs/design/architecture.md)：Rust crate 划分、GPUI 集成、数据模型、安装与存档流程
- [界面与交互](docs/design/ui.md)：页面结构、线框图、关键交互、组件与文案

## 核心原则

1. 游戏运行时不在游戏目录做任何写入。
2. 任何包集合变更都先备份受影响存档，失败必须可回滚。
3. 播放集是逻辑配方，不是文件隔离；切换播放集必然改变全局包集合。
4. 存档兼容性只报告“已知 / 可能 / 未知”，不把未知当作安全。
5. 格式、依赖和诊断以 `openscp-sdk` 为准；UI 不解析二进制。
6. 不接管玩家未登记的文件：不静默删除、不静默覆盖。

## 路线图

| 阶段 | 内容 |
|---|---|
| **M0** | GPUI 中文输入/渲染/DPI Spike；SDK/`scmod` 消费验证；游戏检测与存档扫描原型 |
| **M1** | 管理 MVP：内容库 + 默认播放集、安装/移除/启停、存档备份/恢复、诊断；**不要求启动游戏** |
| **M2** | 多播放集与切换、兼容报告、存档关联、`LaunchProvider` 接口 |
| **M3** | 在线内容目录、播放集分享、SDK 存档编辑、启动器自更新 |

## 开发状态

Dawn 使用 **Rust + GPUI** 构建，通过 [`openscp-sdk 0.3.12`](https://docs.rs/openscp-sdk/0.3.12) 读取存档并处理 [OpenSCP](https://github.com/FluffyChi-Xing/fluffy-open-scp) 的 `.scmod` 文件。

Rust workspace、GPUI 界面和 Windows 图标构建脚本已建立。设计文档中仍包含未来功能，当前可用范围以本 README 的“当前功能”为准。

```bash
cargo check --workspace
cargo test -p dawn-app -p dawn-store -p dawn-theme -p dawn-scp -p dawn-platform
```

测试覆盖元数据分类、路径去重、分页边界、外观配置兼容与配色对比度等逻辑。

## 参与贡献

- [贡献指南](CONTRIBUTING.md)：开发环境、Commit 规范、PR 规范与测试基线
- [行为准则](CODE_OF_CONDUCT.md)
- [安全策略](SECURITY.md)
- [支持与提问](SUPPORT.md)

## 许可

本项目采用 [MIT](LICENSE) 许可。
