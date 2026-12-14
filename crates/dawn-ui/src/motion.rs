//! Shared restrained surface, motion and scroll behavior.
use super::*;

// GPUI CE 0.3.0 clears its DirectX blur surface to transparent even for
// opaque windows. Keep Windows on the direct render path, including popups.
pub(super) const BACKDROP_BLUR: bool = !cfg!(target_os = "windows");
use std::{cell::RefCell, collections::BTreeMap};
pub(super) type Scrollers = RefCell<BTreeMap<String, SmoothScroller>>;
pub(super) struct SmoothScroller {
    handle: gpui::ScrollHandle,
}
pub(super) fn glass_background(theme: &Theme, floating: bool) -> gpui::Background {
    let t = theme.tokens;
    let alpha = if !BACKDROP_BLUR {
        0xFF
    } else if floating {
        0xED
    } else {
        0xF5
    };
    linear_gradient(
        110.,
        // mix weights its first argument. Use neighboring theme surfaces for
        // the sheen: text colors would bleach dark themes (or darken light ones).
        linear_color_stop(
            gpui::rgba((mix(t.surface, t.surface_elevated, 0.75) << 8) | alpha),
            0.,
        ),
        linear_color_stop(gpui::rgba((t.surface << 8) | alpha), 1.),
    )
}
pub(super) const CLOSE_MS: u64 = 190;

pub(super) fn smooth(t: f32) -> f32 {
    t * t * (3. - 2. * t)
}

pub(super) fn transition(ms: u64) -> gpui::Motion {
    gpui::Motion::new(millis(ms)).with_easing(smooth)
}

fn overlay(closing: bool) -> Animation {
    Animation::new(transition(if closing { CLOSE_MS } else { 320 }))
}

pub(super) fn popup<E: IntoElement + gpui::Styled + 'static>(
    element: E,
    key: &'static str,
    closing: bool,
    theme: &Theme,
) -> impl IntoElement {
    element
        .bg(glass_background(theme, true))
        .when(motion::BACKDROP_BLUR, |el| el.backdrop_blur(px(10.)))
        .relative()
        .with_animation(
            (key, closing as usize),
            overlay(closing),
            move |el, d| el.top(px(if closing { 4. * d } else { 8. * (1. - d) })),
        )
}
// Stopping event propagation alone leaves background hitboxes hoverable.
pub(super) fn mask() -> Div {
    div().absolute().inset_0().occlude()
}

pub(super) fn modal_layer(element: Div, key: &'static str, closing: bool) -> impl IntoElement {
    element.with_animation(
        (key, closing as usize),
        overlay(closing),
        move |el, d| el.opacity(if closing { 1. - d } else { d }),
    )
}
// Native scrolling applies the input delta immediately and schedules its own
// redraw. It must not drive a second, whole-view easing/render loop.
pub(super) fn advance(_scrollers: &Scrollers, _enabled: bool) -> bool {
    false
}
pub(super) trait SmoothScroll: gpui::StatefulInteractiveElement + Sized {
    fn smooth_scroll(
        self,
        key: impl Into<String>,
        scrollers: &Scrollers,
        _cx: &mut Context<DawnAppView>,
    ) -> Self {
        let key = key.into();
        for prefix in ["mod-details-", "mod-list-"] {
            if key.starts_with(prefix) {
                scrollers
                    .borrow_mut()
                    .retain(|k, _| !k.starts_with(prefix) || k == &key);
            }
        }
        let handle = scrollers
            .borrow_mut()
            .entry(key)
            .or_insert_with(|| SmoothScroller {
                handle: gpui::ScrollHandle::new(),
            })
            .handle
            .clone();
        self.track_scroll(&handle)
    }
}
impl<T: gpui::StatefulInteractiveElement> SmoothScroll for T {}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smooth_accelerates_then_settles_without_overshoot() {
        assert_eq!(smooth(0.), 0.);
        assert!(smooth(0.25) < 0.2);
        assert_eq!(smooth(0.5), 0.5);
        assert!(smooth(0.75) > 0.8);
        assert_eq!(smooth(1.), 1.);
        for i in 0..100 {
            assert!(smooth(i as f32 / 100.) <= smooth((i + 1) as f32 / 100.));
        }
    }

    #[test]
    fn glass_keeps_the_surface_tone_across_all_theme_combinations() {
        for look in [Look::Dark, Look::Light] {
            for accent in AccentPreset::ALL {
                for palette in Palette::ALL {
                    let theme = Theme::resolve(look, accent).with_palette(palette);
                    for floating in [false, true] {
                        let background = glass_background(&theme, floating);
                        let gpui::BackgroundKind::LinearGradient { stops, .. } = background.kind()
                        else {
                            panic!("expected glass gradient")
                        };
                        for stop in stops {
                            let color: gpui::Hsla = stop.color.into();
                            assert!(color.alpha > 0.9);
                            #[cfg(windows)]
                            assert_eq!(color.alpha, 1.0);
                            match look {
                                Look::Dark => assert!(
                                    color.lightness < 0.3,
                                    "{accent:?}/{palette:?}: dark glass was bleached"
                                ),
                                Look::Light => assert!(
                                    color.lightness > 0.8,
                                    "{accent:?}/{palette:?}: light glass was darkened"
                                ),
                            }
                        }
                    }
                }
            }
        }
    }
}

pub(super) trait PressFeedback:
    gpui::StatefulInteractiveElement + gpui::Styled + Sized
{
    fn press_feedback(self) -> Self {
        self.relative()
            .top(px(0.))
            .active(|style| style.top(px(1.)).opacity(0.86))
            .transitions(|s| {
                s.top(motion::transition(110))
                    .opacity(motion::transition(130))
                    .bg(motion::transition(220))
                    .text_color(motion::transition(220))
                    .border_color(motion::transition(220))
            })
    }
}
impl<T: gpui::StatefulInteractiveElement + gpui::Styled> PressFeedback for T {}

pub(super) fn cancel(_scrollers: &Scrollers) {}
pub(super) fn animating(_scrollers: &Scrollers) -> bool {
    false
}
pub(super) fn reset_page(scrollers: &Scrollers) {
    if let Some(scroll) = scrollers.borrow().get("main-page") {
        scroll.handle.set_offset(gpui::point(px(0.), px(0.)));
    }
}
pub(super) fn clear_modal(scrollers: &Scrollers) {
    scrollers.borrow_mut().retain(|key, _| {
        !matches!(
            key.as_str(),
            "instance-form" | "playset-details" | "playset-form" | "notification-history"
        )
    });
}
