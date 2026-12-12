use super::*;

const START_MS: u64 = 760;
pub(super) const PAGE_MS: u64 = 360;

pub struct Launcher {
    theme: Theme,
    motion: bool,
    view: Option<gpui::Entity<DawnAppView>>,
}

impl Launcher {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let (theme, motion, load) = DawnState::prepare_startup();
        let task = cx.background_executor().spawn(async move {
            let state = load();
            let playtime = dawn_app::playtime::Playtime::load(&state.data_dir);
            (state, playtime)
        });
        cx.spawn(async move |this, cx| {
            if motion {
                cx.background_executor().timer(millis(START_MS)).await;
            }
            let (state, playtime) = task.await;
            let _ = this.update(cx, |this, cx| {
                this.view = Some(cx.new(|cx| DawnAppView::new(state, playtime, cx)));
                cx.notify();
            });
        })
        .detach();
        Self {
            theme,
            motion,
            view: None,
        }
    }
}

impl Render for Launcher {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // Keep the native window covered while the splash hands off to the app.
        let surface = div().size_full().bg(rgb(self.theme.tokens.bg));
        match &self.view {
            Some(view) => surface.child(view.clone()),
            None => surface.child(wordmark(&self.theme, self.motion, START_MS)),
        }
    }
}

fn progress(time: f32, index: usize) -> f32 {
    let p = ((time - index as f32 * 0.13) / 0.56).clamp(0., 1.);
    1. - (1. - p).powi(3)
}

pub(super) fn wordmark(theme: &Theme, motion: bool, duration: u64) -> Div {
    let mut row = div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(10.))
        .font_family(tk::FONT_SANS)
        .font_weight(FontWeight::BOLD)
        .text_size(px(48.))
        .text_color(rgb(theme.tokens.accent_foreground));
    for (index, letter) in ["D", "A", "W", "N"].into_iter().enumerate() {
        let glyph = div().relative().child(letter);
        row = if motion {
            row.child(glyph.with_animation(
                ("dawn-letter", index),
                Animation::new(millis(duration)),
                move |el, time| {
                    let p = progress(time, index);
                    el.top(px(22. * (1. - p))).opacity(p)
                },
            ))
        } else {
            row.child(glyph)
        };
    }
    row
}

fn animate_page(page: Page, motion: bool) -> bool {
    motion && matches!(page, Page::Mods | Page::Saves)
}

impl DawnAppView {
    pub(super) fn navigate(&mut self, page: Page, cx: &mut Context<Self>) {
        if page == self.state.page {
            return;
        }
        self.state.set_page(page);
        self.page_generation += 1;
        self.expanded_mod = None;
        self.visible_regions = 4;
        self.save_details = false;
        self.entering_page =
            animate_page(page, self.state.settings.motion).then_some(self.page_generation);
        if self.entering_page.is_some() {
            let generation = self.page_generation;
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(millis(PAGE_MS)).await;
                let _ = this.update(cx, |this, cx| {
                    if this.page_generation == generation {
                        this.entering_page = None;
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }
}

#[test]
fn letters_rise_in_sequence() {
    for index in 0..4 {
        assert_eq!(progress(0., index), 0.);
        assert_eq!(progress(1., index), 1.);
        if index > 0 {
            assert!(progress(0.4, index) < progress(0.4, index - 1));
        }
    }
}

#[test]
fn motion_preference_controls_page_delay() {
    for page in Page::ALL {
        assert!(!animate_page(page, false));
        assert_eq!(
            animate_page(page, true),
            matches!(page, Page::Mods | Page::Saves)
        );
    }
}
