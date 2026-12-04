//! Shared restrained surface, motion and scroll behavior.
use super::*;
use std::{cell::RefCell, collections::BTreeMap, time::Instant};
pub(super) type Scrollers = RefCell<BTreeMap<String, SmoothScroller>>;
pub(super) struct SmoothScroller {
    handle: gpui::ScrollHandle,
    target: f32,
    active: bool,
    last: Instant,
}
pub(super) fn glass_background(theme: &Theme, floating: bool) -> gpui::Background {
    let t = theme.tokens;
    let alpha = if floating { 0xED } else { 0xF5 };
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
pub(super) fn popup<E: IntoElement + gpui::Styled + 'static>(
    element: E,
    key: &'static str,
    closing: bool,
    theme: &Theme,
) -> impl IntoElement {
    element
        .bg(glass_background(theme, true))
        .backdrop_blur(px(10.))
        .relative()
        .with_animation(
            (key, closing as usize),
            Animation::new(millis(if closing { 120 } else { 200 })).with_easing(ease_out_quint()),
            move |el, d| el.top(px(if closing { 4. * d } else { 8. * (1. - d) })),
        )
}
pub(super) fn modal_layer(element: Div, key: &'static str, closing: bool) -> impl IntoElement {
    element.with_animation(
        (key, closing as usize),
        Animation::new(millis(if closing { 120 } else { 180 })).with_easing(ease_out_quint()),
        move |el, d| el.opacity(if closing { 1. - d } else { d }),
    )
}
fn approach(current: f32, target: f32, seconds: f32) -> f32 {
    let value = current + (target - current) * (1. - (-seconds.max(0.) / 0.065).exp());
    if (target - value).abs() < 0.5 {
        target
    } else {
        value
    }
}
pub(super) fn advance(scrollers: &Scrollers, enabled: bool) -> bool {
    let now = Instant::now();
    let mut changed = false;
    for scroll in scrollers.borrow_mut().values_mut().filter(|s| s.active) {
        let current = f32::from(scroll.handle.offset().y);
        scroll.target = scroll
            .target
            .clamp(-f32::from(scroll.handle.max_offset().y), 0.);
        let value = if enabled {
            approach(
                current,
                scroll.target,
                now.duration_since(scroll.last).as_secs_f32(),
            )
        } else {
            scroll.target
        };
        scroll.last = now;
        let mut offset = scroll.handle.offset();
        offset.y = px(value);
        scroll.handle.set_offset(offset);
        scroll.active = (value - scroll.target).abs() >= 0.5;
        changed |= value != current;
    }
    changed
}
pub(super) trait SmoothScroll: gpui::StatefulInteractiveElement + Sized {
    fn smooth_scroll(
        self,
        key: impl Into<String>,
        scrollers: &Scrollers,
        cx: &mut Context<DawnAppView>,
    ) -> Self {
        let key = key.into();
        // A different detail or result page has a different native element identity.
        // Discard the previous handle instead of reusing its pending scroll target.
        for prefix in ["mod-details-", "mod-list-"] {
            if key.starts_with(prefix) {
                scrollers
                    .borrow_mut()
                    .retain(|k, _| !k.starts_with(prefix) || k == &key);
            }
        }
        let handle = scrollers
            .borrow_mut()
            .entry(key.clone())
            .or_insert_with(|| SmoothScroller {
                handle: gpui::ScrollHandle::new(),
                target: 0.,
                active: false,
                last: Instant::now(),
            })
            .handle
            .clone();
        self.track_scroll(&handle).on_scroll_wheel(cx.listener(
            move |this, event: &gpui::ScrollWheelEvent, _, cx| {
                let mut scrollers = this.scrollers.borrow_mut();
                let Some(scroll) = scrollers.get_mut(&key) else {
                    return;
                };
                // Trackpads already supply continuous pixel movement; do not double-ease it.
                if event.delta.precise() {
                    scroll.active = false;
                    return;
                }
                let delta = f32::from(event.delta.pixel_delta(px(24.)).y);
                let current = f32::from(scroll.handle.offset().y);
                let max = f32::from(scroll.handle.max_offset().y);
                let reversing = (scroll.target - current) * delta < 0.;
                let base = if scroll.active && !reversing {
                    scroll.target
                } else {
                    current
                };
                let target = (base + delta).clamp(-max, 0.);
                if (target - current).abs() < 0.5 {
                    return;
                }
                scroll.target = target;
                scroll.last = Instant::now();
                scroll.active = this.state.settings.motion;
                if !scroll.active {
                    let mut offset = scroll.handle.offset();
                    offset.y = px(target);
                    scroll.handle.set_offset(offset);
                }
                cx.stop_propagation();
                cx.notify();
            },
        ))
    }
}
impl<T: gpui::StatefulInteractiveElement> SmoothScroll for T {}

#[cfg(test)]
mod tests {
    use super::*;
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
    #[test]
    fn scrolling_converges_without_overshoot_and_handles_reversal() {
        let mut value = 0.;
        for _ in 0..30 {
            let next = approach(value, -600., 1. / 60.);
            assert!(next <= value && next >= -600.);
            value = next;
        }
        assert_eq!(value, -600.);
        assert!(approach(value, -200., 1. / 60.) > value);
        assert_eq!(approach(-100., -100., 0.), -100.);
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
                s.top(millis(80))
                    .opacity(millis(90))
                    .bg(millis(140))
                    .text_color(millis(140))
                    .border_color(millis(140))
            })
    }
}
impl<T: gpui::StatefulInteractiveElement + gpui::Styled> PressFeedback for T {}

pub(super) fn cancel(scrollers: &Scrollers) {
    for scroll in scrollers.borrow_mut().values_mut() {
        scroll.active = false;
    }
}

pub(super) fn animating(scrollers: &Scrollers) -> bool {
    scrollers.borrow().values().any(|s| s.active)
}
pub(super) fn reset_page(scrollers: &Scrollers) {
    let mut scrollers = scrollers.borrow_mut();
    if let Some(scroll) = scrollers.get_mut("main-page") {
        scroll.active = false;
        scroll.target = 0.;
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
