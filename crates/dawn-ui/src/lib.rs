//! GPUI presentation layer for the SDK-less management preview.

use dawn_app::{DawnState, Page, ScpUiStatus, ToastLevel, format_bytes, format_ms};
use dawn_domain::{DiagnosticLevel, Health, SaveRegion};
use dawn_theme::{AccentPreset, Look, Theme, mix, ui as tk};
use gpui::{
    Animation, AnimationExt, Context, Div, FontWeight, IntoElement, Render, Window, div,
    ease_out_quint, linear_color_stop, linear_gradient, millis, prelude::*, px, relative, rgb,
};

pub struct DawnAppView {
    state: DawnState,
    page_generation: usize,
}

impl DawnAppView {
    pub fn new() -> Self {
        Self {
            state: DawnState::bootstrap(),
            page_generation: 0,
        }
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> Div {
        let t = self.state.theme.tokens;
        let mut nav = div().flex().flex_col().gap(px(tk::space::XS)).w_full();

        for (index, page) in Page::ALL.into_iter().enumerate() {
            let active = self.state.page == page;
            let bg = if active { t.accent_weak } else { t.surface };
            let fg = if active {
                t.accent_foreground
            } else {
                t.text_muted
            };
            let hover = if active {
                t.accent_weak
            } else {
                t.surface_hover
            };

            let mut item = div()
                .id(("nav", index))
                .relative()
                .h(px(tk::size::NAV))
                .px(px(tk::space::MD))
                .rounded_md()
                .flex()
                .items_center()
                .gap(px(tk::space::MD))
                .bg(rgb(bg))
                .text_color(rgb(fg))
                .cursor_pointer()
                .hover(move |style| style.bg(rgb(hover)))
                .transitions(|transitions| {
                    transitions
                        .bg(millis(tk::motion::FAST))
                        .text_color(millis(tk::motion::FAST))
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.page_generation += 1;
                    this.state.set_page(page);
                    cx.notify();
                }))
                .child(
                    div()
                        .w(px(22.))
                        .flex()
                        .justify_center()
                        .text_size(px(15.))
                        .child(page.icon()),
                )
                .child(
                    div()
                        .text_size(px(tk::text::SMALL))
                        .font_weight(FontWeight::MEDIUM)
                        .child(page.title()),
                );

            if active {
                item = item.child(
                    div()
                        .absolute()
                        .left(px(0.))
                        .top(px(9.))
                        .bottom(px(9.))
                        .w(px(3.))
                        .rounded_full()
                        .bg(accent_gradient(&self.state.theme, 180.)),
                );
            }

            nav = nav.child(item);
        }

        div()
            .w(px(tk::size::SIDEBAR))
            .h_full()
            .flex()
            .flex_col()
            .p(px(tk::space::LG))
            .gap(px(tk::space::LG))
            .bg(rgb(t.surface))
            .border_r_1()
            .border_color(rgb(t.border))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(tk::space::MD))
                    .px(px(tk::space::SM))
                    .pt(px(tk::space::SM))
                    .pb(px(tk::space::XL))
                    .child(
                        div()
                            .size(px(38.))
                            .rounded_xl()
                            .bg(accent_gradient(&self.state.theme, 135.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(rgb(t.primary_foreground))
                            .text_size(px(18.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("◐"),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(
                                div()
                                    .text_size(px(17.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("fluffy-dawn"),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .letter_spacing(px(1.0))
                                    .text_color(rgb(t.text_subtle))
                                    .child("OPENSCP ECOSYSTEM"),
                            ),
                    ),
            )
            .child(nav)
            .child(div().flex_1())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(tk::space::SM))
                    .p(px(tk::space::MD))
                    .rounded_lg()
                    .bg(rgb(t.surface_elevated))
                    .border_1()
                    .border_color(rgb(t.border))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(tk::space::SM))
                            .child(div().size(px(7.)).rounded_full().bg(rgb(t.warning)))
                            .child(
                                div()
                                    .text_size(px(tk::text::MICRO))
                                    .text_color(rgb(t.text_muted))
                                    .child("openscp-sdk 未接入"),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(rgb(t.text_subtle))
                            .child("v0.1.0 · 只读预览版"),
                    ),
            )
    }

    fn header(&self, cx: &mut Context<Self>) -> Div {
        let t = self.state.theme.tokens;
        div()
            .h(px(tk::size::HEADER))
            .px(px(tk::space::SECTION))
            .flex()
            .items_center()
            .justify_between()
            .bg(rgb(t.bg))
            .border_b_1()
            .border_color(rgb(t.border))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(tk::space::XS))
                    .child(
                        div()
                            .text_size(px(tk::text::H1))
                            .font_weight(FontWeight::SEMIBOLD)
                            .line_height(relative(1.2))
                            .child(self.state.page.title()),
                    )
                    .child(
                        div()
                            .text_size(px(tk::text::CAPTION))
                            .text_color(rgb(t.text_muted))
                            .child(self.state.page.subtitle()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(tk::space::SM))
                    .child(
                        secondary_button(&self.state.theme, "刷新")
                            .id("header-refresh")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.refresh();
                                cx.notify();
                            })),
                    )
                    .child(badge(
                        &self.state.theme,
                        "openscp-sdk 未接入",
                        t.warning,
                        mix(t.warning, t.surface, 0.12),
                    )),
            )
    }

    fn status_bar(&self) -> Div {
        let t = self.state.theme.tokens;
        let healthy = self.state.scan.errors.is_empty();
        div()
            .h(px(tk::size::STATUS))
            .px(px(tk::space::XXL))
            .flex()
            .items_center()
            .justify_between()
            .bg(rgb(t.surface))
            .border_t_1()
            .border_color(rgb(t.border))
            .text_size(px(tk::text::MICRO))
            .text_color(rgb(t.text_subtle))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(tk::space::SM))
                    .child(div().size(px(6.)).rounded_full().bg(rgb(if healthy {
                        t.success
                    } else {
                        t.warning
                    })))
                    .child(self.state.status.clone()),
            )
            .child(format!(
                "包 {} · 存档 {} · 播放集 {}",
                self.state.scan.packages.len(),
                self.state.scan.saves.len(),
                self.state.playset.name
            ))
    }

    fn page(&self, cx: &mut Context<Self>) -> Div {
        match self.state.page {
            Page::Home => self.page_home(cx),
            Page::Mods => self.page_mods(cx),
            Page::Saves => self.page_saves(cx),
            Page::Playsets => self.page_playsets(cx),
            Page::Diagnostics => self.page_diagnostics(),
            Page::Settings => self.page_settings(cx),
        }
    }

    fn page_home(&self, cx: &mut Context<Self>) -> Div {
        let t = self.state.theme.tokens;
        let mut root = div()
            .flex()
            .flex_col()
            .gap(px(tk::space::XXL))
            .w_full()
            .max_w(px(tk::size::PAGE_MAX));

        let game = self.state.game();
        let mut hero = hero_card(&self.state.theme);
        hero = hero.child(
            div()
                .flex()
                .items_start()
                .justify_between()
                .gap(px(tk::space::LG))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(tk::space::MD))
                        .child(
                            div()
                                .h(px(2.))
                                .w(px(72.))
                                .rounded_full()
                                .bg(accent_gradient(&self.state.theme, 90.)),
                        )
                        .child(eyebrow(&self.state.theme, "游戏安装"))
                        .child(
                            div()
                                .text_size(px(tk::text::DISPLAY))
                                .font_weight(FontWeight::SEMIBOLD)
                                .line_height(relative(1.15))
                                .child("SimCity (2013)"),
                        )
                        .child(
                            div()
                                .text_size(px(tk::text::SMALL))
                                .text_color(rgb(t.text_muted))
                                .child(match game {
                                    Some(game) => format!(
                                        "{} · 顶层 {} 个包 · 产品 {}",
                                        game.source,
                                        game.package_count,
                                        if game.products.is_empty() {
                                            "未知".to_string()
                                        } else {
                                            game.products.join(", ")
                                        }
                                    ),
                                    None => "尚未检测到游戏安装".to_string(),
                                }),
                        ),
                )
                .child(if game.is_some() {
                    badge(
                        &self.state.theme,
                        "已检测",
                        t.success,
                        mix(t.success, t.surface, 0.14),
                    )
                } else {
                    badge(
                        &self.state.theme,
                        "未检测",
                        t.danger,
                        mix(t.danger, t.surface, 0.14),
                    )
                }),
        );

        if let Some(game) = game {
            hero = hero.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(tk::space::SM))
                    .p(px(tk::space::MD))
                    .rounded_md()
                    .bg(rgb(t.surface_elevated))
                    .child(path_line(&self.state.theme, "安装目录", &game.root))
                    .child(path_line(
                        &self.state.theme,
                        "SimCity.exe",
                        game.exe.as_deref().unwrap_or("未找到 SimCity.exe"),
                    )),
            );
        }

        hero = hero.child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(tk::space::SM))
                .pt(px(tk::space::XS))
                .child(disabled_primary_button(
                    &self.state.theme,
                    "启动游戏（待接入）",
                ))
                .child(
                    secondary_button(&self.state.theme, "打开游戏目录")
                        .id("home-open-game")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.status = match this.state.open_game_dir() {
                                Ok(()) => "已打开游戏目录".to_string(),
                                Err(error) => error,
                            };
                            cx.notify();
                        })),
                )
                .child(
                    secondary_button(&self.state.theme, "打开存档目录")
                        .id("home-open-saves")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.status = match this.state.open_save_root() {
                                Ok(()) => "已打开存档目录".to_string(),
                                Err(error) => error,
                            };
                            cx.notify();
                        })),
                ),
        );
        root = root.child(hero);

        root = root.child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(tk::space::LG))
                .w_full()
                .child(stat_card(
                    &self.state.theme,
                    "未登记包",
                    self.state.scan.packages.len().to_string(),
                    "SimCityData 顶层 .package",
                ))
                .child(stat_card(
                    &self.state.theme,
                    "区域存档",
                    self.state.scan.saves.len().to_string(),
                    "Documents\\SimCity\\Games",
                ))
                .child(stat_card(
                    &self.state.theme,
                    "活动播放集",
                    self.state.playset.name.clone(),
                    format!("{} 个成员", self.state.playset.member_count),
                )),
        );

        if !self.state.sdk.is_ready() {
            root = root.child(banner(
                &self.state.theme,
                "当前为无 SDK 预览版",
                "只读扫描已可用。SCMOD 安装、依赖求解、冲突扫描、播放集切换等待 openscp-sdk。",
                t.info,
            ));
        }
        if self.state.game().is_none() {
            root = root.child(banner(
                &self.state.theme,
                "未检测到 SimCity 2013",
                "请确认游戏已通过 EA App/Origin 安装；启动器会继续扫描注册表、常见目录与 D:\\ea-games。",
                t.warning,
            ));
        }
        for error in &self.state.scan.errors {
            root = root.child(banner(&self.state.theme, "扫描警告", error, t.warning));
        }

        let mut recent = card(&self.state.theme).flex_1().min_w(px(360.));
        recent = recent.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(section_title(&self.state.theme, "最近存档"))
                .child(
                    text_button(&self.state.theme, "查看全部")
                        .id("home-all-saves")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.page_generation += 1;
                            this.state.set_page(Page::Saves);
                            cx.notify();
                        })),
                ),
        );
        if self.state.scan.saves.is_empty() {
            recent = recent.child(empty_state(
                &self.state.theme,
                "▤",
                "尚未发现区域存档",
                "启动游戏并保存一个离线城市后，这里会出现区域卡片。",
            ));
        } else {
            for region in self.state.scan.saves.iter().take(3) {
                recent = recent.child(region_row(&self.state.theme, region));
            }
        }

        let quick = card(&self.state.theme).w(px(280.));
        root = root.child(
            div()
                .flex()
                .flex_wrap()
                .items_start()
                .gap(px(tk::space::LG))
                .w_full()
                .child(recent)
                .child(
                    quick
                        .child(section_title(&self.state.theme, "快捷操作"))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(tk::space::SM))
                                .child(
                                    secondary_button(&self.state.theme, "重新扫描")
                                        .id("home-refresh")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.state.refresh();
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    secondary_button(&self.state.theme, "打开数据目录")
                                        .id("home-open-data")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.state.status = match this.state.open_data_dir() {
                                                Ok(()) => "已打开数据目录".to_string(),
                                                Err(error) => error,
                                            };
                                            cx.notify();
                                        })),
                                )
                                .child(disabled_secondary_button(
                                    &self.state.theme,
                                    "导入 .scmod（需 SDK）",
                                )),
                        ),
                ),
        );

        root
    }

    fn page_mods(&self, cx: &mut Context<Self>) -> Div {
        let t = self.state.theme.tokens;
        let total_bytes: u64 = self.state.scan.packages.iter().map(|item| item.size).sum();
        let mut root = div()
            .flex()
            .flex_col()
            .gap(px(tk::space::XXL))
            .w_full()
            .max_w(px(tk::size::PAGE_MAX));

        root = root.child(
            div()
                .flex()
                .items_end()
                .justify_between()
                .gap(px(tk::space::LG))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(tk::space::XS))
                        .child(section_title(&self.state.theme, "游戏目录中的包"))
                        .child(
                            div()
                                .text_size(px(tk::text::CAPTION))
                                .text_color(rgb(t.text_muted))
                                .child("只读扫描；未登记包不会被删除或覆盖。"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(tk::space::SM))
                        .child(disabled_secondary_button(&self.state.theme, "导入 .scmod"))
                        .child(
                            secondary_button(&self.state.theme, "重新扫描")
                                .id("mods-refresh")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.refresh();
                                    cx.notify();
                                })),
                        ),
                ),
        );

        root = root.child(self.native_mods_card(cx));

        root = root.child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(tk::space::SM))
                .child(chip(
                    &self.state.theme,
                    format!("{} 个包", self.state.scan.packages.len()),
                    t.accent_foreground,
                    t.accent_weak,
                ))
                .child(chip(
                    &self.state.theme,
                    format_bytes(total_bytes),
                    t.text_muted,
                    t.surface_hover,
                ))
                .child(chip(
                    &self.state.theme,
                    "全部未管理",
                    t.info,
                    mix(t.info, t.surface, 0.12),
                )),
        );

        root = root.child(banner(
            &self.state.theme,
            "SCMOD 管理等待 SDK",
            "安装、依赖求解、资源重叠与卸载将在 openscp-sdk 接入后启用。当前列表只展示游戏目录里已有的 .package。",
            t.info,
        ));

        let mut list = card(&self.state.theme).p(px(tk::space::SM)).gap(px(2.));
        if self.state.scan.packages.is_empty() {
            list = list.child(empty_state(
                &self.state.theme,
                "包",
                if self.state.game().is_some() {
                    "SimCityData 中没有顶层 .package"
                } else {
                    "先检测游戏安装"
                },
                "检测到游戏后，这里会列出 SimCityData 顶层的 package。",
            ));
        } else {
            for (index, package) in self.state.scan.packages.iter().enumerate() {
                list = list.child(
                    div()
                        .id(("package", index))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(tk::space::LG))
                        .px(px(tk::space::MD))
                        .py(px(tk::space::MD))
                        .rounded_md()
                        .hover(move |style| style.bg(rgb(t.surface_hover)))
                        .transitions(|transitions| transitions.bg(millis(tk::motion::FAST)))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(3.))
                                .min_w_0()
                                .child(
                                    div()
                                        .text_size(px(tk::text::SMALL))
                                        .font_weight(FontWeight::MEDIUM)
                                        .truncate()
                                        .child(package.name.clone()),
                                )
                                .child(
                                    div()
                                        .font_family(tk::FONT_MONO)
                                        .text_size(px(10.5))
                                        .text_color(rgb(t.text_subtle))
                                        .truncate()
                                        .child(package.path.clone()),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(tk::space::MD))
                                .child(
                                    div()
                                        .text_size(px(tk::text::SMALL))
                                        .text_color(rgb(t.text_muted))
                                        .child(format_bytes(package.size)),
                                )
                                .child(
                                    div()
                                        .text_size(px(tk::text::MICRO))
                                        .text_color(rgb(t.text_subtle))
                                        .child(format_ms(package.modified_ms)),
                                )
                                .child(badge(
                                    &self.state.theme,
                                    "未管理",
                                    t.info,
                                    mix(t.info, t.surface, 0.12),
                                )),
                        ),
                );
            }
        }
        root.child(list)
    }

    fn native_mods_card(&self, cx: &mut Context<Self>) -> Div {
        let t = self.state.theme.tokens;
        let mut card = card(&self.state.theme)
            .p(px(tk::space::XXL))
            .gap(px(tk::space::LG));
        card = card.child(
            div()
                .flex()
                .items_start()
                .justify_between()
                .gap(px(tk::space::LG))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(tk::space::XS))
                        .child(section_title(
                            &self.state.theme,
                            "Dawn 管理的原生 Mod",
                        ))
                        .child(
                            div()
                                .text_size(px(tk::text::CAPTION))
                                .line_height(relative(1.55))
                                .text_color(rgb(t.text_muted))
                                .child("兼容历史存量：原生 .package 没有清单、依赖或冲突信息；安装时由你指定目标文件夹。"),
                        ),
                )
                .child(
                    secondary_button(&self.state.theme, "安装原生 .package")
                        .id("install-native-package")
                        .on_click(cx.listener(|this, _, _, cx| {
                            let _ = this.state.install_native_package();
                            cx.notify();
                        })),
                ),
        );

        if self.state.native_mods.is_empty() {
            card = card.child(empty_state(
                &self.state.theme,
                "包",
                "还没有通过 Dawn 安装原生 package",
                "选择 .package 文件和游戏目录内的目标文件夹；Dawn 会记录路径与哈希，并在 .scp 中维护。",
            ));
            return card;
        }

        let mut rows = div().flex().flex_col().gap(px(2.));
        for (index, module) in self.state.native_mods.iter().enumerate() {
            rows = rows.child(
                div()
                    .id(("native-mod", index))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(tk::space::LG))
                    .px(px(tk::space::MD))
                    .py(px(tk::space::MD))
                    .rounded_md()
                    .hover(move |style| style.bg(rgb(t.surface_hover)))
                    .transitions(|transitions| transitions.bg(millis(tk::motion::FAST)))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(3.))
                            .min_w_0()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(tk::space::SM))
                                    .child(
                                        div()
                                            .text_size(px(tk::text::SMALL))
                                            .font_weight(FontWeight::MEDIUM)
                                            .truncate()
                                            .child(module.name.clone()),
                                    )
                                    .child(badge(
                                        &self.state.theme,
                                        "原生",
                                        t.info,
                                        mix(t.info, t.surface, 0.12),
                                    ))
                                    .child(badge(
                                        &self.state.theme,
                                        "兼容性未知",
                                        t.warning,
                                        mix(t.warning, t.surface, 0.12),
                                    )),
                            )
                            .child(
                                div()
                                    .font_family(tk::FONT_MONO)
                                    .text_size(px(10.5))
                                    .text_color(rgb(t.text_subtle))
                                    .truncate()
                                    .child(module.install_path.clone()),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(tk::space::SM))
                            .child(
                                div()
                                    .text_size(px(tk::text::MICRO))
                                    .text_color(rgb(t.text_subtle))
                                    .child(format_bytes(module.size)),
                            )
                            .child(
                                secondary_button(&self.state.theme, "打开位置")
                                    .id(("native-open", index))
                                    .on_click(cx.listener({
                                        let module = module.clone();
                                        move |this, _, _, cx| {
                                            this.state.status = match this
                                                .state
                                                .open_native_mod(&module)
                                            {
                                                Ok(()) => "已打开原生 package 所在目录".to_string(),
                                                Err(error) => error,
                                            };
                                            cx.notify();
                                        }
                                    })),
                            )
                            .child(
                                secondary_button(&self.state.theme, "移除")
                                    .id(("native-remove", index))
                                    .on_click(cx.listener({
                                        let id = module.id.clone();
                                        move |this, _, _, cx| {
                                            let _ = this.state.remove_native_mod(&id);
                                            cx.notify();
                                        }
                                    })),
                            ),
                    ),
            );
        }
        card.child(rows)
    }

    fn page_saves(&self, cx: &mut Context<Self>) -> Div {
        let t = self.state.theme.tokens;
        let mut root = div()
            .flex()
            .flex_col()
            .gap(px(tk::space::XXL))
            .w_full()
            .max_w(px(tk::size::PAGE_MAX));

        root = root.child(
            div()
                .flex()
                .items_end()
                .justify_between()
                .gap(px(tk::space::LG))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(tk::space::XS))
                        .child(section_title(
                            &self.state.theme,
                            format!("区域存档 · {}", self.state.scan.saves.len()),
                        ))
                        .child(
                            div()
                                .font_family(tk::FONT_MONO)
                                .text_size(px(10.5))
                                .text_color(rgb(t.text_subtle))
                                .truncate()
                                .child(format!("扫描根：{}", self.state.scan.save_root)),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(tk::space::SM))
                        .child(
                            secondary_button(&self.state.theme, "打开存档目录")
                                .id("saves-open-root")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.status = match this.state.open_save_root() {
                                        Ok(()) => "已打开存档目录".to_string(),
                                        Err(error) => error,
                                    };
                                    cx.notify();
                                })),
                        )
                        .child(
                            secondary_button(&self.state.theme, "重新扫描")
                                .id("saves-refresh")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.refresh();
                                    cx.notify();
                                })),
                        ),
                ),
        );

        if self.state.scan.saves.is_empty() {
            root = root.child(card(&self.state.theme).child(empty_state(
                &self.state.theme,
                "档",
                "尚未发现区域存档",
                "启动游戏并保存一个离线城市后，这里会出现区域卡片。",
            )));
            return root;
        }

        for (index, region) in self.state.scan.saves.iter().enumerate() {
            let mut region_card = card(&self.state.theme)
                .p(px(tk::space::XXL))
                .gap(px(tk::space::LG));
            region_card = region_card.child(
                div()
                    .flex()
                    .items_start()
                    .justify_between()
                    .gap(px(tk::space::LG))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(tk::space::XS))
                            .child(
                                div()
                                    .text_size(px(tk::text::H2))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .line_height(relative(1.25))
                                    .child(
                                        region
                                            .template
                                            .clone()
                                            .unwrap_or_else(|| "未识别区域".to_string()),
                                    ),
                            )
                            .child(
                                div()
                                    .font_family(tk::FONT_MONO)
                                    .text_size(px(10.5))
                                    .text_color(rgb(t.text_subtle))
                                    .child(format!("{} / {}", region.region_guid, region.box_id)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(tk::space::SM))
                            .child(health_badge(&self.state.theme, region.health))
                            .child(
                                secondary_button(&self.state.theme, "打开")
                                    .id(("region-open", index))
                                    .on_click(cx.listener({
                                        let region = region.clone();
                                        move |this, _, _, cx| {
                                            this.state.status =
                                                match this.state.open_region(&region) {
                                                    Ok(()) => "已打开区域存档".to_string(),
                                                    Err(error) => error,
                                                };
                                            cx.notify();
                                        }
                                    })),
                            ),
                    ),
            );

            region_card = region_card.child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(tk::space::SM))
                    .child(chip(
                        &self.state.theme,
                        format!("{} 个城市", region.cities.len()),
                        t.text_muted,
                        t.surface_hover,
                    ))
                    .child(chip(
                        &self.state.theme,
                        format_bytes(region.bytes),
                        t.text_muted,
                        t.surface_hover,
                    ))
                    .child(chip(
                        &self.state.theme,
                        format!("{} 个文件", region.file_count),
                        t.text_muted,
                        t.surface_hover,
                    ))
                    .child(chip(
                        &self.state.theme,
                        format!("更新 {}", format_ms(region.updated_ms)),
                        t.text_muted,
                        t.surface_hover,
                    )),
            );

            if let Some(detail) = &region.detail {
                region_card = region_card.child(
                    div()
                        .text_size(px(tk::text::CAPTION))
                        .text_color(rgb(t.warning))
                        .child(detail.clone()),
                );
            }

            if !region.cities.is_empty() {
                let mut cities = div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .p(px(tk::space::MD))
                    .rounded_md()
                    .bg(rgb(t.surface_elevated));
                for city in &region.cities {
                    cities = cities.child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .px(px(tk::space::SM))
                            .py(px(tk::space::SM))
                            .child(
                                div()
                                    .text_size(px(tk::text::SMALL))
                                    .child(format!("城市槽位 {}", city.slot)),
                            )
                            .child(
                                div()
                                    .text_size(px(tk::text::MICRO))
                                    .text_color(rgb(t.text_subtle))
                                    .child(format!(
                                        "uid {} · {}",
                                        city.uid
                                            .map(|uid| uid.to_string())
                                            .unwrap_or_else(|| "?".to_string()),
                                        match city.claimed {
                                            Some(true) => "已认领",
                                            Some(false) => "未认领",
                                            None => "状态未知",
                                        }
                                    )),
                            ),
                    );
                }
                region_card = region_card.child(cities);
            }

            root = root.child(region_card);
        }

        root.child(card(&self.state.theme).child(
            div()
                .flex()
                .flex_col()
                .gap(px(tk::space::SM))
                .child(section_title(&self.state.theme, "备份与恢复"))
                .child(
                    div()
                        .text_size(px(tk::text::CAPTION))
                        .line_height(relative(1.55))
                        .text_color(rgb(t.text_muted))
                        .child("区域级备份、恢复与导入导出将在下一阶段接入；当前先保证扫描与目录定位可用。"),
                )
                .child(disabled_secondary_button(
                    &self.state.theme,
                    "备份选中区域（下一阶段）",
                )),
        ))
    }

    fn page_playsets(&self, _cx: &mut Context<Self>) -> Div {
        let t = self.state.theme.tokens;
        let mut root = div()
            .flex()
            .flex_col()
            .gap(px(tk::space::XXL))
            .w_full()
            .max_w(px(tk::size::PAGE_MAX));

        root = root.child(
            card(&self.state.theme)
                .p(px(tk::space::XXL))
                .gap(px(tk::space::LG))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(tk::space::LG))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(tk::space::XS))
                                .child(eyebrow(&self.state.theme, "ACTIVE PLAYSET"))
                                .child(
                                    div()
                                        .text_size(px(tk::text::H1))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(self.state.playset.name.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(tk::text::CAPTION))
                                        .text_color(rgb(t.text_muted))
                                        .child(format!(
                                            "{} 个成员 · 当前活动播放集",
                                            self.state.playset.member_count
                                        )),
                                ),
                        )
                        .child(badge(
                            &self.state.theme,
                            "活动",
                            t.success,
                            mix(t.success, t.surface, 0.14),
                        )),
                )
                .child(
                    div()
                        .text_size(px(tk::text::SMALL))
                        .line_height(relative(1.55))
                        .text_color(rgb(t.text_muted))
                        .child("播放集是逻辑配方，不是文件隔离；切换会改变游戏加载的全部包集合。"),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(tk::space::SM))
                        .child(disabled_secondary_button(&self.state.theme, "新建播放集"))
                        .child(disabled_secondary_button(&self.state.theme, "克隆"))
                        .child(disabled_secondary_button(
                            &self.state.theme,
                            "切换（需 SDK）",
                        )),
                ),
        );

        root = root.child(banner(
            &self.state.theme,
            "播放集管理等待 SDK",
            "内容库、成员启停、兼容报告与事务切换将在 openscp-sdk 接入后启用。当前只展示默认播放集的骨架。",
            t.info,
        ));

        root.child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(tk::space::LG))
                .w_full()
                .child(concept_card(
                    &self.state.theme,
                    "内容库",
                    "全局、去重，同一 Mod 可保留多个版本。",
                ))
                .child(concept_card(
                    &self.state.theme,
                    "播放集",
                    "成员 + 每个播放集的启用状态 + 版本选择。",
                ))
                .child(concept_card(
                    &self.state.theme,
                    "部署",
                    "活动播放集物化为事务式包集合，失败可回滚。",
                )),
        )
    }

    fn page_diagnostics(&self) -> Div {
        let t = self.state.theme.tokens;
        let items = self.state.diagnostics();
        let ok = items
            .iter()
            .filter(|item| item.level == DiagnosticLevel::Ok)
            .count();
        let warn = items
            .iter()
            .filter(|item| matches!(item.level, DiagnosticLevel::Warn | DiagnosticLevel::Error))
            .count();

        let mut root = div()
            .flex()
            .flex_col()
            .gap(px(tk::space::XXL))
            .w_full()
            .max_w(px(tk::size::PAGE_MAX));

        root = root
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(tk::space::SM))
                    .child(chip(
                        &self.state.theme,
                        format!("{} 项正常", ok),
                        t.success,
                        mix(t.success, t.surface, 0.12),
                    ))
                    .child(chip(
                        &self.state.theme,
                        format!("{} 项需关注", warn),
                        t.warning,
                        mix(t.warning, t.surface, 0.12),
                    )),
            )
            .child(banner(
                &self.state.theme,
                "只读诊断",
                "当前版本不写游戏目录，也不启动游戏。所有检查基于文件系统与注册表读取。",
                t.info,
            ));

        let mut list = card(&self.state.theme)
            .p(px(tk::space::MD))
            .gap(px(tk::space::SM));
        for item in items {
            let color = match item.level {
                DiagnosticLevel::Ok => t.success,
                DiagnosticLevel::Info => t.info,
                DiagnosticLevel::Warn => t.warning,
                DiagnosticLevel::Error => t.danger,
            };
            list = list.child(diagnostic_row(
                &self.state.theme,
                color,
                &item.title,
                &item.detail,
            ));
        }
        root = root.child(list);

        root.child(
            card(&self.state.theme).child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(tk::space::SM))
                    .child(section_title(&self.state.theme, "路径"))
                    .child(path_line(
                        &self.state.theme,
                        "数据目录",
                        &self.state.data_dir.to_string_lossy(),
                    ))
                    .child(path_line(
                        &self.state.theme,
                        "设置文件",
                        &self.state.settings_path.to_string_lossy(),
                    ))
                    .child(path_line(
                        &self.state.theme,
                        "存档根",
                        &self.state.scan.save_root,
                    )),
            ),
        )
    }

    fn page_settings(&self, cx: &mut Context<Self>) -> Div {
        let t = self.state.theme.tokens;
        let mut root = div()
            .flex()
            .flex_col()
            .gap(px(tk::space::XXL))
            .w_full()
            .max_w(px(tk::size::PAGE_MAX));

        let mut appearance = card(&self.state.theme)
            .p(px(tk::space::XXL))
            .gap(px(tk::space::XL))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(tk::space::LG))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(tk::space::XS))
                            .child(section_title(&self.state.theme, "外观"))
                            .child(
                                div()
                                    .text_size(px(tk::text::CAPTION))
                                    .text_color(rgb(t.text_muted))
                                    .child("默认深色 + OpenSCP Blue，可切换强调色。"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(tk::space::SM))
                            .child(
                                segment_button(
                                    &self.state.theme,
                                    "深色",
                                    self.state.settings.look == Look::Dark,
                                )
                                .id("look-dark")
                                .on_click(cx.listener(
                                    |this, _, window, cx| {
                                        this.state.set_look(Look::Dark);
                                        window.refresh();
                                        cx.notify();
                                    },
                                )),
                            )
                            .child(
                                segment_button(
                                    &self.state.theme,
                                    "浅色",
                                    self.state.settings.look == Look::Light,
                                )
                                .id("look-light")
                                .on_click(cx.listener(
                                    |this, _, window, cx| {
                                        this.state.set_look(Look::Light);
                                        window.refresh();
                                        cx.notify();
                                    },
                                )),
                            ),
                    ),
            );

        appearance = appearance.child(
            div()
                .flex()
                .flex_col()
                .gap(px(tk::space::MD))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(tk::text::SMALL))
                                .font_weight(FontWeight::MEDIUM)
                                .child("强调色"),
                        )
                        .child(
                            div()
                                .text_size(px(tk::text::MICRO))
                                .text_color(rgb(t.text_subtle))
                                .child(format!(
                                    "默认 #0878FE · 当前 {}",
                                    self.state.theme.accent.label()
                                )),
                        ),
                )
                .child(
                    div().flex().flex_wrap().gap(px(tk::space::SM)).children(
                        AccentPreset::ALL
                            .into_iter()
                            .enumerate()
                            .map(|(index, accent)| {
                                swatch_tile(
                                    &self.state.theme,
                                    accent,
                                    self.state.settings.accent == accent,
                                )
                                .id(("accent", index))
                                .on_click(cx.listener(
                                    move |this, _, window, cx| {
                                        this.state.set_accent(accent);
                                        window.refresh();
                                        cx.notify();
                                    },
                                ))
                            }),
                    ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(tk::space::SM))
                        .pt(px(tk::space::SM))
                        .child(primary_button(&self.state.theme, "主按钮预览"))
                        .child(badge(
                            &self.state.theme,
                            "成功",
                            t.success,
                            mix(t.success, t.surface, 0.14),
                        ))
                        .child(badge(
                            &self.state.theme,
                            "警告",
                            t.warning,
                            mix(t.warning, t.surface, 0.14),
                        ))
                        .child(badge(
                            &self.state.theme,
                            "错误",
                            t.danger,
                            mix(t.danger, t.surface, 0.14),
                        ))
                        .child(
                            secondary_button(&self.state.theme, "恢复默认")
                                .id("theme-reset")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.state.reset_theme();
                                    window.refresh();
                                    cx.notify();
                                })),
                        ),
                ),
        );
        root = root.child(appearance);

        let mut paths = card(&self.state.theme)
            .p(px(tk::space::XXL))
            .gap(px(tk::space::LG))
            .child(section_title(&self.state.theme, "路径"));
        paths = paths
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(tk::space::SM))
                    .p(px(tk::space::MD))
                    .rounded_md()
                    .bg(rgb(t.surface_elevated))
                    .child(path_line(
                        &self.state.theme,
                        "游戏目录",
                        self.state
                            .game()
                            .map(|game| game.root.as_str())
                            .unwrap_or("未检测"),
                    ))
                    .child(path_line(
                        &self.state.theme,
                        "存档目录",
                        &self.state.scan.save_root,
                    ))
                    .child(path_line(
                        &self.state.theme,
                        "数据目录",
                        &self.state.data_dir.to_string_lossy(),
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(tk::space::SM))
                    .child(
                        secondary_button(&self.state.theme, "打开游戏目录")
                            .id("settings-open-game")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.status = match this.state.open_game_dir() {
                                    Ok(()) => "已打开游戏目录".to_string(),
                                    Err(error) => error,
                                };
                                cx.notify();
                            })),
                    )
                    .child(
                        secondary_button(&self.state.theme, "打开存档目录")
                            .id("settings-open-saves")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.status = match this.state.open_save_root() {
                                    Ok(()) => "已打开存档目录".to_string(),
                                    Err(error) => error,
                                };
                                cx.notify();
                            })),
                    )
                    .child(
                        secondary_button(&self.state.theme, "打开数据目录")
                            .id("settings-open-data")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.status = match this.state.open_data_dir() {
                                    Ok(()) => "已打开数据目录".to_string(),
                                    Err(error) => error,
                                };
                                cx.notify();
                            })),
                    )
                    .child(
                        secondary_button(&self.state.theme, "重新检测")
                            .id("settings-refresh")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.refresh();
                                cx.notify();
                            })),
                    ),
            );
        root = root.child(paths);

        let scp = &self.state.scp;
        let (scp_color, scp_bg) = match scp {
            ScpUiStatus::Missing => (t.text_subtle, t.surface_hover),
            ScpUiStatus::Synced { .. } => (t.success, mix(t.success, t.surface, 0.12)),
            ScpUiStatus::Unsupported(_) => (t.warning, mix(t.warning, t.surface, 0.12)),
            ScpUiStatus::Invalid(_) | ScpUiStatus::Error(_) => {
                (t.danger, mix(t.danger, t.surface, 0.12))
            }
        };
        let scp_path = self
            .state
            .scp_path()
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or_else(|| "未检测".to_string());
        root = root.child(
            card(&self.state.theme)
                .p(px(tk::space::XXL))
                .gap(px(tk::space::LG))
                .child(
                    div()
                        .flex()
                        .items_start()
                        .justify_between()
                        .gap(px(tk::space::LG))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(tk::space::XS))
                                .child(section_title(&self.state.theme, "游戏侧元数据"))
                                .child(
                                    div()
                                        .text_size(px(tk::text::CAPTION))
                                        .line_height(relative(1.55))
                                        .text_color(rgb(t.text_muted))
                                        .child("记录安装 Mod、类型、文件路径、依赖与播放集；类似 .minecraft 的索引，不保存游戏内容。"),
                                ),
                        )
                        .child(badge(
                            &self.state.theme,
                            scp.label(),
                            scp_color,
                            scp_bg,
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(tk::space::SM))
                        .p(px(tk::space::MD))
                        .rounded_md()
                        .bg(rgb(t.surface_elevated))
                        .child(path_line(&self.state.theme, "目录", &scp_path))
                        .child(
                            div()
                                .text_size(px(tk::text::CAPTION))
                                .line_height(relative(1.55))
                                .text_color(rgb(t.text_muted))
                                .child(scp.detail()),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(tk::space::SM))
                        .child(
                            secondary_button(&self.state.theme, "写入 / 刷新 .scp")
                                .id("settings-sync-scp")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let _ = this.state.sync_scp();
                                    cx.notify();
                                })),
                        )
                        .child(
                            secondary_button(&self.state.theme, "打开 .scp 目录")
                                .id("settings-open-scp")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.status = match this.state.open_scp_dir() {
                                        Ok(()) => "已打开 .scp 目录".to_string(),
                                        Err(error) => error,
                                    };
                                    cx.notify();
                                })),
                        ),
                ),
        );

        root = root.child(
            card(&self.state.theme)
                .p(px(tk::space::XXL))
                .gap(px(tk::space::LG))
                .child(section_title(&self.state.theme, "OpenSCP SDK"))
                .child(
                    div()
                        .text_size(px(tk::text::SMALL))
                        .line_height(relative(1.55))
                        .text_color(rgb(t.text_muted))
                        .child("状态：未接入。等待 openscp-sdk 发布后启用 SCMOD 安装、依赖求解、冲突扫描与存档写入。"),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(tk::space::SM))
                        .child(chip(
                            &self.state.theme,
                            "SCMOD 安装",
                            t.text_subtle,
                            t.surface_hover,
                        ))
                        .child(chip(
                            &self.state.theme,
                            "依赖 / 冲突",
                            t.text_subtle,
                            t.surface_hover,
                        ))
                        .child(chip(
                            &self.state.theme,
                            "存档写入",
                            t.text_subtle,
                            t.surface_hover,
                        ))
                        .child(chip(
                            &self.state.theme,
                            "播放集切换",
                            t.text_subtle,
                            t.surface_hover,
                        )),
                ),
        );

        root.child(
            card(&self.state.theme).p(px(tk::space::XXL)).child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(tk::space::SM))
                    .child(section_title(&self.state.theme, "关于"))
                    .child(
                        div()
                            .text_size(px(tk::text::SMALL))
                            .text_color(rgb(t.text_muted))
                            .child("fluffy-dawn v0.1.0 · 无 SDK 预览版 · Windows x64"),
                    )
                    .child(
                        div()
                            .font_family(tk::FONT_MONO)
                            .text_size(px(10.5))
                            .text_color(rgb(t.text_subtle))
                            .child(format!("设置文件：{}", self.state.settings_path.display())),
                    )
                    .child(
                        div()
                            .text_size(px(tk::text::MICRO))
                            .text_color(rgb(t.text_subtle))
                            .child("默认主题色来自 OpenSCP #0878FE；强调色切换参考 Horizon。"),
                    ),
            ),
        )
    }
}

impl Default for DawnAppView {
    fn default() -> Self {
        Self::new()
    }
}

impl Render for DawnAppView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.state.theme.tokens;
        let toast = self.state.toast.clone();
        let page = self.page(cx).with_animation(
            ("page", self.page_generation),
            Animation::new(millis(tk::motion::ENTER)).with_easing(ease_out_quint()),
            |element, delta| {
                element
                    .opacity(0.35 + 0.65 * delta)
                    .mt(px(tk::space::MD * (1.0 - delta)))
            },
        );

        let mut root = div()
            .relative()
            .size_full()
            .flex()
            .flex_row()
            .font_family(tk::FONT_SANS)
            .bg(rgb(t.bg))
            .text_color(rgb(t.text))
            .child(self.sidebar(cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(self.header(cx))
                    .child(
                        div()
                            .id("page-scroll")
                            .flex_1()
                            .w_full()
                            .min_w_0()
                            .min_h_0()
                            .overflow_y_scroll()
                            .px(px(tk::space::SECTION))
                            .py(px(tk::space::XXL))
                            .child(div().w_full().flex().justify_center().child(page)),
                    )
                    .child(self.status_bar()),
            );

        if let Some(toast) = toast {
            let color = match toast.level {
                ToastLevel::Info => t.info,
                ToastLevel::Success => t.success,
                ToastLevel::Warning => t.warning,
                ToastLevel::Error => t.danger,
            };
            root = root.child(
                div()
                    .absolute()
                    .right(px(tk::space::XXL))
                    .bottom(px(tk::size::STATUS + tk::space::LG))
                    .w(px(420.))
                    .p(px(tk::space::LG))
                    .rounded_lg()
                    .bg(rgb(t.surface_elevated))
                    .border_1()
                    .border_color(rgb(color))
                    .shadow_md()
                    .flex()
                    .flex_col()
                    .gap(px(tk::space::SM))
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .justify_between()
                            .gap(px(tk::space::MD))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(tk::space::SM))
                                    .child(div().size(px(7.)).rounded_full().bg(rgb(color)))
                                    .child(
                                        div()
                                            .text_size(px(tk::text::SMALL))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(color))
                                            .child(toast.title.clone()),
                                    ),
                            )
                            .child(
                                div()
                                    .id("toast-close")
                                    .cursor_pointer()
                                    .text_size(px(tk::text::MICRO))
                                    .text_color(rgb(t.text_subtle))
                                    .hover(move |style| style.text_color(rgb(t.text)))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.state.dismiss_toast();
                                        cx.notify();
                                    }))
                                    .child("关闭"),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(tk::text::CAPTION))
                            .line_height(relative(1.55))
                            .text_color(rgb(t.text_muted))
                            .child(toast.detail.clone()),
                    ),
            );
        }

        root
    }
}

fn accent_gradient(theme: &Theme, angle: f32) -> gpui::Background {
    linear_gradient(
        angle,
        linear_color_stop(rgb(theme.tokens.primary), 0.),
        linear_color_stop(rgb(theme.tokens.info), 1.),
    )
}

fn card(theme: &Theme) -> Div {
    let t = theme.tokens;
    div()
        .p(px(tk::space::XL))
        .rounded_lg()
        .bg(rgb(t.surface))
        .border_1()
        .border_color(rgb(t.border))
        .shadow_sm()
        .flex()
        .flex_col()
        .gap(px(tk::space::MD))
}

fn hero_card(theme: &Theme) -> Div {
    card(theme).p(px(tk::space::XXL)).gap(px(tk::space::LG))
}

fn section_title(theme: &Theme, label: impl Into<String>) -> Div {
    let _ = theme;
    div()
        .text_size(px(tk::text::H3))
        .font_weight(FontWeight::SEMIBOLD)
        .line_height(relative(1.3))
        .child(label.into())
}

fn eyebrow(theme: &Theme, label: &str) -> Div {
    div()
        .text_size(px(tk::text::MICRO))
        .letter_spacing(px(1.0))
        .text_color(rgb(theme.tokens.text_subtle))
        .font_weight(FontWeight::MEDIUM)
        .child(label.to_string())
}

fn path_line(theme: &Theme, label: &str, value: &str) -> Div {
    let _ = theme;
    div()
        .flex()
        .items_start()
        .gap(px(tk::space::SM))
        .child(
            div()
                .w(px(78.))
                .flex_none()
                .text_size(px(tk::text::MICRO))
                .text_color(rgb(theme.tokens.text_subtle))
                .child(label.to_string()),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .font_family(tk::FONT_MONO)
                .text_size(px(10.5))
                .text_color(rgb(theme.tokens.text_muted))
                .truncate()
                .child(value.to_string()),
        )
}

fn badge(theme: &Theme, label: impl Into<String>, fg: u32, bg: u32) -> Div {
    let _ = theme;
    div()
        .h(px(24.))
        .px(px(tk::space::SM))
        .rounded_full()
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .text_size(px(tk::text::MICRO))
        .font_weight(FontWeight::SEMIBOLD)
        .flex()
        .items_center()
        .child(label.into())
}

fn chip(theme: &Theme, label: impl Into<String>, fg: u32, bg: u32) -> Div {
    let _ = theme;
    div()
        .h(px(26.))
        .px(px(tk::space::SM + 2.))
        .rounded_full()
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .text_size(px(tk::text::MICRO))
        .font_weight(FontWeight::MEDIUM)
        .flex()
        .items_center()
        .child(label.into())
}

fn primary_button(theme: &Theme, label: &str) -> Div {
    let t = theme.tokens;
    div()
        .h(px(tk::size::CONTROL))
        .px(px(tk::space::LG))
        .rounded_md()
        .bg(rgb(t.primary))
        .text_color(rgb(t.primary_foreground))
        .text_size(px(tk::text::SMALL))
        .font_weight(FontWeight::SEMIBOLD)
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .shadow_sm()
        .hover(move |style| style.bg(rgb(t.primary_hover)))
        .transitions(|transitions| transitions.bg(millis(tk::motion::FAST)))
        .child(label.to_string())
}

fn disabled_primary_button(theme: &Theme, label: &str) -> Div {
    let t = theme.tokens;
    div()
        .h(px(tk::size::CONTROL))
        .px(px(tk::space::LG))
        .rounded_md()
        .bg(rgb(t.surface_hover))
        .text_color(rgb(t.text_subtle))
        .text_size(px(tk::text::SMALL))
        .font_weight(FontWeight::MEDIUM)
        .flex()
        .items_center()
        .justify_center()
        .opacity(0.65)
        .child(label.to_string())
}

fn secondary_button(theme: &Theme, label: &str) -> Div {
    let t = theme.tokens;
    div()
        .h(px(tk::size::CONTROL))
        .px(px(tk::space::LG))
        .rounded_md()
        .bg(rgb(t.surface))
        .border_1()
        .border_color(rgb(t.border))
        .text_color(rgb(t.text))
        .text_size(px(tk::text::SMALL))
        .font_weight(FontWeight::MEDIUM)
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |style| style.bg(rgb(t.surface_hover)))
        .transitions(|transitions| transitions.bg(millis(tk::motion::FAST)))
        .child(label.to_string())
}

fn disabled_secondary_button(theme: &Theme, label: &str) -> Div {
    let t = theme.tokens;
    div()
        .h(px(tk::size::CONTROL))
        .px(px(tk::space::LG))
        .rounded_md()
        .bg(rgb(t.surface_hover))
        .border_1()
        .border_color(rgb(t.border))
        .text_color(rgb(t.text_subtle))
        .text_size(px(tk::text::SMALL))
        .flex()
        .items_center()
        .justify_center()
        .opacity(0.7)
        .child(label.to_string())
}

fn text_button(theme: &Theme, label: &str) -> Div {
    let t = theme.tokens;
    div()
        .text_size(px(tk::text::CAPTION))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(t.primary))
        .cursor_pointer()
        .hover(move |style| style.text_color(rgb(t.primary_hover)))
        .transitions(|transitions| transitions.text_color(millis(tk::motion::FAST)))
        .child(label.to_string())
}

fn segment_button(theme: &Theme, label: &str, selected: bool) -> Div {
    let t = theme.tokens;
    div()
        .h(px(tk::size::CONTROL))
        .px(px(tk::space::MD))
        .rounded_md()
        .bg(rgb(if selected { t.accent_weak } else { t.surface }))
        .border_1()
        .border_color(rgb(if selected { t.primary } else { t.border }))
        .text_color(rgb(if selected {
            t.accent_foreground
        } else {
            t.text_muted
        }))
        .text_size(px(tk::text::CAPTION))
        .font_weight(FontWeight::MEDIUM)
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |style| {
            style.bg(rgb(if selected {
                t.accent_weak
            } else {
                t.surface_hover
            }))
        })
        .transitions(|transitions| transitions.bg(millis(tk::motion::FAST)))
        .child(label.to_string())
}

fn swatch_tile(theme: &Theme, accent: AccentPreset, selected: bool) -> Div {
    let t = theme.tokens;
    div()
        .flex()
        .items_center()
        .gap(px(tk::space::SM))
        .px(px(tk::space::MD))
        .py(px(tk::space::SM))
        .rounded_md()
        .bg(rgb(if selected { t.accent_weak } else { t.surface }))
        .border_1()
        .border_color(rgb(if selected { t.primary } else { t.border }))
        .cursor_pointer()
        .hover(move |style| style.bg(rgb(t.surface_hover)))
        .transitions(|transitions| transitions.bg(millis(tk::motion::FAST)))
        .child(
            div()
                .size(px(18.))
                .rounded_full()
                .bg(rgb(accent.base_rgb())),
        )
        .child(
            div()
                .text_size(px(tk::text::MICRO))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(if selected {
                    t.accent_foreground
                } else {
                    t.text_muted
                }))
                .child(accent.label()),
        )
}

fn banner(theme: &Theme, title: &str, detail: &str, color: u32) -> Div {
    let t = theme.tokens;
    div()
        .relative()
        .overflow_hidden()
        .p(px(tk::space::LG))
        .pl(px(tk::space::XL))
        .rounded_lg()
        .bg(rgb(mix(color, t.surface, 0.08)))
        .border_1()
        .border_color(rgb(mix(color, t.border, 0.35)))
        .flex()
        .flex_col()
        .gap(px(tk::space::XS))
        .child(
            div()
                .absolute()
                .left(px(0.))
                .top(px(0.))
                .bottom(px(0.))
                .w(px(3.))
                .bg(rgb(color)),
        )
        .child(
            div()
                .text_size(px(tk::text::SMALL))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(color))
                .child(title.to_string()),
        )
        .child(
            div()
                .text_size(px(tk::text::CAPTION))
                .line_height(relative(1.55))
                .text_color(rgb(t.text_muted))
                .child(detail.to_string()),
        )
}

fn stat_card(theme: &Theme, label: &str, value: String, detail: impl Into<String>) -> Div {
    let t = theme.tokens;
    card(theme)
        .flex_1()
        .min_w(px(190.))
        .p(px(tk::space::LG))
        .gap(px(tk::space::SM))
        .child(eyebrow(theme, label))
        .child(
            div()
                .text_size(px(28.))
                .font_weight(FontWeight::SEMIBOLD)
                .line_height(relative(1.1))
                .child(value),
        )
        .child(
            div()
                .text_size(px(tk::text::MICRO))
                .text_color(rgb(t.text_muted))
                .child(detail.into()),
        )
}

fn concept_card(theme: &Theme, title: &str, body: &str) -> Div {
    card(theme)
        .flex_1()
        .min_w(px(200.))
        .p(px(tk::space::LG))
        .gap(px(tk::space::SM))
        .child(
            div()
                .text_size(px(tk::text::H3))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title.to_string()),
        )
        .child(
            div()
                .text_size(px(tk::text::CAPTION))
                .line_height(relative(1.55))
                .text_color(rgb(theme.tokens.text_muted))
                .child(body.to_string()),
        )
}

fn empty_state(theme: &Theme, glyph: &str, title: &str, detail: &str) -> Div {
    let t = theme.tokens;
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(tk::space::SM))
        .py(px(tk::space::PAGE))
        .child(
            div()
                .size(px(44.))
                .rounded_full()
                .bg(rgb(t.accent_weak))
                .flex()
                .items_center()
                .justify_center()
                .text_color(rgb(t.accent_foreground))
                .text_size(px(18.))
                .child(glyph.to_string()),
        )
        .child(
            div()
                .text_size(px(tk::text::BODY))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title.to_string()),
        )
        .child(
            div()
                .max_w(px(420.))
                .text_size(px(tk::text::CAPTION))
                .line_height(relative(1.55))
                .text_color(rgb(t.text_muted))
                .child(detail.to_string()),
        )
}

fn diagnostic_row(theme: &Theme, color: u32, title: &str, detail: &str) -> Div {
    let t = theme.tokens;
    div()
        .flex()
        .items_start()
        .gap(px(tk::space::MD))
        .p(px(tk::space::MD))
        .rounded_md()
        .bg(rgb(t.surface_elevated))
        .child(div().mt(px(5.)).size(px(8.)).rounded_full().bg(rgb(color)))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.))
                .min_w_0()
                .child(
                    div()
                        .text_size(px(tk::text::SMALL))
                        .font_weight(FontWeight::MEDIUM)
                        .child(title.to_string()),
                )
                .child(
                    div()
                        .text_size(px(tk::text::CAPTION))
                        .line_height(relative(1.55))
                        .text_color(rgb(t.text_muted))
                        .child(detail.to_string()),
                ),
        )
}

fn health_badge(theme: &Theme, health: Health) -> Div {
    let t = theme.tokens;
    let (label, color) = match health {
        Health::Healthy => ("正常", t.success),
        Health::Incomplete => ("不完整", t.warning),
        Health::Unreadable => ("不可读", t.danger),
    };
    badge(theme, label, color, mix(color, t.surface, 0.14))
}

fn region_row(theme: &Theme, region: &SaveRegion) -> Div {
    let t = theme.tokens;
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(tk::space::LG))
        .px(px(tk::space::SM))
        .py(px(tk::space::MD))
        .rounded_md()
        .hover(move |style| style.bg(rgb(t.surface_hover)))
        .transitions(|transitions| transitions.bg(millis(tk::motion::FAST)))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.))
                .min_w_0()
                .child(
                    div()
                        .text_size(px(tk::text::SMALL))
                        .font_weight(FontWeight::MEDIUM)
                        .child(
                            region
                                .template
                                .clone()
                                .unwrap_or_else(|| "未识别区域".to_string()),
                        ),
                )
                .child(
                    div()
                        .text_size(px(tk::text::MICRO))
                        .text_color(rgb(t.text_subtle))
                        .child(format!(
                            "{} 个城市 · {} · {}",
                            region.cities.len(),
                            format_bytes(region.bytes),
                            format_ms(region.updated_ms)
                        )),
                ),
        )
        .child(health_badge(theme, region.health))
}
