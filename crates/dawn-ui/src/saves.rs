use super::*;
use dawn_domain::SaveCity;
use gallery::{GalleryImage, Viewer};
use std::{path::PathBuf, sync::Arc};

pub(super) enum PreviewState {
    Loading,
    Ready {
        preview: dawn_sdk::CityPreview,
        images: Vec<GalleryImage>,
    },
    Failed(String),
}
fn label(zh: &'static str, en: &'static str) -> &'static str {
    if i18n::is_english() { en } else { zh }
}
fn resource_label(kind: &str) -> &'static str {
    match kind {
        "coal" => label("煤炭", "Coal"),
        "rawOre" => label("矿石", "Ore"),
        "crudeOil" => label("石油", "Oil"),
        "water" => label("地下水", "Groundwater"),
        "groundPollution" => label("土壤污染", "Ground pollution"),
        "radiation" => label("辐射", "Radiation"),
        _ => "?",
    }
}
impl DawnAppView {
    fn toggle_city(&mut self, key: String, region: PathBuf, slot: u64, cx: &mut Context<Self>) {
        if self.expanded_cities.remove(&key) {
            cx.notify();
            return;
        }
        self.expanded_cities.insert(key.clone());
        // Bound retained images. Evicted panels collapse and can be reopened.
        if self.save_previews.len() >= 8 && !self.save_previews.contains_key(&key) {
            if let Some(old) = self
                .save_previews
                .iter()
                .find(|(_, v)| !matches!(v, PreviewState::Loading))
                .map(|(k, _)| k.clone())
            {
                self.save_previews.remove(&old);
                self.expanded_cities.remove(&old);
            }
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
                PreviewState::Failed(
                    label(
                        "正在解析其他城市，请稍后重试",
                        "Other cities are loading; please retry shortly",
                    )
                    .into(),
                ),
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
        let task = cx
            .background_executor()
            .spawn(async move { dawn_sdk::read_city_preview(&region, slot) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                let value = match result {
                    Ok(mut preview) => {
                        let images = preview
                            .resources
                            .iter_mut()
                            .map(|resource| GalleryImage {
                                path: Arc::new(gpui::Image::from_bytes(
                                    gpui::ImageFormat::Png,
                                    std::mem::take(&mut resource.png),
                                ))
                                .into(),
                                caption: format!(
                                    "{} · {}\n{}",
                                    resource_label(&resource.kind),
                                    resource.summary,
                                    label(
                                        "原始网格数值；色阶 0–65535，负值为洋红色。",
                                        "Raw grid units; scale 0–65535; negatives are magenta."
                                    )
                                ),
                            })
                            .collect();
                        PreviewState::Ready { preview, images }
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
        let key = format!("{}:{}", region.path, city.slot);
        let expandable = city.claimed == Some(true) && city.uid.is_some();
        let expanded = expandable && self.expanded_cities.contains(&key);
        let name = city
            .name
            .clone()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("{} {}", label("城市槽位", "City slot"), city.slot));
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
                    .child(breakable_content_text(&name)),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(t.text_subtle))
                    .child(format!(
                        "uid {} · {}",
                        city.slot,
                        if expandable {
                            tr("已认领")
                        } else if city.claimed == Some(false) {
                            tr("未认领")
                        } else {
                            tr("状态未知")
                        }
                    )),
            )
            .child(
                div()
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
                    )),
            );
        if expandable {
            let path = PathBuf::from(&region.path);
            let slot = city.uid.unwrap() as u64;
            let click_key = key.clone();
            let keyboard_key = key.clone();
            let keyboard_path = path.clone();
            header = header.child(
                secondary_button(
                    &self.state.theme,
                    if expanded {
                        label("收起", "Collapse")
                    } else {
                        label("详情", "Details")
                    },
                )
                .flex_row_reverse()
                .gap(px(6.))
                .child(disclosure_chevron(expanded, t.text))
                .id(("city-expand", index))
                .role(gpui::Role::Button)
                .aria_label(format!(
                    "{} · {}",
                    if expanded {
                        label("收起", "Collapse")
                    } else {
                        label("详情", "Details")
                    },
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
        if city
            .box_id
            .is_some_and(|id| id > 0 && id <= u32::MAX as u64)
            && self.state.game().and_then(|g| g.exe.as_ref()).is_some()
        {
            let box_id = city.box_id;
            header = header.child(
                secondary_button(&self.state.theme, tr("继续城市"))
                    .id(("launch-city", index))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Err(error) = this.launch_tracked_game(box_id) {
                            this.state.status = error;
                        }
                        cx.notify();
                    })),
            );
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
            None | Some(PreviewState::Loading) => div()
                .text_size(px(12.))
                .child(label("正在解析城市存档…", "Reading city snapshot…")),
            Some(PreviewState::Failed(error)) => div()
                .text_size(px(12.))
                .text_color(rgb(t.warning))
                .child(format!(
                    "{}: {error}",
                    label(
                        "存档详情读取失败，收起后展开可重试",
                        "Could not read save details; collapse and expand to retry"
                    )
                )),
            Some(PreviewState::Ready { preview, images }) => {
                let m = &preview.metadata;
                let mut details = div().flex().flex_col().gap(px(12.));
                let mut facts = div().flex().flex_wrap().gap(px(8.));
                for (title, value) in [
                    (label("Box ID", "Box ID"), m.box_id.to_string()),
                    (
                        label("模板", "Template"),
                        m.template_name.clone().unwrap_or_else(|| "—".into()),
                    ),
                    (
                        label("居民代理数", "Residential agents"),
                        m.residential_agents.map_or("—".into(), |v| v.to_string()),
                    ),
                    (
                        label("模拟 tick", "Simulation tick"),
                        m.ticks.map_or("—".into(), |v| v.to_string()),
                    ),
                    (
                        label("创建", "Created"),
                        format_ms(m.created_unix_ms.and_then(|v| i64::try_from(v).ok())),
                    ),
                    (
                        label("更新", "Updated"),
                        format_ms(m.updated_unix_ms.and_then(|v| i64::try_from(v).ok())),
                    ),
                    (
                        label("快照保存", "Snapshot saved"),
                        format_ms(preview.saved_ms.and_then(|v| i64::try_from(v).ok())),
                    ),
                    (
                        label("快照 tick", "Snapshot tick"),
                        preview.snapshot_ticks.map_or("—".into(), |v| v.to_string()),
                    ),
                    (
                        label("资源层数", "Map layers"),
                        preview.map_count.to_string(),
                    ),
                    (
                        label("环境", "Environment"),
                        preview
                            .environment
                            .map_or("—".into(), |v| format!("{v:08X}")),
                    ),
                    (
                        label("脚本版本", "Script version"),
                        preview
                            .scripts_version
                            .map_or("—".into(), |v| v.to_string()),
                    ),
                    (
                        label("位置", "Position"),
                        m.position
                            .map_or("—".into(), |v| format!("{}, {}, {}", v[0], v[1], v[2])),
                    ),
                ] {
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
                    details = details.child(div().text_size(px(12.)).text_color(rgb(t.warning)).child(label("元数据与快照 tick 不一致；以下资源图来自所选最新快照。", "Metadata and snapshot ticks differ; resource images use the latest selected snapshot.")));
                }
                if let Some(note) = &preview.note {
                    details = details.child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(t.text_muted))
                            .child(if note == "No city snapshot is available" {
                                label(
                                    "尚无城市快照，仅显示元数据。",
                                    "No city snapshot yet; showing metadata only.",
                                )
                                .to_string()
                            } else {
                                note.clone()
                            }),
                    );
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
                                    .aria_label(resource_label(
                                        &preview.resources[image_index].kind,
                                    ))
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
                                    .child(resource_label(&preview.resources[image_index].kind)),
                            ),
                    );
                }
                details = details.child(resources);
                if images.is_empty() && preview.note.is_none() {
                    details = details.child(div().text_size(px(12.)).child(label(
                        "此快照没有可预览的资源图层。",
                        "This snapshot contains no supported resource layers.",
                    )));
                }
                details.child(div().text_size(px(11.)).text_color(rgb(t.text_muted)).child(label("资源图显示原始网格分布，不代表地形截图或现实单位。", "Resource images show raw simulation grids, not terrain screenshots or physical units.")))
            }
        };
        panel = panel.child(detail);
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
        self.gallery = Some(Viewer {
            images,
            index,
            zoom: 1.,
            drag_start: None,
        });
        window.focus(&self.modal_focus, cx);
        cx.notify();
    }
}

// Paint the disclosure icon directly: fallback fonts may not contain U+2303/2304.
fn disclosure_chevron(expanded: bool, color: u32) -> impl IntoElement {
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
