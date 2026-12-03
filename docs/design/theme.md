# 主题与配色设计

- 日期：2026-12-03
- 状态：设计与早期实现（主题切换已可运行）
- 相关文档：[产品篇](overview.md) · [播放集设计](playsets.md) · [开发计划](development-plan.md) · [技术架构](architecture.md) · [界面与交互](ui.md)
- 外部参考：[OpenSCP](https://github.com/FluffyChi-Xing/fluffy-open-scp)（默认主题色来源）· [Horizon](https://playhorizon.dev)（GPUI 主题/强调色切换参考）

---

## 当前实现（2026-12-03）

- 默认主题为 Dawn Blue，品牌色 `#0878FE`，默认深色。琥珀色仅为可选强调色，不是品牌默认。
- 提供 Dawn Blue、Horizon、Sunrise、Hypr Neon、Deep Ocean 主题预览及预设强调色，并记住各主题的强调色。普通背景、表面、边框、悬停与信息提示由当前强调色派生，不再混用固定棕色表面和蓝色信息提示。成功、警告、错误保留语义颜色。
- 浅色外观、配置兼容迁移、对比度检查和减少动画已实现；跟随系统及自定义 HEX 尚未实现。
- 渐变与柔光可切换；首页已使用半透明蒙层和背景模糊，尚无玻璃 / 模糊强度滑杆。
- Logo 使用完整原图，界面以圆角方形容器显示；Windows 图标仅缩放并处理外角透明度，不裁切主体。

以下章节包含早期设计目标；当前支持范围以上述说明为准。


## 1. 结论

| 项目 | 决定 |
|---|---|
| 默认强调色（accent/brand） | **`#0878FE`**，与 OpenSCP 品牌色一致 |
| 默认外观 | **深色**（与 OpenSCP `defaultDarkMode = true` 一致） |
| 可选外观 | 深色 / 浅色 / 跟随系统 |
| 强调色切换 | 支持预设色板 + 自定义 HEX；切换立即生效，无需重启 |
| 配色来源 | 浅色/深色中性色与语义色沿用 OpenSCP design tokens；强调色可替换 |
| 主题实现 | 独立纯 Rust crate `dawn-theme`（不依赖 GPUI）+ `dawn-ui` 适配层 |
| 对比度 | 所有文本/按钮/焦点环通过 WCAG AA 测试；自定义色自动调整到可读范围 |
| 动效/特效 | 默认克制；发光/渐变可选，玻璃/模糊不在 MVP |

OpenSCP 的证据：

- `src/config/app.ts`：`themeColor: '#0878FE'`、`defaultDarkMode: true`
- `src/styles/main.css`：`--fluffy-brand: #0878fe`
- `src/styles/tokens.css`：`--brand: var(--fluffy-brand, #0878FE)`；浅色/深色中性色与语义色

**为什么默认深色：** 与 OpenSCP 的默认外观保持一致，便于两个产品在截图、文档和品牌上形成连续感；玩家仍可切换浅色或跟随系统。

---

## 2. 色板

### 2.1 浅色

| Token | 值 | 用途 |
|---|---|---|
| `bg` | `#EDF2F8` | 窗口背景 |
| `surface` | `#FFFFFF` | 卡片、面板 |
| `surface_elevated` | `#FBFCFE` | 浮层、对话框 |
| `surface_hover` | `#E6EDF5` | 悬浮/选中底 |
| `text` | `#0E1728` | 主文本 |
| `text_muted` | `#384D66` | 说明文本 |
| `text_subtle` | `#52667D` | 弱说明、占位 |
| `border` | `#CBD5DF` | 分隔线、输入框 |
| `border_strong` | `#9CAABC` | 强调边框 |
| `primary` | `mix(#0878FE 76%, #001F5B)` ≈ `#0663D7` | 主按钮、链接、焦点 |
| `primary_hover` | `mix(primary 84%, black)` ≈ `#0553B5` | 主按钮悬浮 |
| `primary_foreground` | `#FFFFFF` | 主按钮文字 |
| `accent_weak` | `rgba(8,120,254,0.09)` | 选中底、徽标底 |
| `accent_foreground` | `mix(primary 84%, text)` ≈ `#0757BB` | 弱强调文字 |
| `success` | `#005D43` | 成功 |
| `warning` | `#955B01` | 警告 |
| `danger` | `#BD0101` | 错误、破坏性操作 |
| `info` | `#0149B2` | 信息 |
| `ring` | `primary` | 焦点环 |

### 2.2 深色

| Token | 值 | 用途 |
|---|---|---|
| `bg` | `#0C152A` | 窗口背景 |
| `surface` | `#131E36` | 卡片、面板 |
| `surface_elevated` | `#182542` | 浮层、对话框 |
| `surface_hover` | `#1D2B40` | 悬浮/选中底 |
| `text` | `#EDF3F7` | 主文本 |
| `text_muted` | `#9CAABC` | 说明文本 |
| `text_subtle` | `#78899F` | 弱说明、占位 |
| `border` | `#223349` | 分隔线、输入框 |
| `border_strong` | `#384D66` | 强调边框 |
| `primary` | `#0878FE` 自动压暗（OpenSCP Blue ≈ `#0871EF`） | 主按钮、链接、焦点 |
| `primary_hover` | `mix(primary 86%, white)` ≈ `#2B8BFE` | 主按钮悬浮 |
| `primary_foreground` | `#FFFFFF` | 主按钮文字 |
| `accent_weak` | `rgba(8,120,254,0.18)` | 选中底、徽标底 |
| `accent_foreground` | `mix(primary 55%, white)` ≈ `#77B5FE` | 弱强调文字 |
| `success` | `#50DC64` | 成功 |
| `warning` | `#FEBD05` | 警告 |
| `danger` | `#FC5D4F` | 错误、破坏性操作 |
| `info` | `#66B2FC` | 信息 |
| `ring` | `mix(primary 72%, white)` ≈ `#4D9EFE` | 焦点环 |

> 以上派生值使用 OpenSCP 的 `color-mix` 公式；实现时由 `dawn-theme` 计算，不在组件中硬编码。品牌/强调色保持 `#0878FE`；主按钮 `primary` 会为满足白字 4.5:1 自动压暗，OpenSCP Blue 实测约 `#0871EF`。

---

## 3. 强调色切换

### 3.1 预设

| 预设 | 基准色 | 说明 |
|---|---|---|
| **OpenSCP Blue**（默认） | `#0878FE` | 与 OpenSCP 品牌一致 |
| Violet | `#7A5AF8` | Horizon 默认色系的对照 |
| Teal | `#0E9F9A` | |
| Green | `#2F9E44` | |
| Amber | `#D98E04` | |
| Red | `#D64545` | |
| Pink | `#D6409F` | |
| Custom | 用户输入 HEX | 6 位 sRGB；自动校验/调整 |

预设色值是 Dawn 自己的取值，参考 Horizon 的“预设 + 自定义 HEX”结构，不直接复制其品牌色。

### 3.2 自定义色规则

1. 接受 `#RRGGBB`；拒绝透明度、短写、非 sRGB。
2. 转 OKLCH，保留色相，限制色度范围，调整明度使：
   - 主按钮白字对比度 ≥ 4.5:1；
   - 强调色在 `bg`/`surface` 上 ≥ 3:1；
   - 焦点环 ≥ 3:1；
   - 弱强调背景上的文字 ≥ 4.5:1。
3. 若输入色无法满足，向安全方向调整明度并展示最终色值；不静默变成另一个色相。
4. 自定义色按外观（浅/深）分别解析；切换外观保持同一色相。

### 3.3 运行时切换

- 设置保存在 `settings.json` 的 `ui.theme`；修改后立即重算 `ResolvedTheme`。
- GPUI 层通过全局 `Theme`（或 `ThemeService`）更新 token，并刷新视图；**不重建窗口、不重启**。
- 目标：切换后首帧 ≤ 16 ms；后续帧无 > 16 ms 的尖峰（Horizon 的实测目标是首帧 ~100 ms、后续 < 8 ms，Dawn 以更保守的 16 ms 为预算）。
- 主题切换不能改变业务状态、布局尺寸或滚动位置。
- 启动时读取设置后再创建窗口，避免“先浅色后深色”的闪烁；若必须延迟，先使用同底色的纯色窗口。

### 3.4 每个主题记住强调色（P1）

Horizon 的每个主题会记住自己的强调色。Dawn MVP 只有“深/浅 + 强调色”，因此使用单一强调色；后续引入完整主题预设时，增加：

```json
"theme": {
  "preset": "openscp",
  "look": "dark",
  "accent_by_preset": {
    "openscp": "openscp-blue",
    "violet": "violet"
  }
}
```

切换完整主题时恢复该主题上次的强调色；用户显式修改后写入对应主题。

---

## 4. 布局、排版与动效 token

`dawn-theme::ui` 是 UI 尺寸的唯一来源；`dawn-ui` 的组件只消费 token，不散落硬编码尺寸。

### 4.1 间距

| Token | px | 典型用途 |
|---|---|---|
| `space::XS` | 4 | 图标与文字、紧凑元数据 |
| `space::SM` | 8 | 行内控件、按钮组 |
| `space::MD` | 12 | 卡片内部小分组 |
| `space::LG` | 16 | 卡片间距、区块内分组 |
| `space::XL` | 20 | 卡片内边距 |
| `space::XXL` | 24 | 区块间距、大卡片内边距 |
| `space::SECTION` | 32 | 页面左右留白 |
| `space::PAGE` | 40 | 空状态/页面级留白 |

### 4.2 圆角与控件尺寸

| Token | px | 用途 |
|---|---|---|
| `radius::SM` | 6 | 小标签、内嵌块 |
| `radius::MD` | 10 | 按钮、输入、列表行 |
| `radius::LG` | 14 | 卡片、面板 |
| `radius::XL` | 18 | 品牌标记、浮层 |
| `size::CONTROL` | 38 | 按钮高度 |
| `size::NAV` | 42 | 侧栏导航项 |
| `size::SIDEBAR` | 236 | 侧栏宽度 |
| `size::HEADER` | 76 | 顶栏高度 |
| `size::STATUS` | 32 | 状态栏 |
| `size::PAGE_MAX` | 1120 | 内容最大宽度 |

### 4.3 字体与字号

| Token | px | 用途 |
|---|---|---|
| `text::DISPLAY` | 30 | 首页主标题 |
| `text::H1` | 24 | 页面标题 |
| `text::H2` | 18 | 区域/播放集标题 |
| `text::H3` | 16 | 卡片区块标题 |
| `text::BODY` | 14 | 正文 |
| `text::SMALL` | 13 | 控件、列表主文本 |
| `text::CAPTION` | 12 | 说明、辅助信息 |
| `text::MICRO` | 11 | 徽标、标签、路径 |

字体：`Microsoft YaHei UI`（界面）；`Cascadia Mono`（路径、哈希、ID）。标题行高 1.15–1.3；正文 1.55。

### 4.4 动效

| 场景 | 规则 |
|---|---|
| 页面切换 | 240 ms ease-out；透明度 0.35→1，向上位移 12px；不用逐项 stagger |
| Hover | 120 ms 颜色/背景过渡；只用于可交互元素 |
| 主题切换 | 即时重算 token；整窗刷新，不重建窗口、不重载数据 |
| 按压反馈 | 优先用颜色/透明度；需要缩放时固定 0.96 |
| 减少动态 | 跟随系统；GPUI `reduce_motion` 时直接渲染静态状态 |
| 高频交互 | 不做一次性入场动画；列表滚动/输入不加动效 |

**禁止：** `transition: all` 等无差别过渡；对每次 hover/keystroke 播放入场动画；用动画替代静态状态提示。

## 5. 主题数据模型

```rust
// crates/dawn-theme（纯 Rust，不依赖 GPUI）
pub enum Look { Light, Dark }
pub enum LookPreference { Light, Dark, System }

pub enum AccentPreset {
    OpenScpBlue,
    Violet,
    Teal,
    Green,
    Amber,
    Red,
    Pink,
}

pub enum Accent {
    Preset(AccentPreset),
    Custom(Rgb),
}

pub struct ThemeSettings {
    pub look: LookPreference,
    pub accent: Accent,
    pub effects: Effects,
}

pub struct Effects {
    pub reduced_motion: ReducedMotion, // System / Always / Never
    pub glow: bool,                    // 默认 false
    pub gradients: bool,               // 默认 false
}

pub struct ResolvedTheme {
    pub look: Look,
    pub tokens: Tokens,       // bg/surface/text/primary/... 全部语义 token
    pub accent: Rgb,          // 解析/调整后的实际色
    pub contrast: ContrastReport,
}
```

规则：

- `dawn-theme` 不依赖 GPUI、不读文件、不读系统设置；输入是 `ThemeSettings + system_look`。
- `dawn-ui` 只负责把 `Tokens` 映射为 GPUI 的 `Hsla`/`Rgba`/`Background`/`TextStyle`。
- 组件只使用语义 token，禁止出现十六进制字面量或与主题无关的颜色。
- `ContrastReport` 在 debug 构建和测试中校验；发布构建不因主题失败而崩溃，回退到安全色。

---

## 6. GPUI 集成

- `Theme` 作为 GPUI 全局状态（`cx.set_global(Theme)`）或 `ThemeService` 实体；组件通过 `cx.global::<Theme>()` 读取当前 token。
- 设置变更 → 计算 `ResolvedTheme` → `set_global` → `cx.refresh()`；输入框/滚动位置/焦点保持不变。
- 自定义标题栏、原生控件周边、自绘阴影都使用同一套 token，避免主题切换后残留旧色。
- 图片/图标：使用单色 SVG + `currentColor`，或提供深浅两套资源；不把品牌色烘焙进位图。
- 主题切换不触发数据重载；仅重绘。
- WebView/外部内容（未来内容库网页）通过 CSS 变量桥接同一 token。

---

## 7. 对比度与测试

`dawn-theme` 必须包含以下测试（参考 Horizon 的 WCAG 约束）：

1. 浅色/深色下，所有文本 token 在 `bg`、`surface`、`surface_elevated` 上 ≥ 4.5:1（大字号 ≥ 3:1）。
2. 每个预设强调色 + 自定义色的合法范围：`primary_foreground` 在 `primary` 上 ≥ 4.5:1。
3. 强调色在 `bg`、`surface`、`surface_elevated` 上 ≥ 3:1。
4. 焦点环与相邻背景 ≥ 3:1。
5. 禁用态、错误态、警告态文字可读性。
6. 主题切换快照：同一输入产生确定性的 `ResolvedTheme`（便于回归测试）。
7. 自定义色自动调整后仍满足上述约束；无法满足时返回明确错误而非静默通过。

测试使用合成色板与属性测试（proptest）：随机 sRGB 色相/明度，验证调整算法收敛且不产生 NaN/越界。

---

## 8. 与 OpenSCP / Horizon 的关系

| 维度 | OpenSCP | Horizon | Dawn |
|---|---|---|---|
| 默认色 | 品牌蓝 `#0878FE` | Violet | **OpenSCP 蓝 `#0878FE`** |
| 外观 | 深色默认 + 浅色 | 深/浅 + 多主题 | 深色默认 + 浅色/跟随系统 |
| 强调色切换 | 配置项存在，UI 未强调 | 预设 + 自定义 HEX | 预设 + 自定义 HEX |
| 设计系统 | CSS tokens | `horizon-theme` crate | `dawn-theme` crate |
| 对比度 | CSS 变量 | WCAG 测试 | WCAG 测试 + 属性测试 |
| 特效 | 玻璃/渐变等 | Glow/Gradient/Shine/Glass/Blur | MVP 关闭；后续可选 |
| 运行时切换 | CSS 变量 + `data-theme` | GPUI 全局主题 | GPUI 全局主题 + 即时重绘 |

**不照搬 Horizon 的部分：**

- 不做玻璃/模糊/动态背景：启动器以清晰、性能、可读为先；MVP 不引入 GPU 特效复杂度。
- 不做 11 套完整主题：先做“深/浅 + 强调色”；完整主题预设后置。
- 不做游戏内天空/场景染色：Dawn 没有游戏内渲染权。

---

## 9. 设置界面

设置 → 外观：

```text
外观
  模式        ( ) 深色   ( ) 浅色   ( ) 跟随系统
  强调色      [OpenSCP 蓝] [紫] [青] [绿] [琥珀] [红] [粉] [自定义…]
              当前：#0878FE   [恢复默认]
  预览        按钮 / 开关 / 选中态 / 链接 / 错误提示
  动效        减少动态效果：跟随系统 / 始终 / 关闭
  特效        发光 [ ]   渐变 [ ]（默认关闭）
```

- 强调色切换即时预览；保存后持久化。
- 自定义色显示最终解析色与对比度结果；失败时说明原因。
- “恢复默认”回到 OpenSCP 蓝 + 深色。

---

## 10. 开放问题

| 问题 | 说明 | 计划 |
|---|---|---|
| 完整主题预设 | Horizon 有 11 套主题；Dawn 是否需要背景/字体/形状差异 | P1 评估；MVP 只做强调色 |
| 每个主题记忆强调色 | 需要主题 ID 与映射 | P1 |
| 自定义色范围 | 是否允许极低对比度色并强制调整 | 自动调整 + 明确提示 |
| 主题切换性能 | GPUI 重绘成本 | UI 阶段基准测试 |
| 高对比度模式 | 无障碍需求 | P2 |
| 品牌区分 | 默认与 OpenSCP 相同，是否需要 Dawn 专属次品牌色 | 保持默认一致；可在完整主题中区分 |
