<p align="center">
  <img src="crates/dawn-ui/assets/dawn-logo.png" alt="DAWN logo" width="160" height="160">
</p>

**中文** | [English](README.en.md)

# fluffy-dawn

面向 SimCity (2013) 普通玩家的第三方启动器，使用 **Rust + GPUI** 构建。以 **存档管理** 与 **模组管理** 为核心，消费 [OpenSCP](https://github.com/FluffyChi-Xing/fluffy-open-scp) 生态的 `.scmod` 分发格式与未来的 `openscp-sdk`。

> 状态：早期实现（2026-12-03）。Windows 无 SDK 预览版可运行，支持本地内容管理、区域存档扫描、原生 `.package` 安装与移除，以及中英文切换。游戏启动、SCMOD 安装、依赖/冲突检查、播放集切换和存档写入仍待接入。

## 当前功能

首次启动会先显示语言与主题色引导，保存后进入首页。选择仅作为初始偏好，之后仍可在右上角和设置中修改。已有有效配置的用户不会重复看到引导。

- **玩家界面**：沉浸式标题栏、完整 DAWN Logo、Windows 应用图标、随窗口铺满的布局，以及使用游戏截图的玻璃首页卡片。
- **内容管理**：统一展示扫描文件与 `.scp` 登记内容，提供全部 / 地图 / 资产 / 模组 / 原版 / 其他分类、详情面板、名称 / 大小 / 更新时间排序及每页 10 / 20 / 50 项分页。
- **分类依据**：优先使用 `.scp` 的 `content_kinds`，不根据文件名猜测；无明确类型记录的原生 `.package` 归入“原版”。登记内容与扫描路径去重，多文件模组显示为一个条目。
- **原生包操作**：选择文件与目标目录后安装 `.package`，维护 `.scp` 元数据；移除 Dawn 登记的原生包时保留备份。未登记文件不会被静默删除或覆盖。
- **存档与环境**：扫描区域 / 城市存档，查看状态、定位目录并检查本地环境。
- **语言与外观**：右上角切换简体中文 / English 并保存偏好；默认 Dawn Blue `#0878FE`，支持深浅外观、主题预览、各主题强调色记忆、减少动画及渐变 / 柔光开关。普通表面与提示使用强调色的同色系衍生色，部分底层错误保留原文。

下文的播放集部署、存档自动备份与兼容性报告属于设计目标，并非当前已完成的功能。

## 系列定位

| 项目 | 面向 | 职责 |
|---|---|---|
| [fluffy-open-scp](https://github.com/FluffyChi-Xing/fluffy-open-scp) | Mod 开发者 | SimCity 2013 资产工作台，构建并发布 `.scmod` |
| **fluffy-dawn** | 普通玩家 | 安装/管理 `.scmod`、备份与导入存档、启动游戏 |

两者共享未来的 `openscp-sdk`：`.scmod` 读写、存档读写、依赖与冲突诊断由 SDK 提供；启动器不自建二进制格式解析。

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

## 运行

环境：Windows 10/11 x64、Rust stable、Visual Studio 2022（MSVC）与 Windows SDK。

```bash
cargo run -p dawn
```

首次构建需要编译 GPUI 依赖，耗时取决于硬件与缓存。默认深色 + OpenSCP Blue；设置页可切换深/浅与强调色。

扫描本身为只读；原生包安装与移除会修改选定的游戏目录并更新 `.scp`。游戏运行时禁止这些写入操作。启动游戏、SCMOD 安装、依赖/冲突检查、播放集切换和存档编辑尚未开放。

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
