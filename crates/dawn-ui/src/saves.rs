use super::*;
use dawn_domain::SaveCity;
use gallery::{GalleryImage, Viewer};
use std::{path::PathBuf, sync::Arc};

pub(super) enum PreviewState {
    Loading,
    Ready {
        preview: Box<dawn_sdk::CityPreview>,
        images: Vec<GalleryImage>,
    },
    Failed(String),
}
fn city_images(
    map: Option<Vec<u8>>,
    resources: &mut [dawn_sdk::ResourcePreview],
) -> Vec<GalleryImage> {
    use gallery::GalleryCaption;
    let image = |png, caption| GalleryImage {
        path: Arc::new(gpui::Image::from_bytes(gpui::ImageFormat::Png, png)).into(),
        caption,
    };
    map.into_iter()
        .map(|png| image(png, GalleryCaption::CityMap))
        .chain(resources.iter_mut().map(|resource| {
            image(
                std::mem::take(&mut resource.png),
                GalleryCaption::Resource {
                    kind: resource.kind.clone(),
                    statistics: resource.statistics.clone(),
                },
            )
        }))
        .collect()
}

impl DawnAppView {
    fn toggle_city(&mut self, key: String, region: PathBuf, slot: u64, cx: &mut Context<Self>) {
        if self.expanded_cities.remove(&key) {
            cx.notify();
            return;
        }
        self.expanded_cities.insert(key.clone());
        // Bound retained images. Evicted panels collapse and can be reopened.
        if self.save_previews.len() >= 8
            && !self.save_previews.contains_key(&key)
            && let Some(old) = self
                .save_previews
                .iter()
                .find(|(_, v)| !matches!(v, PreviewState::Loading))
                .map(|(k, _)| k.clone())
        {
            self.save_previews.remove(&old);
            self.expanded_cities.remove(&old);
        }
        // Limit expensive simultaneous decompressions without blocking the UI.
        if self
            .save_previews
            .values()
            .filter(|v| matches!(v, PreviewState::Loading))
            .count()
            >= 2
        {
            self.save_previews.insert(
                key,
                PreviewState::Failed("正在解析其他城市，请稍后重试".into()),
            );
            cx.notify();
            return;
        }
        if matches!(self.save_previews.get(&key), Some(PreviewState::Loading)) {
            cx.notify();
            return;
        }
        self.save_previews
            .insert(key.clone(), PreviewState::Loading);
        let snapshot = self.state.clone();
        let instance_id = snapshot.settings.active_instance.clone();
        let task = cx
            .background_executor()
            .spawn(async move { snapshot.preview_scoped_city(&region, slot) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                if this.state.settings.active_instance != instance_id {
                    return;
                }
                let value = match result {
                    Ok(mut preview) => {
                        let images = city_images(preview.city_map.take(), &mut preview.resources);
                        PreviewState::Ready {
                            preview: Box::new(preview),
                            images,
                        }
                    }
                    Err(error) => PreviewState::Failed(error),
                };
                this.save_previews.insert(key, value);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    pub(super) fn city_disclosure(
        &self,
        region: &SaveRegion,
        city: &SaveCity,
        index: usize,
        cx: &mut Context<Self>,
    ) -> Div {
        let t = self.state.theme.tokens;
        let key = format!(
            "{:?}:{}:{}",
            self.state.settings.active_instance, region.path, city.slot
        );
        let expandable = city.claimed == Some(true) && city.uid.is_some();
        let expanded = expandable && self.expanded_cities.contains(&key);
        let name = city
            .name
            .clone()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("{} {}", tr("城市槽位"), city.slot));
        let mut header = div()
            .w_full()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(12.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(14.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .wrapped_text(&name)
                    .min_w(px(156.)),
            )
            .child(
                div()
                    .flex_none()
                    .whitespace_nowrap()
                    .text_size(px(11.))
                    .text_color(rgb(t.text_subtle))
                    .child(format!(
                        "{}{}",
                        if self.save_details {
                            format!("uid {} · ", city.slot)
                        } else {
                            String::new()
                        },
                        if expandable {
                            tr("已认领")
                        } else if city.claimed == Some(false) {
                            tr("未认领")
                        } else {
                            tr("状态未知")
                        }
                    )),
            );
        // Wrap whole metrics in the city row, never the text inside a metric.
        let metrics = div()
            .flex_none()
            .max_w_full()
            .flex()
            .flex_wrap()
            .gap(px(6.))
            .child(chip(
                &self.state.theme,
                format!(
                    "{} · {}",
                    tr("人口"),
                    city.population.map_or("—".into(), |v| v.to_string())
                ),
                t.accent_foreground,
                t.accent_weak,
            ))
            .child(chip(
                &self.state.theme,
                format!(
                    "{} · § {}",
                    tr("资金"),
                    city.simoleons.map_or("—".into(), |v| v.to_string())
                ),
                t.accent_foreground,
                t.accent_weak,
            ))
            .child(chip(
                &self.state.theme,
                format!(
                    "{} · {}",
                    tr("市长支持率"),
                    city.mayor_rating.map_or("—".into(), |v| v.to_string())
                ),
                t.accent_foreground,
                t.accent_weak,
            ));
        header = header.child(metrics);
        let can_launch = city
            .box_id
            .is_some_and(|id| id > 0 && id <= u32::MAX as u64)
            && self.state.game().and_then(|g| g.exe.as_ref()).is_some();
        let mut actions = div().flex().flex_none().gap(px(12.)).items_center();
        if expandable {
            let path = PathBuf::from(&region.path);
            let slot = city.uid.unwrap() as u64;
            let click_key = key.clone();
            let keyboard_key = key.clone();
            let keyboard_path = path.clone();
            actions = actions.child(
                secondary_button(
                    &self.state.theme,
                    if expanded { tr("收起") } else { tr("详情") },
                )
                .flex_none()
                .flex_row_reverse()
                .gap(px(6.))
                .child(disclosure_chevron(expanded, t.text))
                .id(("city-expand", index))
                .press_feedback()
                .role(gpui::Role::Button)
                .aria_label(format!(
                    "{} · {}",
                    if expanded { tr("收起") } else { tr("详情") },
                    name
                ))
                .aria_expanded(expanded)
                .focusable()
                .tab_stop(true)
                .on_key_down(cx.listener(move |this, event: &gpui::KeyDownEvent, _, cx| {
                    if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                        this.toggle_city(keyboard_key.clone(), keyboard_path.clone(), slot, cx);
                        cx.stop_propagation();
                    }
                }))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.toggle_city(click_key.clone(), path.clone(), slot, cx)
                })),
            );
        }
        if can_launch {
            let box_id = city.box_id;
            actions = actions.child(
                secondary_button(&self.state.theme, tr("继续城市"))
                    .flex_none()
                    .id(("launch-city", index))
                    .press_feedback()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.launch_tracked_game(box_id, window, cx);
                        cx.notify();
                    })),
            );
        }
        if expandable || can_launch {
            header = header.child(actions);
        }
        let mut panel = div()
            .w_full()
            .p(px(12.))
            .rounded_lg()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(header);
        if !expanded {
            return panel;
        }
        let detail = match self.save_previews.get(&key) {
            None | Some(PreviewState::Loading) => {
                div().text_size(px(12.)).child(tr("正在解析城市存档…"))
            }
            Some(PreviewState::Failed(error)) => div()
                .text_size(px(12.))
                .text_color(rgb(t.warning))
                .wrapped_text(format!(
                    "{}: {}",
                    tr("存档详情读取失败，收起后展开可重试"),
                    i18n::save_preview_error(error)
                )),
            Some(PreviewState::Ready { preview, images }) => {
                let m = &preview.metadata;
                let mut details = div().flex().flex_col().gap(px(12.));
                let mut facts = div().flex().flex_wrap().gap(px(8.));
                for (title, value) in [
                    (tr("城市标识"), m.box_id.to_string()),
                    (
                        tr("模板"),
                        m.template_name.clone().unwrap_or_else(|| "—".into()),
                    ),
                    (
                        tr("居民代理数"),
                        m.residential_agents.map_or("—".into(), |v| v.to_string()),
                    ),
                    (
                        tr("模拟 tick"),
                        m.ticks.map_or("—".into(), |v| v.to_string()),
                    ),
                    (
                        tr("创建"),
                        i18n::message(&format_ms(
                            m.created_unix_ms.and_then(|v| i64::try_from(v).ok()),
                        )),
                    ),
                    (
                        tr("更新"),
                        i18n::message(&format_ms(
                            m.updated_unix_ms.and_then(|v| i64::try_from(v).ok()),
                        )),
                    ),
                    (
                        tr("快照保存"),
                        i18n::message(&format_ms(
                            preview.saved_ms.and_then(|v| i64::try_from(v).ok()),
                        )),
                    ),
                    (
                        tr("快照 tick"),
                        preview.snapshot_ticks.map_or("—".into(), |v| v.to_string()),
                    ),
                    (tr("资源层数"), preview.map_count.to_string()),
                    (
                        tr("环境"),
                        preview
                            .environment
                            .map_or("—".into(), |v| format!("{v:08X}")),
                    ),
                    (
                        tr("脚本版本"),
                        preview
                            .scripts_version
                            .map_or("—".into(), |v| v.to_string()),
                    ),
                    (
                        tr("位置"),
                        m.position
                            .map_or("—".into(), |v| format!("{}, {}, {}", v[0], v[1], v[2])),
                    ),
                ] {
                    if title == tr("快照 tick") && preview.snapshot_ticks.map(u64::from) == m.ticks
                    {
                        continue;
                    }
                    if title == tr("快照保存")
                        && value
                            == i18n::message(&format_ms(
                                m.updated_unix_ms.and_then(|v| i64::try_from(v).ok()),
                            ))
                    {
                        continue;
                    }
                    facts = facts.child(chip(
                        &self.state.theme,
                        format!("{title} · {value}"),
                        t.text_muted,
                        t.surface,
                    ));
                }
                details = details.child(facts);
                let mut metadata_resources = div().flex().flex_wrap().gap(px(8.));
                for (name, value) in m.resources.iter().take(100) {
                    if let Some(amount) = value.get("amount") {
                        let Some(name) =
                            extra_resource_label(name, amount.as_i64(), city.simoleons)
                        else {
                            continue;
                        };
                        metadata_resources = metadata_resources.child(chip(
                            &self.state.theme,
                            format!("{name} · {amount}"),
                            t.text_muted,
                            t.surface,
                        ));
                    }
                }
                details = details.child(metadata_resources);
                if preview.matches_metadata == Some(false) {
                    details = details.child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(t.warning))
                            .child(tr("元数据与快照 tick 不一致；以下图片来自所选最新快照。")),
                    );
                }
                if let Some(note) = &preview.note {
                    details = details.child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(t.text_muted))
                            .wrapped_text(if note == "No city snapshot is available" {
                                tr("尚无城市快照，仅显示元数据。").to_string()
                            } else {
                                i18n::save_preview_error(note).to_string()
                            }),
                    );
                }
                if preview.snapshot_ticks.is_some()
                    && !matches!(
                        images.first().map(|i| &i.caption),
                        Some(gallery::GalleryCaption::CityMap)
                    )
                {
                    details = details.child(div().text_size(px(12.)).text_color(rgb(t.text_muted))
                        .wrapped_text(tr("暂时无法生成城市地图。请确认当前游戏已安装此存档使用的地图，再收起并重新展开详情。")));
                }
                let mut resources = div().flex().flex_wrap().gap(px(12.));
                for (image_index, image) in images.iter().enumerate() {
                    let all = images.clone();
                    let keyboard_images = all.clone();
                    resources = resources.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(
                                div()
                                    .id(("save-resource", index * 8 + image_index))
                                    .role(gpui::Role::Button)
                                    .aria_label(image.caption.label().to_owned())
                                    .focusable()
                                    .tab_stop(true)
                                    .size(px(104.))
                                    .rounded_lg()
                                    .overflow_hidden()
                                    .cursor_pointer()
                                    .border_1()
                                    .border_color(rgb(t.border))
                                    .hover(move |s| s.border_color(rgb(t.primary)))
                                    .focus(move |s| s.border_color(rgb(t.primary)))
                                    .child(rounded_image(image.path.clone()).size_full())
                                    .on_key_down(cx.listener(
                                        move |this, event: &gpui::KeyDownEvent, window, cx| {
                                            if matches!(
                                                event.keystroke.key.as_str(),
                                                "enter" | "space"
                                            ) {
                                                this.open_resource_gallery(
                                                    keyboard_images.clone(),
                                                    image_index,
                                                    window,
                                                    cx,
                                                );
                                                cx.stop_propagation();
                                            }
                                        },
                                    ))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.open_resource_gallery(
                                            all.clone(),
                                            image_index,
                                            window,
                                            cx,
                                        )
                                    })),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .child(image.caption.label().to_owned()),
                            ),
                    );
                }
                details = details.child(resources);
                if preview.resources.is_empty() && preview.note.is_none() {
                    details = details.child(
                        div()
                            .text_size(px(12.))
                            .child(tr("此快照没有可预览的资源图层。")),
                    );
                }
                details.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(t.text_muted))
                        .child(tr("资源图显示原始网格分布，不代表地形截图或现实单位。")),
                )
            }
        };
        panel = panel.child(detail.with_animation(
            ("city-detail-enter", index),
            Animation::new(motion::transition(280)),
            |el, d| el.opacity(d).relative().top(px(4. * (1. - d))),
        ));
        panel
    }
    fn open_resource_gallery(
        &mut self,
        images: Vec<GalleryImage>,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.return_focus = window.focused(cx);
        self.gallery = Some(Viewer::new(images, index));
        window.focus(&self.modal_focus, cx);
        cx.notify();
    }
}

// Paint the disclosure icon directly: fallback fonts may not contain U+2303/2304.
pub(super) fn disclosure_chevron(expanded: bool, color: u32) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let mut path = gpui::PathBuilder::stroke(px(1.6));
            let (edge, middle) = if expanded { (9., 5.) } else { (5., 9.) };
            path.move_to(bounds.origin + gpui::point(px(3.), px(edge)));
            path.line_to(bounds.origin + gpui::point(px(7.), px(middle)));
            path.line_to(bounds.origin + gpui::point(px(11.), px(edge)));
            if let Ok(path) = path.build() {
                window.paint_path(path, rgb(color));
            }
        },
    )
    .size(px(14.))
    .flex_none()
}

// Summary values have one presentation slot. Preserve the raw balance only
// when it differs from the front-end balance already shown in the city header.
fn extra_resource_label(
    key: &str,
    amount: Option<i64>,
    displayed_balance: Option<i64>,
) -> Option<&str> {
    match key {
        "total_Residential" | "mayor_Rating" | "simoleonsForFrontEnd" => None,
        "simoleons" if amount == displayed_balance => None,
        "simoleons" => Some(tr("存档资金")),
        _ => Some(i18n::metadata_resource_name(key)),
    }
}
#[cfg(test)]
mod detail_tests {
    use super::*;
    #[test]
    fn city_map_precedes_resources_and_captions_follow_locale() {
        let coal = || dawn_sdk::ResourcePreview {
            kind: "coal".into(),
            png: vec![1],
            statistics: dawn_sdk::ResourceStatistics {
                map_id: 1,
                side: 128,
                minimum: 0,
                maximum: 0,
                signed_total: 0,
                positive_cells: 0,
                negative_cells: 0,
            },
        };
        let images = city_images(Some(vec![2]), &mut [coal()]);
        let fallback = city_images(None, &mut [coal()]);
        assert_eq!(images.len(), 2);
        assert_eq!(fallback.len(), 1);
        for (locale, map, resource) in
            [("zh-CN", "城市地图", "煤炭"), ("en-US", "City map", "Coal")]
        {
            i18n::set_locale(locale);
            assert_eq!(images[0].caption.label(), map);
            assert_eq!(images[1].caption.label(), resource);
            assert_eq!(fallback[0].caption.label(), resource);
        }
        i18n::set_locale("zh-CN");
    }
    #[test]
    fn summary_fields_are_not_repeated_and_distinct_balances_are_preserved() {
        i18n::set_locale("zh-CN");
        for field in ["total_Residential", "mayor_Rating", "simoleonsForFrontEnd"] {
            assert!(extra_resource_label(field, Some(10), Some(10)).is_none());
        }
        assert!(extra_resource_label("simoleons", Some(847014), Some(847014)).is_none());
        assert_eq!(
            extra_resource_label("simoleons", Some(842856), Some(847014)),
            Some("存档资金")
        );
        assert_eq!(
            extra_resource_label("custom_resource", Some(1), Some(1)),
            Some("custom_resource")
        );
        i18n::set_locale("en-US");
        assert_eq!(
            extra_resource_label("simoleons", Some(842856), Some(847014)),
            Some("Saved treasury")
        );
        i18n::set_locale("zh-CN");
    }
}
