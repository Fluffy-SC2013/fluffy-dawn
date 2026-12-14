use dawn_app::catalog::{self, Category};
mod confirmations;
mod content_cache;
mod gallery;
mod loading;
mod map_diagnostic;
mod motion;
pub use loading::Launcher;
use motion::{PressFeedback, SmoothScroll};
mod i18n;
mod instances;
mod notice;
mod notifications;
use notifications::ImportSource;
mod playsets;
mod playtime;
mod saves;
mod text_layout;
use i18n::tr;
use text_layout::{TextLayoutExt, single_line};
macro_rules! localized_format {
    ($zh:literal, $en:literal $(, $arg:expr)* $(,)?) => {
        if i18n::is_english() { format!($en $(, $arg)*) } else { format!($zh $(, $arg)*) }
    };
}
// GPUI presentation layer for the player launcher.

use dawn_app::{DawnState, Page, ScpUiStatus, ToastLevel, format_bytes, format_ms};
use dawn_domain::{DiagnosticLevel, Health, SaveRegion};
use dawn_theme::{AccentPreset, Look, Palette, Theme, mix, ui as tk};
use gpui::{
    Animation, AnimationExt, Context, Div, FontWeight, IntoElement, Render, Window, div,
    linear_color_stop, linear_gradient, millis, prelude::*, px, relative, rgb,
};

pub struct DawnAppView {
    state: DawnState,
    page_generation: usize,
    map_scan: Option<(usize, Option<String>, Option<dawn_app::MapCheck>)>,
    scrollers: motion::Scrollers,
    scroller_generation: usize,
    modal_closing: bool,
    launching: std::collections::BTreeSet<String>,
    launch_status: dawn_app::launch_status::LaunchStatus,
    tray_sessions: std::collections::BTreeSet<String>,
    playtime: dawn_app::playtime::Playtime,
    onboarding_locale: String,
    onboarding_accent: AccentPreset,
    onboarding_error: Option<String>,
    content_category: Category,
    content_list_height: f32,
    content_page: usize,
    content_page_size: usize,
    content_sort: usize,
    content_selected: Option<String>,
    content_busy: bool,
    expanded_mod: Option<String>,
    pending_catalog: Option<String>,
    entering_page: Option<usize>,
    guide_step: usize,
    visible_regions: usize,
    save_details: bool,
    content_cache: std::cell::RefCell<content_cache::ContentCache>,
    uninstall_confirmation: Option<confirmations::UninstallConfirmation>,
    launch_confirmation: Option<confirmations::LaunchConfirmation>,
    notifications_open: bool,
    expanded_notice: Option<i64>,
    notification_category: Option<dawn_app::NotificationCategory>,
    notification_result: Option<ToastLevel>,
    gallery: Option<gallery::Viewer>,
    save_previews: std::collections::BTreeMap<String, saves::PreviewState>,
    expanded_cities: std::collections::BTreeSet<String>,
    instance_form: Option<instances::InstanceForm>,
    playset_form: Option<playsets::PlaysetForm>,
    playset_menu: Option<playsets::PlaysetMenu>,
    rail_hovered: bool,
    rail_focus: gpui::FocusHandle,
    modal_focus: gpui::FocusHandle,
    return_focus: Option<gpui::FocusHandle>,
    logo: std::sync::Arc<gpui::Image>,
    city_image: std::sync::Arc<gpui::Image>,
}

impl DawnAppView {
    fn new(
        state: DawnState,
        playtime: dawn_app::playtime::Playtime,
        cx: &mut Context<Self>,
    ) -> Self {
        use gpui_ce_elements::editable_text::actions::{DEFAULT_INPUT_CONTEXT, default_bindings};
        cx.bind_keys(default_bindings().as_keybindings(Some(DEFAULT_INPUT_CONTEXT)));
        Self::start_process_polling(cx);
        let onboarding_locale = state.settings.locale.clone();
        let onboarding_accent = state.settings.accent;
        cx.spawn(async move |this, cx| {
            let mut frame_delay = millis(33);
            loop {
                cx.background_executor().timer(frame_delay).await;
                let result = this.update(cx, |this, cx| {
                    if motion::advance(&this.scrollers, this.state.settings.motion) {
                        cx.notify();
                    }
                    if !this.state.notifications.popups.is_empty() {
                        this.state
                            .notifications
                            .popups
                            .retain(|(_, start, _)| start.elapsed().as_secs_f32() < 3.);
                        if this.state.notifications.popups.is_empty() {
                            this.state.dismiss_toast();
                        }
                        cx.notify();
                    }
                    motion::animating(&this.scrollers)
                        || !this.state.notifications.popups.is_empty()
                });
                match result {
                    Ok(active) => frame_delay = millis(if active { 16 } else { 33 }),
                    Err(_) => break,
                }
            }
        })
        .detach();
        Self {
            playtime,
            state,
            onboarding_locale,
            onboarding_accent,
            onboarding_error: None,
            page_generation: 0,
            map_scan: None,
            scrollers: Default::default(),
            scroller_generation: 0,
            modal_closing: false,
            launching: Default::default(),
            launch_status: Default::default(),
            tray_sessions: Default::default(),
            content_category: Category::All,
            content_list_height: 360.,
            content_page: 0,
            content_page_size: 10,
            content_sort: 0,
            content_selected: None,
            content_busy: false,
            expanded_mod: None,
            pending_catalog: None,
            entering_page: None,
            guide_step: 0,
            visible_regions: 4,
            save_details: false,
            content_cache: Default::default(),
            notifications_open: false,
            expanded_notice: None,
            notification_category: None,
            notification_result: None,
            gallery: None,
            uninstall_confirmation: None,
            launch_confirmation: None,
            save_previews: Default::default(),
            expanded_cities: Default::default(),
            instance_form: None,
            playset_form: None,
            playset_menu: None,
            rail_hovered: false,
            rail_focus: cx.focus_handle(),
            modal_focus: cx.focus_handle(),
            return_focus: None,
            logo: std::sync::Arc::new(gpui::Image::from_bytes(
                gpui::ImageFormat::Png,
                include_bytes!("../assets/dawn-logo.png").to_vec(),
            )),
            city_image: std::sync::Arc::new(gpui::Image::from_bytes(
                gpui::ImageFormat::Png,
                include_bytes!("../assets/simcity-city.png").to_vec(),
            )),
        }
    }

    fn onboarding(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.state.theme;
        let t = theme.tokens;
        let mut languages = div().flex().gap(px(10.));
        for (index, locale, label) in [(0, "zh-CN", "简体中文"), (1, "en-US", "English")] {
            languages = languages.child(
                segment_button(theme, label, self.onboarding_locale == locale)
                    .id(("welcome-language", index as usize))
                    .press_feedback()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.onboarding_locale = locale.into();
                        this.onboarding_error = None;
                        cx.notify();
                    })),
            );
        }
        let mut colors = div().flex().flex_wrap().gap(px(10.));
        for (index, accent) in AccentPreset::ALL.into_iter().enumerate() {
            colors = colors.child(
                swatch_tile(theme, accent, self.onboarding_accent == accent)
                    .id(("welcome-accent", index))
                    .press_feedback()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.onboarding_accent = accent;
                        this.state.theme = Theme::resolve(this.state.settings.look, accent)
                            .with_palette(Palette::Brand);
                        this.onboarding_error = None;
                        cx.notify();
                    })),
            );
        }
        let preview = card(theme)
            .w(px(300.))
            .flex_none()
            .gap(px(18.))
            .child(eyebrow(theme, tr("外观预览")))
            .child(
                rounded_image(self.logo.clone())
                    .size(px(80.))
                    .object_fit(gpui::ObjectFit::Contain)
                    .rounded_xl(),
            )
            .child(
                div()
                    .text_size(px(26.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("SimCity"),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(rgb(t.text_muted))
                    .child(tr("明日之城 · 2013")),
            )
            .child(
                div()
                    .h(px(6.))
                    .rounded_full()
                    .bg(accent_gradient(theme, 110.)),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(t.accent_foreground))
                    .child(i18n::theme_name(self.onboarding_accent.label())),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .line_height(relative(1.6))
                    .text_color(rgb(t.text_muted))
                    .child(tr("你的选择将用于启动器的初始外观。")),
            );
        let mut setup = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(26.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(eyebrow(theme, "WELCOME TO DAWN"))
                    .child(
                        div()
                            .text_size(px(34.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(tr("欢迎使用 Dawn")),
                    )
                    .child(
                        div()
                            .text_size(px(14.))
                            .text_color(rgb(t.text_muted))
                            .child(tr("先选一种语言和喜欢的颜色，让 Dawn 更适合你。")),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(section_title(theme, tr("界面语言")))
                    .child(languages),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(section_title(theme, tr("强调色")))
                    .child(colors),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .line_height(relative(1.6))
                    .text_color(rgb(t.text_muted))
                    .child(tr("之后仍可在右上角切换语言，在设置中调整强调色。")),
            );
        if self.onboarding_error.is_some() {
            setup = setup.child(banner(
                theme,
                tr("设置未能保存，请重试"),
                tr("请检查文件夹是否可以读写。"),
                t.danger,
            ));
        }
        setup = setup.child(
            div().flex().child(
                primary_button(theme, tr("进入 Dawn"))
                    .id("welcome-finish")
                    .press_feedback()
                    .active(|s| s.opacity(0.84))
                    .on_click(cx.listener(|this, _, _, cx| {
                        match this
                            .state
                            .complete_onboarding(&this.onboarding_locale, this.onboarding_accent)
                        {
                            Ok(()) => {
                                this.page_generation += 1;
                                this.onboarding_error = None;
                            }
                            Err(error) => this.onboarding_error = Some(error),
                        }
                        cx.notify();
                    })),
            ),
        );
        div().flex_1().min_h_0().flex().flex_col().child(
            div()
                .id("welcome-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .smooth_scroll("onboarding", &self.scrollers, cx)
                .p(px(36.))
                .child(
                    div().w_full().flex().justify_center().child(
                        div()
                            .w_full()
                            .max_w(px(1000.))
                            .flex()
                            .items_start()
                            .gap(px(36.))
                            .child(setup)
                            .child(preview),
                    ),
                ),
        )
    }

    fn titlebar(&self) -> Div {
        let t = self.state.theme.tokens;
        let mut bar = div()
            .h(px(36.))
            .flex_none()
            .flex()
            .items_center()
            .bg(motion::glass_background(&self.state.theme, true))
            .when(motion::BACKDROP_BLUR, |el| el.backdrop_blur(px(8.)))
            .child(
                div()
                    .id("window-drag")
                    .window_control_area(gpui::WindowControlArea::Drag)
                    .flex_1()
                    .h_full()
                    .px(px(18.))
                    .flex()
                    .items_center()
                    .text_size(px(12.))
                    .text_color(rgb(t.text_muted))
                    .gap(px(9.))
                    .child(
                        rounded_image(self.logo.clone())
                            .size(px(26.))
                            .object_fit(gpui::ObjectFit::Contain)
                            .rounded_md(),
                    )
                    .child("fluffy dawn"),
            );
        for (id, label, area) in [
            ("minimize", "−", gpui::WindowControlArea::Min),
            ("maximize", "□", gpui::WindowControlArea::Max),
            ("close", "×", gpui::WindowControlArea::Close),
        ] {
            bar = bar.child(
                div()
                    .id(id)
                    .window_control_area(area)
                    .w(px(46.))
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(rgb(t.surface))
                    .text_size(px(18.))
                    .child(label)
                    .hover(move |s| {
                        s.bg(rgb(if id == "close" {
                            t.danger
                        } else {
                            t.surface_hover
                        }))
                    })
                    .on_click(move |_, window, _| match area {
                        gpui::WindowControlArea::Min => window.minimize_window(),
                        gpui::WindowControlArea::Max => window.zoom_window(),
                        _ => window.remove_window(),
                    }),
            );
        }
        bar
    }

    fn header(&self, cx: &mut Context<Self>) -> Div {
        let mut nav = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .p(px(6.))
            .rounded_xl()
            .bg(motion::glass_background(&self.state.theme, true))
            .when(motion::BACKDROP_BLUR, |el| el.backdrop_blur(px(8.)));
        for (index, page) in Page::ALL.into_iter().enumerate() {
            nav = nav.child(
                segment_button(&self.state.theme, tr(page.title()), self.state.page == page)
                    .id(("navigation", index))
                    .press_feedback()
                    .active(|s| s.opacity(0.84))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.navigate(page, cx);
                    })),
            );
        }
        div()
            .h(px(88.))
            .pl(px(instances::RAIL_OFFSET + 12.))
            .pr(px(28.))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.))
            .child(nav)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(self.notification_button(cx))
                    .child(
                        secondary_button(
                            &self.state.theme,
                            if self.state.settings.locale == "en-US" {
                                tr("中 / EN")
                            } else {
                                tr("中文 / EN")
                            },
                        )
                        .id("switch-language")
                        .press_feedback()
                        .active(|s| s.opacity(0.84))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.toggle_locale();
                            cx.notify();
                        })),
                    ),
            )
    }

    fn page(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        match self.state.page {
            Page::Home => self.page_home(cx),
            Page::Mods => self.page_mods(cx),
            Page::Saves => self.page_saves(cx),
            Page::Playsets => self.page_playsets(window, cx),
            Page::Diagnostics => self.page_diagnostics(cx),
            Page::Settings => self.page_settings(cx),
        }
    }

    fn page_home(&self, cx: &mut Context<Self>) -> Div {
        if self.state.active_instance().is_none() {
            return self.first_instance_home(cx);
        }

        let t = self.state.theme.tokens;
        let hero = div()
            .relative()
            .overflow_hidden()
            .w_full()
            .min_h(px(310.))
            .rounded_xl()
            .bg(if self.state.settings.gradients {
                linear_gradient(
                    120.,
                    linear_color_stop(rgb(t.surface), 0.),
                    linear_color_stop(rgb(mix(self.state.theme.accent_base, t.bg, 0.24)), 1.),
                )
            } else {
                rgb(t.surface).into()
            })
            .border_1()
            .border_color(rgb(t.border))
            .child(
                rounded_image(self.city_image.clone())
                    .absolute()
                    .rounded_xl()
                    .right(px(0.))
                    .bottom(px(0.))
                    .w_full()
                    .h_full()
                    .object_fit(gpui::ObjectFit::Cover),
            )
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded_xl()
                    .size_full()
                    .when(motion::BACKDROP_BLUR, |el| el.backdrop_blur(px(2.)))
                    .bg(gpui::rgba((t.surface << 8) | 0x30)),
            )
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded_xl()
                    .size_full()
                    .bg(linear_gradient(
                        90.,
                        linear_color_stop(gpui::rgba((t.bg << 8) | 0xFF), 0.),
                        linear_color_stop(gpui::rgba((t.bg << 8) | 0x38), 1.),
                    )),
            )
            .child(
                div()
                    .relative()
                    .p(px(34.))
                    .w_full()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(16.))
                    .child(eyebrow(&self.state.theme, tr("当前游戏")))
                    .child(
                        div()
                            .w_full()
                            .min_w_0()
                            .flex_none()
                            .text_size(px(52.))
                            .line_height(relative(1.15))
                            .whitespace_nowrap()
                            .truncate()
                            .font_weight(FontWeight::BOLD)
                            .child(
                                self.state
                                    .active_instance()
                                    .map(|i| i.name.clone())
                                    .unwrap_or_else(|| "SimCity".into()),
                            ),
                    )
                    .child(
                        div()
                            .text_color(rgb(t.text_muted))
                            .text_size(px(15.))
                            .line_height(relative(1.4))
                            .flex_none()
                            .wrapped_text(
                                self.state
                                    .active_instance()
                                    .map(|i| {
                                        if i.version_label.is_empty() {
                                            "SimCity 2013".into()
                                        } else {
                                            format!("SimCity 2013 · {}", i.version_label)
                                        }
                                    })
                                    .unwrap_or_default(),
                            ),
                    )
                    .child(
                        div()
                            .mt(px(12.))
                            .flex()
                            .flex_wrap()
                            .flex_none()
                            .gap(px(12.))
                            .items_center()
                            .child(self.game_launch_button(cx))
                            .child(
                                secondary_button(&self.state.theme, tr("游戏设置"))
                                    .flex_none()
                                    .whitespace_nowrap()
                                    .id("home-instance-settings")
                                    .press_feedback()
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        let id = this.state.settings.active_instance.clone();
                                        this.open_instance_form(id.as_deref(), window, cx);
                                    })),
                            )
                            .child(
                                secondary_button(&self.state.theme, tr("游戏文件"))
                                    .flex_none()
                                    .whitespace_nowrap()
                                    .id("home-game-folder")
                                    .press_feedback()
                                    .active(|s| s.opacity(0.84))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.state.status =
                                            this.state.open_game_dir().err().unwrap_or_else(|| {
                                                tr("已打开游戏文件夹").to_string()
                                            });
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(t.text_muted))
                            .child(self.playtime_description()),
                    ),
            );
        let mut recent = card(&self.state.theme).flex_1().min_w(px(340.)).child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(section_title(&self.state.theme, tr("回到你的城市")))
                .child(
                    text_button(&self.state.theme, tr("查看全部 →"))
                        .id("all-cities")
                        .press_feedback()
                        .active(|s| s.opacity(0.84))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.navigate(Page::Saves, cx);
                        })),
                ),
        );
        if self.state.scan.saves.is_empty() {
            recent = recent.child(empty_state(
                &self.state.theme,
                "⌂",
                tr("还没有城市"),
                tr("保存一个离线城市后，就能在这里找到它。"),
            ));
        }
        for region in self.state.scan.saves.iter().take(3) {
            recent = recent.child(region_row(&self.state.theme, region));
        }
        let collection = card(&self.state.theme)
            .w(px(260.))
            .h_auto()
            .self_start()
            .flex_none()
            .child(eyebrow(&self.state.theme, tr("我的游戏组合")))
            .child(section_title(
                &self.state.theme,
                i18n::collection_name(&self.state.playset.name, self.state.playset.is_builtin),
            ))
            .child(
                div()
                    .text_color(rgb(t.text_muted))
                    .child(tr("把喜欢的模组搭配在一起。")),
            )
            .child(
                secondary_button(&self.state.theme, tr("浏览模组 →"))
                    .id("browse-mods")
                    .press_feedback()
                    .active(|s| s.opacity(0.84))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.navigate(Page::Mods, cx);
                    })),
            );
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(22.))
            .child(hero)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(22.))
                    .items_start()
                    .child(recent)
                    .child(collection),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(
                        secondary_button(&self.state.theme, tr("重新扫描"))
                            .id("home-rescan")
                            .press_feedback()
                            .active(|s| s.opacity(0.84))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.refresh();
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(t.text_muted))
                            .child(
                                if self.state.game().and_then(|g| g.exe.as_ref()).is_some() {
                                    tr("已找到游戏 · 本地内容已更新")
                                } else {
                                    tr("找不到游戏程序，请点「游戏设置」检查安装文件夹")
                                },
                            ),
                    ),
            )
    }

    fn page_mods(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.state.theme;
        let t = theme.tokens;
        let all = self.content_cache.borrow().items.clone();
        let mut items: Vec<_> = all
            .iter()
            .filter(|i| i.matches(self.content_category))
            .collect();
        match self.content_sort {
            1 => items.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.name.cmp(&b.name))),
            2 => items.sort_by(|a, b| {
                b.modified_ms
                    .cmp(&a.modified_ms)
                    .then_with(|| a.name.cmp(&b.name))
            }),
            _ => {}
        }
        let (page, pages, range) =
            catalog::page_range(items.len(), self.content_page, self.content_page_size);
        let visible = &items[range.clone()];
        let selected = self
            .content_selected
            .as_ref()
            .and_then(|id| visible.iter().find(|i| &i.id == id))
            .copied()
            .or_else(|| visible.first().copied());
        let mut tabs = div().flex().flex_wrap().gap(px(6.));
        for (index, category) in Category::ALL.into_iter().enumerate() {
            let count = all.iter().filter(|i| i.matches(category)).count();
            tabs = tabs.child(
                segment_button(
                    theme,
                    &format!("{}  {}", tr(category.label()), count),
                    self.content_category == category,
                )
                .id(("content-category", index))
                .press_feedback()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.content_category = category;
                    this.content_page = 0;
                    this.content_selected = None;
                    cx.notify();
                })),
            );
        }
        let toolbar = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(5.))
                    .child(
                        div()
                            .text_size(px(28.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(tr("我的内容")),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(t.text_muted))
                            .child(localized_format!(
                                "{} 项内容 · {}　可拖入 .scmod 或 .package",
                                "{} items · {}　Drop .scmod or .package files here",
                                all.len(),
                                format_bytes(all.iter().map(|i| i.size).sum())
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(
                        secondary_button(
                            theme,
                            if self.content_busy {
                                tr("正在校验…")
                            } else {
                                tr("导入 .scmod")
                            },
                        )
                        .id("content-import-scmod")
                        .press_feedback()
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.start_import(ImportSource::Archive, window, cx);
                        })),
                    )
                    .child(
                        secondary_button(theme, tr("安装 .package"))
                            .id("content-install")
                            .press_feedback()
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.start_import(ImportSource::Package, window, cx);
                            })),
                    )
                    .child(
                        secondary_button(theme, tr("重新扫描"))
                            .id("content-refresh")
                            .press_feedback()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.refresh();
                                this.content_page = 0;
                                this.content_selected = None;
                                cx.notify();
                            })),
                    ),
            );
        let mut list = card(theme)
            .flex_1()
            .min_w(px(330.))
            .gap(px(8.))
            .child(tabs)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .py(px(10.))
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(t.text_muted))
                            .child(localized_format!(
                                "显示 {}–{} / {} 项",
                                "Showing {}–{} of {}",
                                if items.is_empty() { 0 } else { range.start + 1 },
                                range.end,
                                items.len()
                            )),
                    )
                    .child(
                        secondary_button(
                            theme,
                            match self.content_sort {
                                1 => tr("排序：文件大小"),
                                2 => tr("排序：最近更新"),
                                _ => tr("排序：名称"),
                            },
                        )
                        .id("content-sort")
                        .press_feedback()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.content_sort = (this.content_sort + 1) % 3;
                            this.content_page = 0;
                            this.content_selected = None;
                            cx.notify();
                        })),
                    ),
            );
        let mut rows = div()
            .id(gpui::SharedString::from(format!(
                "content-rows-{}-{}-{}-{}",
                self.content_category as usize, page, self.content_sort, self.content_page_size
            )))
            .h(px(self.content_list_height))
            .flex_none()
            .overflow_y_scroll()
            .smooth_scroll(
                format!(
                    "mod-list-{}-{}-{}-{}",
                    self.content_category as usize, page, self.content_sort, self.content_page_size
                ),
                &self.scrollers,
                cx,
            )
            .flex()
            .flex_col()
            .gap(px(5.));
        if visible.is_empty() {
            rows = rows.child(empty_state(
                theme,
                "—",
                tr("此分类暂无内容"),
                tr("重新扫描，或选择其他分类。未记录具体类型的原生包会归入原版。"),
            ));
        }
        for item in visible {
            let active = selected.is_some_and(|s| s.id == item.id);
            let id = item.id.clone();
            let category = item
                .categories
                .iter()
                .map(|c| tr(c.label()))
                .collect::<Vec<_>>()
                .join(" · ");
            rows = rows.child(
                div()
                    .id(gpui::SharedString::from(format!("content-row-{}", item.id)))
                    .p(px(12.))
                    .rounded_lg()
                    .border_1()
                    .border_color(rgb(if active { t.primary } else { t.surface }))
                    .bg(rgb(if active { t.accent_weak } else { t.surface }))
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(t.surface_hover)))
                    .transitions(|s| {
                        s.bg(motion::transition(220))
                            .border_color(motion::transition(220))
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.content_selected = Some(id.clone());
                        cx.notify();
                    }))
                    .child(
                        div()
                            .size(px(42.))
                            .flex_none()
                            .rounded_lg()
                            .overflow_hidden()
                            .bg(rgb(t.surface_elevated))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(rgb(t.accent_foreground))
                            .text_size(px(11.))
                            .when_some(
                                item.presentation
                                    .avatar
                                    .as_ref()
                                    .and_then(|m| self.cached_content_media(item, m)),
                                |d, path| d.child(rounded_image(path).size_full()),
                            )
                            .when(
                                item.presentation
                                    .avatar
                                    .as_ref()
                                    .and_then(|m| self.cached_content_media(item, m))
                                    .is_none(),
                                |d| d.child(tr(item.categories[0].label())),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(5.))
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .truncate()
                                    .child(item.name.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(rgb(t.text_muted))
                                    .truncate()
                                    .child(format!(
                                        "{} · {} · {}",
                                        category,
                                        format_bytes(item.size),
                                        i18n::message(&format_ms(item.modified_ms))
                                    )),
                            ),
                    )
                    .child(badge(
                        theme,
                        if item.managed
                            && item
                                .archive_hash
                                .as_ref()
                                .is_some_and(|hash| !self.cached_archive_deployed(hash))
                        {
                            if i18n::is_english() {
                                "Update available"
                            } else {
                                "可更新"
                            }
                        } else if item.managed {
                            if !item.native {
                                tr("已安装")
                            } else {
                                tr("已登记")
                            }
                        } else if let Some(attempt) = item
                            .archive_hash
                            .as_deref()
                            .and_then(|h| self.state.install_attempt(h))
                        {
                            match attempt.phase {
                                dawn_app::InstallPhase::Installing => tr("安装中"),
                                dawn_app::InstallPhase::Failed => tr("安装失败"),
                                dawn_app::InstallPhase::Succeeded => tr("待安装"),
                            }
                        } else if item.archive_hash.is_some() {
                            tr("待安装")
                        } else {
                            tr("未管理")
                        },
                        if !item.managed
                            && item
                                .archive_hash
                                .as_deref()
                                .and_then(|h| self.state.install_attempt(h))
                                .is_some_and(|a| a.phase == dawn_app::InstallPhase::Failed)
                        {
                            t.danger
                        } else {
                            t.accent_foreground
                        },
                        t.accent_weak,
                    ))
                    .when(item.managed || item.archive_hash.is_some(), |row| {
                        row.child(self.content_remove_button(item, cx))
                    }),
            );
        }
        list = list.child(rows);
        let mut pager = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .pt(px(16.));
        let mut size_controls = div().flex().gap(px(4.)).items_center().child(
            div()
                .text_size(px(11.))
                .text_color(rgb(t.text_muted))
                .child(tr("每页")),
        );
        for size in [10, 20, 50] {
            size_controls = size_controls.child(
                segment_button(theme, &size.to_string(), self.content_page_size == size)
                    .id(("content-size", size))
                    .press_feedback()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.content_page_size = size;
                        this.content_page = 0;
                        this.content_selected = None;
                        cx.notify();
                    })),
            );
        }
        let mut pages_ui = div().flex().items_center().gap(px(5.));
        if page > 0 {
            pages_ui = pages_ui.child(
                secondary_button(theme, tr("上一页"))
                    .id("content-prev")
                    .press_feedback()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.content_page = page - 1;
                        this.content_selected = None;
                        cx.notify();
                    })),
            );
        } else {
            pages_ui = pages_ui.child(disabled_secondary_button(theme, tr("上一页")));
        }
        for number in 0..pages {
            if pages > 7 && number != 0 && number + 1 != pages && number.abs_diff(page) > 1 {
                if number == 1 || number + 2 == pages {
                    pages_ui = pages_ui.child(div().child("…"));
                }
                continue;
            }
            pages_ui = pages_ui.child(
                segment_button(theme, &(number + 1).to_string(), number == page)
                    .id(("content-page", number))
                    .press_feedback()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.content_page = number;
                        this.content_selected = None;
                        cx.notify();
                    })),
            );
        }
        if page + 1 < pages {
            pages_ui = pages_ui.child(
                secondary_button(theme, tr("下一页"))
                    .id("content-next")
                    .press_feedback()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.content_page = page + 1;
                        this.content_selected = None;
                        cx.notify();
                    })),
            );
        } else {
            pages_ui = pages_ui.child(disabled_secondary_button(theme, tr("下一页")));
        }
        pager = pager.child(size_controls).child(pages_ui);
        list = list.child(pager);
        let detail_container = card(theme)
            .id(gpui::SharedString::from(format!(
                "content-detail-{}",
                selected.map(|i| i.id.as_str()).unwrap_or("empty")
            )))
            .overflow_y_scroll()
            .smooth_scroll(
                format!(
                    "mod-details-{}",
                    selected.map(|i| i.id.as_str()).unwrap_or("empty")
                ),
                &self.scrollers,
                cx,
            )
            .min_w_0()
            .max_h(px(self.content_list_height + 155.))
            .w(px(280.))
            .flex_none()
            .gap(px(16.));
        let mut detail = div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(16.))
            .child(eyebrow(theme, tr("内容详情")));
        if let Some(item) = selected {
            let avatar = item
                .presentation
                .avatar
                .as_ref()
                .and_then(|m| self.cached_content_media(item, m));
            detail = detail.child(mod_identity(
                theme,
                &item.name,
                &item.categories,
                &item.kinds,
                avatar,
            ));
            let size = format_bytes(item.size);
            detail = detail.child(install_note(
                match &item.version {
                    Some(version) => format!("{} {version}  ·  {size}", tr("版本")),
                    None => size,
                },
                t.text_muted,
            ));
            if !item.presentation.authors.is_empty() {
                detail = detail.child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(t.text_muted))
                        .wrapped_text(format!(
                            "{} · {}",
                            tr("作者"),
                            item.presentation.authors.join(", ")
                        )),
                );
            }
            if let Some(hash) = &item.archive_hash {
                if let Some(attempt) = self
                    .state
                    .install_attempt(hash)
                    .filter(|a| a.phase == dawn_app::InstallPhase::Failed)
                {
                    let brief =
                        notice::summarize(ToastLevel::Error, "SCMOD 安装失败", &attempt.detail);
                    let recorded = self.state.notifications.items.iter().any(|entry| {
                        entry.title == "SCMOD 安装失败"
                            && !attempt.detail.is_empty()
                            && entry.detail.starts_with(&attempt.detail)
                    });
                    detail = detail.child(install_feedback(theme, &brief).when(recorded, |el| {
                        el.child(self.history_link("mod-history", cx))
                    }));
                }
                if self.state.active_instance().is_some()
                    && (!item.managed || !self.cached_archive_deployed(hash))
                {
                    let hash = hash.clone();
                    detail = detail.child(
                        primary_button(
                            theme,
                            if self.content_busy {
                                tr("正在校验并安装…")
                            } else if self
                                .state
                                .install_attempt(&hash)
                                .is_some_and(|a| a.phase == dawn_app::InstallPhase::Failed)
                            {
                                tr("重新安装")
                            } else {
                                if self
                                    .state
                                    .library
                                    .iter()
                                    .find(|p| p.archive_hash == hash)
                                    .is_some_and(|p| {
                                        self.state.installed.iter().any(|m| m.id == p.id)
                                    })
                                {
                                    if i18n::is_english() {
                                        "Update in current instance"
                                    } else {
                                        "更新到当前游戏"
                                    }
                                } else {
                                    tr("安装到当前游戏")
                                }
                            },
                        )
                        .id("scmod-install")
                        .press_feedback()
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                this.start_scmod_install(hash.clone(), window, cx);
                            },
                        )),
                    );
                }
            }
            if let Some(license) = &item.presentation.license {
                detail = detail.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(t.text_subtle))
                        .wrapped_text(license),
                );
            }
            let description = self.state.content_text(&item.presentation.description);
            if !description.is_empty() {
                detail = detail.child(
                    div()
                        .text_size(px(13.))
                        .line_height(relative(1.6))
                        .wrapped_text(description),
                );
            }
            let gallery = item
                .presentation
                .gallery
                .iter()
                .filter_map(|media| {
                    self.cached_content_media(item, media)
                        .map(|path| gallery::GalleryImage {
                            path: path.into(),
                            caption: gallery::GalleryCaption::Content(
                                self.state.content_text(&media.caption).to_string(),
                            ),
                        })
                })
                .collect::<Vec<_>>();
            if !gallery.is_empty() {
                detail = detail
                    .child(
                        div()
                            .text_size(px(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(tr("画廊")),
                    )
                    .child(self.gallery_grid(gallery, cx));
            }
            let expanded = self.expanded_mod.as_ref() == Some(&item.id);
            let id = item.id.clone();
            detail = detail.child(
                secondary_button(
                    theme,
                    if expanded {
                        tr("收起详情")
                    } else {
                        tr("更多详情")
                    },
                )
                .id("more-mod-details")
                .press_feedback()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.expanded_mod = (!expanded).then(|| id.clone());
                    cx.notify();
                })),
            );
            if expanded {
                detail = detail.child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(t.text_muted))
                        .child(if item.managed {
                            tr("类型来源：.scp 元数据")
                        } else if item.archive_hash.is_some() {
                            tr("类型来源：SCMOD 清单")
                        } else {
                            tr("未记录具体类型，归入原版。")
                        }),
                );
                if item.managed
                    && !item.native
                    && item.archive_hash.is_none()
                    && item.media_root.is_none()
                {
                    detail = detail.child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(t.text_muted))
                            .child(tr("仅有安装记录；重新导入原始 SCMOD 可补全展示资料。")),
                    );
                }
                for (index, path) in item.paths.iter().enumerate() {
                    detail = detail
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(t.text_subtle))
                                .w_full()
                                .wrapped_text(path),
                        )
                        .child(
                            secondary_button(theme, tr("打开位置"))
                                .id(("content-open", index))
                                .press_feedback()
                                .on_click(cx.listener({
                                    let path = path.clone();
                                    move |this, _, _, cx| {
                                        this.state.status = this
                                            .state
                                            .open_content_location(&path)
                                            .err()
                                            .unwrap_or_else(|| tr("已打开位置").into());
                                        cx.notify();
                                    }
                                })),
                        );
                }
                if let Some(hash) = &item.archive_hash {
                    let mut summary = install_group();
                    let mut capabilities = Vec::new();
                    let mut dependencies = Vec::new();
                    if let Some(instance) = self.state.active_instance() {
                        summary = summary.child(install_heading(format!(
                            "{} · {}",
                            tr("安装目标"),
                            instance.name
                        )));
                    }
                    if let Some(package) =
                        self.state.library.iter().find(|p| &p.archive_hash == hash)
                    {
                        if !package.build_ids.is_empty() {
                            summary = summary.child(install_note(
                                format!("{} · {}", tr("目标构建"), package.build_ids.join(", ")),
                                t.text_muted,
                            ));
                        }
                        let count = package.files.len();
                        summary = summary.child(install_note(
                            i18n::message(&format!("{count} 个内容包 · 统一登记为 1 个 Mod")),
                            t.text_muted,
                        ));
                        for dep in &package.requires {
                            if let Some(name) = dawn_app::installer_capability(&dep.id) {
                                let supported =
                                    dawn_app::installer_capability_supported(&dep.id, &dep.version);
                                let status = if supported {
                                    tr("已支持")
                                } else {
                                    tr("版本不支持")
                                };
                                capabilities.push(
                                    install_group()
                                        .child(install_note(
                                            format!("{} · {status}", tr(name)),
                                            t.text_muted,
                                        ))
                                        .child(install_note(
                                            format!("{} {}", dep.id, dep.version),
                                            t.text_subtle,
                                        )),
                                );
                            } else {
                                let registered = self
                                    .state
                                    .installed
                                    .iter()
                                    .find(|m| m.id == dep.id)
                                    .map(|m| format!("{} · {}", tr("登记版本"), m.version))
                                    .unwrap_or_else(|| tr("Dawn 未登记").to_owned());
                                dependencies.push(
                                    install_group()
                                        .child(install_note(
                                            format!("{} {}", dep.id, dep.version),
                                            t.text_muted,
                                        ))
                                        .child(install_note(registered, t.text_subtle)),
                                );
                            }
                        }
                    }
                    summary =
                        summary.child(install_note(tr("安装时检查依赖与冲突"), t.text_subtle));
                    detail = detail.child(summary);
                    for (title, rows) in [("安装器能力", capabilities), ("Mod 依赖", dependencies)]
                    {
                        if !rows.is_empty() {
                            detail = detail.child(
                                install_group()
                                    .gap(px(9.))
                                    .child(install_heading(tr(title)))
                                    .children(rows),
                            );
                        }
                    }
                }
            }
        } else {
            detail = detail.child(
                div()
                    .text_color(rgb(t.text_muted))
                    .child(tr("选择内容查看详情")),
            );
        }
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(18.))
            .child(toolbar)
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(18.))
                    .child(list)
                    .child(detail_container.child(detail)),
            )
    }

    fn page_saves(&self, cx: &mut Context<Self>) -> Div {
        let t = self.state.theme.tokens;
        let mut root = div().flex().flex_col().gap(px(tk::space::XXL)).w_full();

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
                        .flex_1()
                        .min_w_0()
                        .gap(px(tk::space::XS))
                        .child(section_title(
                            &self.state.theme,
                            localized_format!(
                                "区域存档 · {}",
                                "Cities · {}",
                                self.state.scan.saves.len()
                            ),
                        ))
                        .when(self.save_details, |el| {
                            el.child(
                                div()
                                    .font_family(tk::FONT_MONO)
                                    .text_size(px(10.5))
                                    .text_color(rgb(t.text_subtle))
                                    .wrapped_text(localized_format!(
                                        "存档文件夹：{}",
                                        "Save folder: {}",
                                        self.state.scan.save_root
                                    )),
                            )
                        }),
                )
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .gap(px(tk::space::SM))
                        .child(
                            secondary_button(
                                &self.state.theme,
                                if self.save_details {
                                    tr("收起详情")
                                } else {
                                    tr("更多详情")
                                },
                            )
                            .gap(px(6.))
                            .child(saves::disclosure_chevron(self.save_details, t.text))
                            .id("save-details")
                            .role(gpui::Role::Button)
                            .aria_expanded(self.save_details)
                            .focusable()
                            .tab_stop(true)
                            .focus(move |s| s.border_color(rgb(t.ring)))
                            .press_feedback()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.save_details = !this.save_details;
                                cx.notify();
                            })),
                        )
                        .child(
                            secondary_button(&self.state.theme, tr("打开存档文件夹"))
                                .id("saves-open-root")
                                .press_feedback()
                                .active(|s| s.opacity(0.84))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.status = match this.state.open_save_root() {
                                        Ok(()) => tr("已打开存档文件夹").to_string(),
                                        Err(error) => error,
                                    };
                                    cx.notify();
                                })),
                        )
                        .child(
                            secondary_button(&self.state.theme, tr("重新扫描"))
                                .id("saves-refresh")
                                .press_feedback()
                                .active(|s| s.opacity(0.84))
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
                tr("档"),
                tr("尚未发现区域存档"),
                tr("启动游戏并保存一个离线城市后，这里会出现区域卡片。"),
            )));
            return root;
        }

        for (index, region) in self
            .state
            .scan
            .saves
            .iter()
            .take(self.visible_regions)
            .enumerate()
        {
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
                            .flex_1()
                            .min_w_0()
                            .gap(px(tk::space::XS))
                            .child(
                                div()
                                    .text_size(px(tk::text::H2))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .line_height(relative(1.25))
                                    .wrapped_text(
                                        region
                                            .name
                                            .clone()
                                            .or_else(|| region.template.clone())
                                            .unwrap_or_else(|| tr("未识别区域").to_string()),
                                    ),
                            )
                            .when(self.save_details, |el| {
                                el.child(
                                    div()
                                        .font_family(tk::FONT_MONO)
                                        .text_size(px(10.5))
                                        .text_color(rgb(t.text_subtle))
                                        .wrapped_text(format!(
                                            "{} / {}",
                                            region.region_guid, region.box_id
                                        )),
                                )
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(tk::space::SM))
                            .flex_none()
                            .child(health_badge(&self.state.theme, region.health))
                            .child(
                                secondary_button(&self.state.theme, tr("打开"))
                                    .id(("region-open", index))
                                    .press_feedback()
                                    .on_click(cx.listener({
                                        let region = region.clone();
                                        move |this, _, _, cx| {
                                            this.state.status =
                                                match this.state.open_region(&region) {
                                                    Ok(()) => tr("已打开区域存档").to_string(),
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
                        if i18n::is_english() && region.cities.len() == 1 {
                            "1 city".to_owned()
                        } else {
                            localized_format!("{} 个城市", "{} cities", region.cities.len())
                        },
                        t.text_muted,
                        t.surface_hover,
                    ))
                    .when(self.save_details, |row| {
                        row.child(chip(
                            &self.state.theme,
                            format_bytes(region.bytes),
                            t.text_muted,
                            t.surface_hover,
                        ))
                        .child(chip(
                            &self.state.theme,
                            localized_format!("{} 个文件", "{} files", region.file_count),
                            t.text_muted,
                            t.surface_hover,
                        ))
                    })
                    .child(chip(
                        &self.state.theme,
                        localized_format!("更新 {}", "Updated {}", format_ms(region.updated_ms)),
                        t.text_muted,
                        t.surface_hover,
                    )),
            );

            if let Some(detail) = &region.detail {
                region_card = region_card.child(
                    div()
                        .text_size(px(tk::text::CAPTION))
                        .text_color(rgb(t.warning))
                        .wrapped_text(i18n::message(detail)),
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
                for (city_index, city) in region.cities.iter().enumerate() {
                    cities = cities.child(self.city_disclosure(
                        region,
                        city,
                        index * 1024 + city_index,
                        cx,
                    ));
                }
                region_card = region_card.child(cities);
            }

            root = root.child(region_card);
        }

        if self.visible_regions < self.state.scan.saves.len() {
            root = root.child(
                secondary_button(&self.state.theme, tr("显示更多区域"))
                    .id("more-regions")
                    .press_feedback()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.visible_regions += 4;
                        cx.notify();
                    })),
            );
        }
        root
    }

    fn page_diagnostics(&self, cx: &mut Context<Self>) -> Div {
        let t = self.state.theme.tokens;
        let (map_card, level) = self.map_card(cx);
        let items = self.state.diagnostics();
        let ok = items
            .iter()
            .filter(|item| item.level == DiagnosticLevel::Ok)
            .count()
            + usize::from(level == DiagnosticLevel::Ok);
        let warn = items
            .iter()
            .filter(|item| matches!(item.level, DiagnosticLevel::Warn | DiagnosticLevel::Error))
            .count()
            + usize::from(matches!(
                level,
                DiagnosticLevel::Warn | DiagnosticLevel::Error
            ));

        let mut root = div().flex().flex_col().gap(px(tk::space::XXL)).w_full();

        root = root
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(tk::space::SM))
                    .child(chip(
                        &self.state.theme,
                        localized_format!("{} 项正常", "{} checks passed", ok),
                        t.success,
                        mix(t.success, t.surface, 0.12),
                    ))
                    .child(chip(
                        &self.state.theme,
                        localized_format!("{} 项需关注", "{} need attention", warn),
                        t.warning,
                        mix(t.warning, t.surface, 0.12),
                    )),
            )
            .child(banner(
                &self.state.theme,
                tr("只读诊断"),
                tr("环境检查仅读取文件系统与注册表，不会更改游戏文件。"),
                t.info,
            ))
            .child(map_card);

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
                    .child(section_title(&self.state.theme, tr("路径")))
                    .child(path_line(
                        &self.state.theme,
                        tr("数据目录"),
                        &self.state.data_dir.to_string_lossy(),
                    ))
                    .child(path_line(
                        &self.state.theme,
                        tr("设置文件"),
                        &self.state.settings_path.to_string_lossy(),
                    ))
                    .child(path_line(
                        &self.state.theme,
                        tr("存档根"),
                        &self.state.scan.save_root,
                    )),
            ),
        )
    }

    fn page_settings(&self, cx: &mut Context<Self>) -> Div {
        let t = self.state.theme.tokens;
        let mut root = div().flex().flex_col().gap(px(tk::space::XXL)).w_full();

        let mut presets = div().flex().flex_wrap().gap(px(14.));
        for (index, palette) in Palette::ALL.into_iter().enumerate() {
            let preview = Theme::resolve(self.state.settings.look, self.state.settings.accent)
                .with_palette(palette)
                .tokens;
            let (bg, surface, accent) = (preview.bg, preview.surface_elevated, palette.colors().2);
            presets = presets.child(
                div()
                    .id(("palette", index))
                    .role(gpui::Role::Button)
                    .focusable()
                    .tab_stop(true)
                    .aria_selected(self.state.settings.palette == palette)
                    .aria_label(i18n::theme_name(palette.label()))
                    .w(px(190.))
                    .p(px(16.))
                    .rounded_xl()
                    .bg(rgb(bg))
                    .border_2()
                    .border_color(rgb(if self.state.settings.palette == palette {
                        accent
                    } else {
                        t.border
                    }))
                    .cursor_pointer()
                    .hover(move |s| s.border_color(rgb(accent)))
                    .focus(move |s| s.border_color(rgb(t.ring)))
                    .on_key_down(cx.listener(
                        move |this, event: &gpui::KeyDownEvent, window, cx| {
                            if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                                this.state.set_palette(palette);
                                window.refresh();
                                cx.notify();
                                cx.stop_propagation();
                            }
                        },
                    ))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.state.set_palette(palette);
                        window.refresh();
                        cx.notify();
                    }))
                    .child(
                        div()
                            .text_color(rgb(preview.text))
                            .text_size(px(18.))
                            .child(i18n::theme_name(palette.label())),
                    )
                    .child(div().mt(px(18.)).h(px(14.)).rounded_md().bg(rgb(surface)))
                    .child(
                        div()
                            .mt(px(12.))
                            .h(px(8.))
                            .w(px(70.))
                            .rounded_full()
                            .bg(rgb(accent)),
                    ),
            );
        }
        root = root.child(
            card(&self.state.theme)
                .child(section_title(&self.state.theme, tr("主题")))
                .child(presets),
        );
        root = root.child(
            card(&self.state.theme)
                .child(section_title(&self.state.theme, tr("游戏期间")))
                .child(div().text_sm().text_color(rgb(t.text_muted)).child(tr(
                    "游戏运行后收起到托盘，退出后恢复 Dawn。可随时点击托盘图标返回。",
                )))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .child(tr("自动收起到托盘"))
                        .child(
                            tray_switch(&self.state.theme, self.state.settings.auto_tray)
                                .id("auto-tray")
                                .focusable()
                                .tab_stop(true)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.set_auto_tray(!this.state.settings.auto_tray);
                                    if !this.state.settings.auto_tray {
                                        #[cfg(windows)]
                                        dawn_platform::launcher::restore();
                                        this.tray_sessions.clear();
                                    }
                                    cx.notify();
                                }))
                                .on_key_down(cx.listener(
                                    |this, event: &gpui::KeyDownEvent, _, cx| {
                                        if matches!(event.keystroke.key.as_str(), "enter" | "space")
                                        {
                                            this.state
                                                .set_auto_tray(!this.state.settings.auto_tray);
                                            if !this.state.settings.auto_tray {
                                                #[cfg(windows)]
                                                dawn_platform::launcher::restore();
                                                this.tray_sessions.clear();
                                            }
                                            cx.stop_propagation();
                                            cx.notify();
                                        }
                                    },
                                )),
                        ),
                ),
        );
        root = root.child(
            card(&self.state.theme)
                .child(section_title(&self.state.theme, tr("动效")))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(12.))
                        .child(
                            segment_button(
                                &self.state.theme,
                                tr("完整动画"),
                                self.state.settings.motion,
                            )
                            .id("motion-full")
                            .press_feedback()
                            .active(|s| s.opacity(0.84))
                            .on_click(cx.listener(|this, _, _, cx| {
                                if !this.state.settings.motion {
                                    this.state.toggle_motion();
                                }
                                cx.notify();
                            })),
                        )
                        .child(
                            segment_button(
                                &self.state.theme,
                                tr("减少动画"),
                                !self.state.settings.motion,
                            )
                            .id("motion-reduced")
                            .press_feedback()
                            .active(|s| s.opacity(0.84))
                            .on_click(cx.listener(|this, _, _, cx| {
                                if this.state.settings.motion {
                                    this.state.toggle_motion();
                                }
                                cx.notify();
                            })),
                        )
                        .child(
                            segment_button(
                                &self.state.theme,
                                tr("渐变"),
                                self.state.settings.gradients,
                            )
                            .id("gradients-toggle")
                            .press_feedback()
                            .active(|s| s.opacity(0.84))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.toggle_gradients();
                                cx.notify();
                            })),
                        )
                        .child(
                            segment_button(&self.state.theme, tr("柔光"), self.state.settings.glow)
                                .id("glow-toggle")
                                .press_feedback()
                                .active(|s| s.opacity(0.84))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.toggle_glow();
                                    cx.notify();
                                })),
                        ),
                ),
        );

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
                            .child(section_title(&self.state.theme, tr("外观")))
                            .child(
                                div()
                                    .text_size(px(tk::text::CAPTION))
                                    .text_color(rgb(t.text_muted))
                                    .child(tr("选择明暗外观与喜欢的强调色。")),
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
                                    tr("深色"),
                                    self.state.settings.look == Look::Dark,
                                )
                                .id("look-dark")
                                .press_feedback()
                                .active(|s| s.opacity(0.84))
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
                                    tr("浅色"),
                                    self.state.settings.look == Look::Light,
                                )
                                .id("look-light")
                                .press_feedback()
                                .active(|s| s.opacity(0.84))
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
                                .child(tr("强调色")),
                        )
                        .child(
                            div()
                                .text_size(px(tk::text::MICRO))
                                .text_color(rgb(t.text_subtle))
                                .child(localized_format!(
                                    "{} · {}",
                                    "{} · {}",
                                    i18n::theme_name(self.state.settings.palette.label()),
                                    i18n::theme_name(self.state.theme.accent.label())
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
                                .press_feedback()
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
                        .child(primary_button(&self.state.theme, tr("主按钮预览")))
                        .child(badge(
                            &self.state.theme,
                            tr("成功"),
                            t.success,
                            mix(t.success, t.surface, 0.14),
                        ))
                        .child(badge(
                            &self.state.theme,
                            tr("警告"),
                            t.warning,
                            mix(t.warning, t.surface, 0.14),
                        ))
                        .child(badge(
                            &self.state.theme,
                            tr("错误"),
                            t.danger,
                            mix(t.danger, t.surface, 0.14),
                        ))
                        .child(
                            secondary_button(&self.state.theme, tr("恢复默认"))
                                .id("theme-reset")
                                .press_feedback()
                                .active(|s| s.opacity(0.84))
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
            .child(section_title(&self.state.theme, tr("路径")));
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
                        tr("游戏文件夹"),
                        self.state
                            .game()
                            .map(|game| game.root.as_str())
                            .unwrap_or(tr("未检测")),
                    ))
                    .child(path_line(
                        &self.state.theme,
                        tr("存档文件夹"),
                        &self.state.scan.save_root,
                    ))
                    .child(path_line(
                        &self.state.theme,
                        tr("数据目录"),
                        &self.state.data_dir.to_string_lossy(),
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(tk::space::SM))
                    .child(
                        secondary_button(&self.state.theme, tr("打开游戏文件夹"))
                            .id("settings-open-game")
                            .press_feedback()
                            .active(|s| s.opacity(0.84))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.status = match this.state.open_game_dir() {
                                    Ok(()) => tr("已打开游戏文件夹").to_string(),
                                    Err(error) => error,
                                };
                                cx.notify();
                            })),
                    )
                    .child(
                        secondary_button(&self.state.theme, tr("打开存档文件夹"))
                            .id("settings-open-saves")
                            .press_feedback()
                            .active(|s| s.opacity(0.84))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.status = match this.state.open_save_root() {
                                    Ok(()) => tr("已打开存档文件夹").to_string(),
                                    Err(error) => error,
                                };
                                cx.notify();
                            })),
                    )
                    .child(
                        secondary_button(&self.state.theme, tr("打开数据目录"))
                            .id("settings-open-data")
                            .press_feedback()
                            .active(|s| s.opacity(0.84))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.status = match this.state.open_data_dir() {
                                    Ok(()) => tr("已打开数据目录").to_string(),
                                    Err(error) => error,
                                };
                                cx.notify();
                            })),
                    )
                    .child(
                        secondary_button(&self.state.theme, tr("重新检测"))
                            .id("settings-refresh")
                            .press_feedback()
                            .active(|s| s.opacity(0.84))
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
            .unwrap_or_else(|| tr("未检测").to_string());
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
                                .child(section_title(&self.state.theme, tr("游戏侧元数据")))
                                .child(
                                    div()
                                        .text_size(px(tk::text::CAPTION))
                                        .line_height(relative(1.55))
                                        .text_color(rgb(t.text_muted))
                                        .child(tr("记录安装 Mod、类型、文件路径、依赖与播放集；类似 .minecraft 的索引，不保存游戏内容。")),
                                ),
                        )
                        .child(badge(
                            &self.state.theme,
                            tr(scp.label()),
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
                        .child(path_line(&self.state.theme, tr("目录"), &scp_path))
                        .child(
                            div()
                                .text_size(px(tk::text::CAPTION))
                                .line_height(relative(1.55))
                                .text_color(rgb(t.text_muted))
                                .wrapped_text(i18n::message(&scp.detail())),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(tk::space::SM))
                        .child(
                            secondary_button(&self.state.theme, tr("写入 / 刷新 .scp"))
                                .id("settings-sync-scp").press_feedback()
.active(|s| s.opacity(0.84))
.on_click(cx.listener(|this, _, _, cx| {
                                    let _ = this.state.sync_scp();
                                    cx.notify();
                                })),
                        )
                        .child(
                            secondary_button(&self.state.theme, tr("打开 .scp 目录"))
                                .id("settings-open-scp").press_feedback()
.active(|s| s.opacity(0.84))
.on_click(cx.listener(|this, _, _, cx| {
                                    this.state.status = match this.state.open_scp_dir() {
                                        Ok(()) => tr("已打开 .scp 目录").to_string(),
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
                        .child(tr("已接入 openscp-sdk 0.3.11：SCMOD 导入、头像与画廊、声明依赖检查、存档信息与游戏启动。存档写入和播放集切换尚未开放。")),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(tk::space::SM))
                        .child(chip(
                            &self.state.theme,
                            tr("SCMOD 安装"),
                            t.text_subtle,
                            t.surface_hover,
                        ))
                        .child(chip(
                            &self.state.theme,
                            tr("依赖 / 冲突"),
                            t.text_subtle,
                            t.surface_hover,
                        ))
                        .child(chip(
                            &self.state.theme,
                            tr("存档写入"),
                            t.text_subtle,
                            t.surface_hover,
                        ))
                        .child(chip(
                            &self.state.theme,
                            tr("播放集切换"),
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
                    .child(section_title(&self.state.theme, tr("关于")))
                    .child(
                        div()
                            .text_size(px(tk::text::SMALL))
                            .text_color(rgb(t.text_muted))
                            .child(format!(
                                "fluffy-dawn v{} · {} · Windows x64",
                                env!("CARGO_PKG_VERSION"),
                                self.state.sdk.summary()
                            )),
                    )
                    .child(
                        div()
                            .font_family(tk::FONT_MONO)
                            .text_size(px(10.5))
                            .text_color(rgb(t.text_subtle))
                            .child(localized_format!(
                                "设置文件：{}",
                                "Settings file: {}",
                                self.state.settings_path.display()
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(tk::text::MICRO))
                            .text_color(rgb(t.text_subtle))
                            .child(tr(
                                "默认主题色来自 OpenSCP #0878FE；强调色切换参考 Horizon。",
                            )),
                    ),
            ),
        )
    }
}

impl Render for DawnAppView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.state.page == Page::Diagnostics {
            self.ensure_map_scan(cx);
        }
        if self.scroller_generation != self.page_generation {
            motion::reset_page(&self.scrollers);
            self.scroller_generation = self.page_generation;
        }
        if !self.state.settings.onboarding_complete {
            i18n::set_locale(&self.onboarding_locale);
            i18n::set_gradients(self.state.settings.gradients);
            cx.set_reduce_motion(!self.state.settings.motion);
            let t = self.state.theme.tokens;
            return div()
                .size_full()
                .flex()
                .flex_col()
                .font_family(tk::FONT_SANS)
                .bg(rgb(t.bg))
                .text_color(rgb(t.text))
                .child(self.titlebar())
                .child(self.onboarding(cx).with_animation(
                    "welcome-enter",
                    Animation::new(motion::transition(480)),
                    |el, delta| el.opacity(delta),
                ));
        }
        self.content_list_height = (f32::from(window.viewport_size().height) - 500.).max(160.);
        i18n::set_glow(self.state.settings.glow);
        i18n::set_gradients(self.state.settings.gradients);
        cx.set_reduce_motion(!self.state.settings.motion);
        crate::i18n::set_locale(&self.state.settings.locale);
        let t = self.state.theme.tokens;
        self.state.capture_status_notification();
        let mut content = div().w_full().flex().flex_col().gap(px(24.));
        if self.state.page != Page::Home && self.state.page != Page::Mods {
            let description = match self.state.page {
                Page::Mods => tr("浏览本地模组，为城市添加更多可能。"),
                Page::Saves => tr("你的区域和城市，都在这里。"),
                Page::Playsets => tr("为不同玩法，准备不同的模组组合。"),
                Page::Diagnostics => tr("查看游戏环境，找到需要处理的问题。"),
                _ => tr("让启动器更适合你。"),
            };
            content = content.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(
                        div()
                            .text_size(px(30.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(tr(self.state.page.title())),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(rgb(t.text_muted))
                            .child(description),
                    ),
            );
        }
        if self.state.page == Page::Saves
            && self.state.active_instance().is_some()
            && let Some(error) = self
                .state
                .scan
                .errors
                .iter()
                .find(|e| e.starts_with("存档分组"))
        {
            content = content.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(13.))
                            .text_color(rgb(t.warning))
                            .wrapped_text(i18n::message(error)),
                    )
                    .child(
                        secondary_button(&self.state.theme, tr("游戏设置"))
                            .id("resolve-save-identity")
                            .on_click(cx.listener(|this, _, window, cx| {
                                let id = this.state.settings.active_instance.clone();
                                this.open_instance_form(id.as_deref(), window, cx);
                            })),
                    ),
            );
        }
        let waiting = self.state.page == Page::Mods && !self.prepare_catalog(cx);
        let loading = waiting || self.entering_page == Some(self.page_generation);
        let page = if loading {
            div()
                .w_full()
                .h(px(
                    (f32::from(window.viewport_size().height) - 220.).max(200.)
                ))
                .child(loading::wordmark(
                    &self.state.theme,
                    self.state.settings.motion,
                    loading::PAGE_MS,
                ))
        } else {
            content.child(self.page(window, cx))
        };
        let page = page.with_animation(
            ("page", self.page_generation * 2 + usize::from(loading)),
            Animation::new(motion::transition(300)),
            |element, delta| element.opacity(delta),
        );

        let mut root = div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .font_family(tk::FONT_SANS)
            .bg(rgb(t.bg))
            .text_color(rgb(t.text))
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                if event.keystroke.key == "tab"
                    && this.gallery.is_none()
                    && this.instance_form.is_none()
                    && this.playset_form.is_none()
                    && this.playset_menu.is_none()
                    && !this.notifications_open
                {
                    if event.keystroke.modifiers.shift {
                        window.focus_prev(cx);
                    } else {
                        window.focus_next(cx);
                    }
                    cx.stop_propagation();
                }
            }))
            .child(self.titlebar())
            .child(self.header(cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .relative()
                    .pl(px(instances::RAIL_OFFSET))
                    .child(
                        div().flex_1().min_w_0().min_h_0().flex().flex_col().child(
                            div()
                                .id("page-scroll")
                                .when(self.state.page == Page::Mods, |page| {
                                    let color = self.state.theme.tokens.surface_elevated;
                                    page.drag_over::<gpui::ExternalPaths>(move |style, _, _, _| {
                                        style.bg(rgb(color))
                                    })
                                    .on_drop(cx.listener(
                                        |this, files: &gpui::ExternalPaths, window, cx| {
                                            this.start_import(
                                                ImportSource::Drop(files.paths().to_vec()),
                                                window,
                                                cx,
                                            )
                                        },
                                    ))
                                })
                                .flex_1()
                                .w_full()
                                .min_w_0()
                                .min_h_0()
                                .overflow_y_scroll()
                                .smooth_scroll("main-page", &self.scrollers, cx)
                                .px(px(tk::space::SECTION))
                                .py(px(tk::space::XXL))
                                .child(div().w_full().flex().justify_center().child(page)),
                        ),
                    )
                    .child(self.instance_sidebar(window, cx)),
            );

        let popups = &self.state.notifications.popups;
        if let Some(&(popup_id, started, ref toast)) = popups.last() {
            let brief = notice::summarize(toast.level, &toast.title, &toast.detail);
            let elapsed = started.elapsed().as_secs_f32();
            let visibility = if self.state.settings.motion {
                (elapsed / 0.16)
                    .clamp(0., 1.)
                    .min(((3. - elapsed) / 0.14).clamp(0., 1.))
            } else {
                1.
            };
            let depth = popups.len().saturating_sub(1).min(2);
            for layer in (1..=depth).rev() {
                root = root.child(
                    div()
                        .absolute()
                        .right(px(tk::space::XXL + layer as f32 * 10.))
                        .bottom(px(24. - layer as f32 * 8.))
                        .w(px(440. - layer as f32 * 20.))
                        .h(px(64.))
                        .rounded_lg()
                        .bg(motion::glass_background(&self.state.theme, true))
                        .when(motion::BACKDROP_BLUR, |el| el.backdrop_blur(px(8.)))
                        .border_1()
                        .border_color(rgb(t.border))
                        .shadow_md(),
                );
            }
            let color = match toast.level {
                ToastLevel::Info => t.info,
                ToastLevel::Success => t.success,
                ToastLevel::Warning => t.warning,
                ToastLevel::Error => t.danger,
            };
            root = root.child(
                div()
                    .absolute()
                    .right(px(tk::space::XXL + 10. * (1. - visibility)))
                    .opacity(visibility)
                    .bottom(px(24.))
                    .w(px(440.))
                    .max_h(px(
                        (f32::from(window.viewport_size().height) - 180.).max(160.)
                    ))
                    .id("notification-toast")
                    .occlude()
                    .p(px(tk::space::LG))
                    .rounded_lg()
                    .bg(motion::glass_background(&self.state.theme, true))
                    .when(motion::BACKDROP_BLUR, |el| el.backdrop_blur(px(8.)))
                    .border_1()
                    .border_color(rgb(color))
                    .shadow_md()
                    .flex()
                    .flex_col()
                    .gap(px(tk::space::SM))
                    .child(
                        div()
                            .h(px(3.))
                            .w(relative(
                                (1. - started.elapsed().as_secs_f32() / 3.).clamp(0., 1.),
                            ))
                            .bg(rgb(color))
                            .rounded_full(),
                    )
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
                                    .child(
                                        div()
                                            .flex_none()
                                            .size(px(7.))
                                            .rounded_full()
                                            .bg(rgb(color)),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(tk::text::SMALL))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(color))
                                            .wrapped_text(brief.title),
                                    ),
                            )
                            .child(
                                div()
                                    .id("toast-close")
                                    .cursor_pointer()
                                    .text_size(px(tk::text::MICRO))
                                    .text_color(rgb(t.text_subtle))
                                    .hover(move |style| style.text_color(rgb(t.text)))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.state
                                            .notifications
                                            .popups
                                            .retain(|(id, _, _)| *id != popup_id);
                                        if this.state.notifications.popups.is_empty() {
                                            this.state.dismiss_toast();
                                        }
                                        cx.notify();
                                    }))
                                    .child(tr("关闭")),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(tk::text::CAPTION))
                            .line_height(relative(1.55))
                            .text_color(rgb(t.text_muted))
                            .wrapped_text(brief.description),
                    )
                    .when(
                        brief.has_details
                            && self
                                .state
                                .notifications
                                .items
                                .iter()
                                .any(|entry| entry.id == popup_id),
                        |el| el.child(self.history_link("toast-history", cx)),
                    ),
            );
        }

        if self.notifications_open {
            root = root.child(motion::modal_layer(
                self.notification_panel(window, cx),
                "notification-modal",
                self.modal_closing,
            ));
        }
        if self.playset_menu.is_some() {
            root = root.child(self.playset_context_menu(cx));
        }
        if self.gallery.is_some() {
            root = root.child(motion::modal_layer(
                self.gallery_dialog(window, cx),
                "gallery-modal",
                self.modal_closing,
            ));
        }
        if self.instance_form.is_some() {
            root = root.child(motion::modal_layer(
                self.instance_dialog(window, cx),
                "instance-modal",
                self.modal_closing,
            ));
        }
        if self.playset_form.is_some() {
            root = root.child(motion::modal_layer(
                self.playset_dialog(window, cx),
                "playset-modal",
                self.modal_closing,
            ));
        }
        if self.launch_confirmation.is_some() {
            root = root.child(motion::modal_layer(
                self.launch_confirmation_dialog(cx),
                "launch-confirmation-modal",
                self.modal_closing,
            ));
        }
        if self.uninstall_confirmation.is_some() {
            root = root.child(motion::modal_layer(
                self.uninstall_confirmation_dialog(window, cx),
                "uninstall-confirmation-modal",
                self.modal_closing,
            ));
        }
        if self.modal_closing {
            root = root
                .capture_key_down(|_, _, cx| cx.stop_propagation())
                .child(
                    motion::mask()
                        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_scroll_wheel(|_, _, cx| cx.stop_propagation()),
                );
        }
        root
    }
}

fn accent_gradient(theme: &Theme, angle: f32) -> gpui::Background {
    if !i18n::gradients() {
        return rgb(theme.tokens.primary).into();
    }
    linear_gradient(
        angle,
        linear_color_stop(rgb(theme.tokens.primary), 0.),
        linear_color_stop(rgb(mix(theme.tokens.primary, 0x000000, 0.80)), 1.),
    )
}

fn card(theme: &Theme) -> Div {
    let t = theme.tokens;
    div()
        .min_w_0()
        .max_w_full()
        .p(px(tk::space::XL))
        .rounded_xl()
        .bg(motion::glass_background(theme, false))
        .border_1()
        .border_color(gpui::rgba((t.border << 8) | 0x85))
        .shadow_sm()
        .flex()
        .flex_col()
        .gap(px(tk::space::MD))
}

fn mod_tags(categories: &[Category], kinds: &[String]) -> Vec<&'static str> {
    let mut tags = Vec::new();
    for kind in kinds {
        let label = match kind.as_str() {
            "building" => "建筑",
            "road" => "道路",
            "map" => "地图",
            "save" => "存档",
            "runtime" => "运行时模组",
            "mixed" => "混合内容",
            _ => continue,
        };
        if !tags.contains(&label) {
            tags.push(label);
        }
    }
    for category in categories {
        if *category == Category::All
            || (!tags.is_empty()
                && matches!(
                    category,
                    Category::Other | Category::Mods | Category::Assets
                ))
        {
            continue;
        }
        let label = category.label();
        if !tags.contains(&label) {
            tags.push(label);
        }
    }
    if tags.is_empty() {
        tags.push("其他");
    }
    tags
}

fn mod_identity(
    theme: &Theme,
    name: &str,
    categories: &[Category],
    kinds: &[String],
    avatar: Option<std::path::PathBuf>,
) -> Div {
    let t = theme.tokens;
    let tags = div().flex().flex_wrap().gap(px(5.)).children(
        mod_tags(categories, kinds)
            .into_iter()
            .map(|label| badge(theme, tr(label), t.accent_foreground, t.accent_weak)),
    );
    div()
        .flex()
        .items_center()
        .gap(px(12.))
        .when_some(avatar, |row, path| {
            row.child(
                div()
                    .size(px(56.))
                    .flex_none()
                    .rounded_lg()
                    .overflow_hidden()
                    .child(rounded_image(path).rounded_lg().size_full()),
            )
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(7.))
                .child(tags)
                .child(
                    div()
                        .text_size(px(19.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .wrapped_text(name),
                ),
        )
}

fn install_feedback(theme: &Theme, brief: &notice::Notice) -> Div {
    let t = theme.tokens;
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .p(px(13.))
        .rounded_lg()
        .bg(rgb(mix(t.danger, t.surface, 0.07)))
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(13.))
                .text_color(rgb(t.danger))
                .wrapped_text(&brief.title),
        )
        .child(
            div()
                .text_size(px(13.))
                .line_height(relative(1.5))
                .wrapped_text(&brief.description),
        )
}

fn install_group() -> Div {
    div().flex().flex_col().gap(px(4.)).min_w_0()
}

fn install_heading(label: impl Into<String>) -> Div {
    div()
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .wrapped_text(label.into())
}

fn install_note(label: impl Into<String>, color: u32) -> Div {
    div()
        .text_size(px(11.))
        .line_height(relative(1.45))
        .text_color(rgb(color))
        .wrapped_text(label.into())
}

fn section_title(theme: &Theme, label: impl Into<String>) -> Div {
    let _ = theme;
    div()
        .text_size(px(tk::text::H3))
        .font_weight(FontWeight::SEMIBOLD)
        .line_height(relative(1.3))
        .wrapped_text(label.into())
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
                .wrapped_text(value),
        )
}

fn badge(theme: &Theme, label: impl Into<String>, fg: u32, bg: u32) -> Div {
    let _ = theme;
    div()
        .flex_none()
        .max_w_full()
        .h(px(24.))
        .px(px(tk::space::SM))
        .rounded_full()
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .text_size(px(tk::text::MICRO))
        .font_weight(FontWeight::SEMIBOLD)
        .flex()
        .items_center()
        .child(single_line(label.into()))
}

fn chip(theme: &Theme, label: impl Into<String>, fg: u32, bg: u32) -> Div {
    let _ = theme;
    div()
        .flex_none()
        .max_w_full()
        .h(px(26.))
        .py(px(4.))
        .px(px(tk::space::SM + 2.))
        .rounded_lg()
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .text_size(px(tk::text::MICRO))
        .font_weight(FontWeight::MEDIUM)
        .flex()
        .items_center()
        .whitespace_nowrap()
        .child(single_line(label.into()))
}

// GPUI paints image surfaces separately: a rounded parent alone does not
// round a child image. All player-facing images use this default surface.
fn rounded_image(source: impl Into<gpui::ImageSource>) -> gpui::Img {
    gpui::img(source)
        .rounded_lg()
        .object_fit(gpui::ObjectFit::Cover)
}

fn play_button(theme: &Theme, enabled: bool) -> Div {
    let color = if enabled {
        theme.tokens.primary_foreground
    } else {
        theme.tokens.text_subtle
    };
    let button = if enabled {
        primary_button(theme, tr("开始游戏"))
    } else {
        disabled_primary_button(theme, tr("开始游戏"))
    };
    button.flex_row_reverse().gap(px(8.)).child(
        gpui::canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let mut path = gpui::PathBuilder::stroke(px(1.8));
                path.move_to(gpui::point(
                    bounds.origin.x + px(4.),
                    bounds.origin.y + px(3.),
                ));
                path.line_to(gpui::point(
                    bounds.origin.x + px(15.),
                    bounds.origin.y + px(9.),
                ));
                path.line_to(gpui::point(
                    bounds.origin.x + px(4.),
                    bounds.origin.y + px(15.),
                ));
                path.close();
                if let Ok(path) = path.build() {
                    window.paint_path(path, rgb(color));
                }
            },
        )
        .size(px(18.))
        .flex_none(),
    )
}

fn primary_button(theme: &Theme, label: &str) -> Div {
    let t = theme.tokens;
    div()
        .min_w_0()
        .max_w_full()
        .h(px(tk::size::CONTROL))
        .px(px(tk::space::LG))
        .rounded_md()
        .bg(accent_gradient(theme, 110.))
        .text_color(rgb(t.primary_foreground))
        .text_size(px(tk::text::SMALL))
        .font_weight(FontWeight::SEMIBOLD)
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .relative()
        .top(px(0.))
        .shadow_sm()
        .hover(move |style| style.bg(rgb(t.primary_hover)))
        .transitions(|transitions| {
            transitions
                .bg(motion::transition(220))
                .opacity(motion::transition(140))
                .text_color(motion::transition(220))
                .border_color(motion::transition(220))
        })
        .whitespace_nowrap()
        .child(single_line(label.to_string()))
}

fn disabled_primary_button(theme: &Theme, label: &str) -> Div {
    let t = theme.tokens;
    div()
        .min_w_0()
        .max_w_full()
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
        .whitespace_nowrap()
        .child(single_line(label.to_string()))
}

fn secondary_button(theme: &Theme, label: &str) -> Div {
    let t = theme.tokens;
    div()
        .min_w_0()
        .max_w_full()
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
        .relative()
        .top(px(0.))
        .hover(move |style| style.bg(rgb(t.surface_hover)))
        .transitions(|transitions| {
            transitions
                .bg(motion::transition(220))
                .opacity(motion::transition(140))
                .text_color(motion::transition(220))
                .border_color(motion::transition(220))
        })
        .whitespace_nowrap()
        .child(single_line(label.to_string()))
}

fn disabled_secondary_button(theme: &Theme, label: &str) -> Div {
    let t = theme.tokens;
    div()
        .min_w_0()
        .max_w_full()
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
        .whitespace_nowrap()
        .child(single_line(label.to_string()))
}

fn text_button(theme: &Theme, label: &str) -> Div {
    let t = theme.tokens;
    div()
        .bg(rgb(t.surface))
        .text_size(px(tk::text::CAPTION))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(t.primary))
        .cursor_pointer()
        .relative()
        .top(px(0.))
        .hover(move |style| style.text_color(rgb(t.primary_hover)))
        .transitions(|transitions| transitions.text_color(motion::transition(220)))
        .whitespace_nowrap()
        .child(single_line(label.to_string()))
}

fn segment_button(theme: &Theme, label: &str, selected: bool) -> Div {
    let t = theme.tokens;
    let control = div()
        .min_w_0()
        .max_w_full()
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
        .relative()
        .top(px(0.))
        .hover(move |style| {
            style.bg(rgb(if selected {
                t.accent_weak
            } else {
                t.surface_hover
            }))
        })
        .transitions(|transitions| {
            transitions
                .bg(motion::transition(220))
                .opacity(motion::transition(140))
                .text_color(motion::transition(220))
                .border_color(motion::transition(220))
        })
        .whitespace_nowrap()
        .child(single_line(label.to_string()));
    if selected && i18n::glow() {
        control.shadow_sm()
    } else {
        control
    }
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
        .relative()
        .top(px(0.))
        .hover(move |style| style.bg(rgb(t.surface_hover)))
        .transitions(|transitions| {
            transitions
                .bg(motion::transition(220))
                .opacity(motion::transition(140))
                .text_color(motion::transition(220))
                .border_color(motion::transition(220))
        })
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
                .child(i18n::theme_name(accent.label())),
        )
}

fn banner(theme: &Theme, title: &str, detail: &str, color: u32) -> Div {
    let t = theme.tokens;
    card(theme)
        .gap(px(tk::space::SM))
        .bg(rgb(mix(color, t.surface, 0.06)))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(tk::space::SM))
                .child(div().flex_none().size(px(7.)).rounded_full().bg(rgb(color)))
                .child(
                    div()
                        .text_size(px(tk::text::SMALL))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(color))
                        .wrapped_text(i18n::message(title)),
                ),
        )
        .child(
            div()
                .text_size(px(tk::text::CAPTION))
                .line_height(relative(1.55))
                .text_color(rgb(t.text_muted))
                .wrapped_text(i18n::message(detail)),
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
                .wrapped_text(title),
        )
        .child(
            div()
                .max_w(px(420.))
                .text_size(px(tk::text::CAPTION))
                .line_height(relative(1.55))
                .text_color(rgb(t.text_muted))
                .wrapped_text(detail),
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
        .child(
            div()
                .flex_none()
                .mt(px(5.))
                .size(px(8.))
                .rounded_full()
                .bg(rgb(color)),
        )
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
                        .wrapped_text(i18n::message(title)),
                )
                .child(
                    div()
                        .text_size(px(tk::text::CAPTION))
                        .line_height(relative(1.55))
                        .text_color(rgb(t.text_muted))
                        .wrapped_text(i18n::message(detail)),
                ),
        )
}

fn health_badge(theme: &Theme, health: Health) -> Div {
    let t = theme.tokens;
    let (label, color) = match health {
        Health::Healthy => (tr("正常"), t.success),
        Health::Incomplete => (tr("不完整"), t.warning),
        Health::Unreadable => (tr("不可读"), t.danger),
    };
    badge(theme, label, color, mix(color, t.surface, 0.14))
}

fn region_row(theme: &Theme, region: &SaveRegion) -> Div {
    let t = theme.tokens;
    let row = div()
        .bg(rgb(t.surface))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(tk::space::LG))
        .px(px(tk::space::SM))
        .py(px(tk::space::MD))
        .rounded_md()
        .hover(move |style| style.bg(rgb(t.surface_hover)))
        .transitions(|transitions| {
            transitions
                .bg(motion::transition(220))
                .opacity(motion::transition(140))
                .text_color(motion::transition(220))
                .border_color(motion::transition(220))
        })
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
                        .wrapped_text(
                            region
                                .name
                                .clone()
                                .or_else(|| region.template.clone())
                                .unwrap_or_else(|| tr("未识别区域").to_string()),
                        ),
                )
                .child(
                    div()
                        .text_size(px(tk::text::MICRO))
                        .text_color(rgb(t.text_subtle))
                        .child(localized_format!(
                            "{} 个城市 · {} · {}",
                            "{} cities · {} · {}",
                            region.cities.len(),
                            format_bytes(region.bytes),
                            format_ms(region.updated_ms)
                        )),
                ),
        )
        .child(health_badge(theme, region.health));
    div().child(row.id(gpui::SharedString::from(format!("region-{}", region.path))))
}

fn tray_switch(theme: &Theme, enabled: bool) -> gpui::Stateful<Div> {
    let t = theme.tokens;
    div()
        .id("tray-switch")
        .role(gpui::Role::Switch)
        .aria_label(tr("自动收起到托盘"))
        .aria_toggled(if enabled {
            gpui::Toggled::True
        } else {
            gpui::Toggled::False
        })
        .flex_none()
        .w(px(44.))
        .h(px(26.))
        .px(px(3.))
        .rounded_full()
        .bg(rgb(if enabled { t.primary } else { t.surface_hover }))
        .border_1()
        .border_color(rgb(if enabled { t.primary } else { t.border_strong }))
        .flex()
        .items_center()
        .when(enabled, |s| s.justify_end())
        .cursor_pointer()
        .focus_visible(move |s| s.border_2().border_color(rgb(t.ring)))
        .hover(move |s| s.border_color(rgb(t.primary_hover)))
        .child(div().size(px(18.)).rounded_full().bg(rgb(if enabled {
            t.primary_foreground
        } else {
            t.text_muted
        })))
}
