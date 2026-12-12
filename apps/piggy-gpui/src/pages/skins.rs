use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_skins(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            this.route = Route::Home;
            this.resize_panel(window, cx);
            cx.notify();
        });

        let mut entries: Vec<(String, String, String, String, String, bool)> = vec![(
            "default".to_string(),
            "默认小猪".to_string(),
            "🐷".to_string(),
            "熟悉的小猪。".to_string(),
            "内置".to_string(),
            true,
        )];
        for skin in &self.view.custom_skins {
            entries.push((
                skin.key.clone(),
                skin.label.clone(),
                skin.emoji.clone(),
                if skin.scenes.len() > 1 {
                    format!("{} · {} 个动作", skin.description, skin.scenes.len())
                } else {
                    skin.description.clone()
                },
                format!("玩家 · {}", skin.author),
                true,
            ));
        }
        for skin in SKINS {
            let unlocked = if skin.source == "职业解锁" {
                self.dex_acquired(DexSection::Skins, skin.key).is_some()
            } else {
                true
            };
            entries.push((
                skin.key.to_string(),
                skin.label.to_string(),
                skin.emoji.to_string(),
                skin.description.to_string(),
                skin.source.to_string(),
                unlocked,
            ));
        }

        let unlocked_count = entries.iter().filter(|entry| entry.5).count();
        let mut list = div().flex().flex_col().flex_none().gap(px(7.));
        for (key, label, emoji, description, source, unlocked) in entries {
            let current = self.view.current_skin == key;
            let art = Self::custom_skin_art_path(&key)
                .map(gpui::ImageSource::from)
                .or_else(|| super::skin_art::embedded_path(&key).map(Into::into));
            let control = if current {
                div()
                    .flex_none()
                    .px(px(7.))
                    .py(px(3.))
                    .rounded(px(50.))
                    .border_2()
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .bg(rgb(theme::PRIMARY))
                    .text_size(px(9.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(gpui::white())
                    .child("使用中")
                    .into_any_element()
            } else if !unlocked {
                div()
                    .flex_none()
                    .px(px(7.))
                    .py(px(3.))
                    .rounded(px(50.))
                    .border_2()
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .bg(rgb(theme::BG_DISABLED))
                    .text_size(px(9.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT_DISABLED))
                    .child("未解锁")
                    .into_any_element()
            } else {
                let key = key.clone();
                mini_button(
                    gpui::SharedString::from(format!("skin-use-{key}")),
                    "使用",
                    true,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_skin_change(&key, window, cx);
                }))
                .into_any_element()
            };
            let art_box: AnyElement = if let Some(path) = art {
                gpui::img(path)
                    .size(px(48.))
                    .grayscale(!unlocked)
                    .object_fit(gpui::ObjectFit::Contain)
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(1.))
                    .child(emoji_span(emoji.clone(), 20.))
                    .into_any_element()
            };
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .px(px(9.))
                    .min_h(px(62.))
                    .flex_none()
                    .py(px(7.))
                    .rounded(px(14.))
                    .border_2()
                    .border_color(rgb(if current {
                        0x9db0d6
                    } else {
                        theme::BORDER_LIGHT
                    }))
                    .bg(rgb(if current { 0xeaf1fb } else { theme::BG_INPUT }))
                    .shadow(vec![theme::soft_shadow()])
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(48.))
                            .opacity(if unlocked { 1. } else { 0.48 })
                            .child(art_box),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .flex_col()
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(theme::TEXT))
                                    .child(emoji_label(
                                        if unlocked {
                                            format!("{emoji} {label}")
                                        } else {
                                            format!("🔒 职业 · {label}")
                                        }
                                        .into(),
                                        11.,
                                    )),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(9.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::TEXT_2))
                                    .child(if unlocked {
                                        if description.is_empty() {
                                            source
                                        } else {
                                            description
                                        }
                                    } else {
                                        format!("完成{}工作后解锁", label.trim_end_matches('猪'))
                                    }),
                            ),
                    )
                    .child(control),
            );
        }

        let content = panel_content().child(app_header(
            "🎨",
            "换肤",
            Some(
                format!(
                    "{} / {}",
                    unlocked_count,
                    self.view.custom_skins.len() + SKINS.len() + 1
                )
                .into(),
            ),
            on_back,
        ));
        content
            .when(
                matches!(self.view.body_class.as_str(), "round" | "fat"),
                |content| {
                    content.child(
                        div()
                            .flex_none()
                            .mb(px(6.))
                            .text_color(rgb(theme::TEXT_2))
                            .child("穿皮肤会变普通体型；胖胖体型只有默认皮肤有"),
                    )
                },
            )
            .child(list)
            .children(self.skin_contact_card(cx))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(8.))
                    .mt(px(10.))
                    .p(px(9.))
                    .rounded(px(12.))
                    .border_2()
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .bg(rgb(theme::BG_CONTENT))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .gap(px(3.))
                            .child(
                                div()
                                    .font_weight(FontWeight::BOLD)
                                    .child(emoji_label("📦 导入自己的皮肤".into(), 11.)),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(rgb(theme::TEXT_2))
                                    .child("选择 ZIP，导入成功后会自动使用。"),
                            ),
                    )
                    .child(
                        mini_button("skin-import", "选择 ZIP", true)
                            .on_click(cx.listener(|this, _, _, cx| this.pick_skin_zip(cx))),
                    ),
            )
            .into_any_element()
    }
}

/// Display preferences belong to this desktop, never to an exported pig.
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct DevicePreferences {
    pub(crate) show_names: bool,
    contacts: std::collections::BTreeMap<String, (f32, f32)>,
    #[serde(skip)]
    pub(crate) preview: Option<Instant>,
}

impl Default for DevicePreferences {
    fn default() -> Self {
        Self {
            show_names: true,
            contacts: Default::default(),
            preview: None,
        }
    }
}

impl DevicePreferences {
    fn path() -> Option<PathBuf> {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
        Some(base.join("piggy").join("desktop.json"))
    }

    pub(crate) fn load() -> Self {
        Self::path()
            .and_then(|path| std::fs::read(path).ok())
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default()
    }

    pub(crate) fn save(&self) -> std::io::Result<()> {
        let path = Self::path().ok_or_else(|| std::io::Error::other("找不到本机配置目录"))?;
        std::fs::create_dir_all(path.parent().expect("desktop config parent"))?;
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        std::fs::write(&tmp, serde_json::to_vec(self)?)?;
        std::fs::rename(tmp, path)
    }

    pub(crate) fn contact(&self, skin: &str) -> Option<(f32, f32)> {
        let &(x, y) = self.contacts.get(skin)?;
        (skin != "default").then_some((x.clamp(0., 1.), y.clamp(0., 1.)))
    }
}

impl PiggyPanel {
    fn skin_contact_card(&self, cx: &mut Context<Self>) -> Option<Div> {
        let key = &self.view.current_skin;
        if key == "default" {
            return None;
        }
        let art = Self::custom_skin_art_path(key)
            .map(gpui::ImageSource::from)
            .or_else(|| super::skin_art::embedded_path(key).map(Into::into))?;
        let contact = self.device.contact(key);
        let bounds = std::rc::Rc::new(std::cell::Cell::new(gpui::Bounds::default()));
        let measured = bounds.clone();
        let down = bounds.clone();
        let finish =
            |this: &mut Self, _: &gpui::MouseUpEvent, _: &mut Window, cx: &mut Context<Self>| {
                if this.device.preview.take().is_some() {
                    this.save_device_preferences(cx);
                }
            };
        let pad = div()
            .relative()
            .size(px(96.))
            .flex_none()
            .cursor_pointer()
            .rounded(px(12.))
            .bg(rgb(theme::BG))
            .child(
                gpui::img(art)
                    .size_full()
                    .object_fit(gpui::ObjectFit::Contain),
            )
            .child(
                gpui::canvas(move |bounds, _, _| measured.set(bounds), |_, _, _, _| {})
                    .absolute()
                    .size_full()
                    .top_0()
                    .left_0(),
            )
            .when_some(contact, |pad, (x, y)| {
                pad.child(
                    div()
                        .absolute()
                        .left(px(x * 96. - 4.))
                        .top(px(y * 96. - 4.))
                        .size(px(8.))
                        .rounded_full()
                        .bg(rgb(0xec5846))
                        .border_1()
                        .border_color(gpui::white()),
                )
            })
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(move |this, e: &gpui::MouseDownEvent, _, cx| {
                    this.set_contact(e.position, down.get(), cx);
                }),
            )
            .on_mouse_move(cx.listener(move |this, e: &gpui::MouseMoveEvent, _, cx| {
                if this.device.preview.is_some()
                    && e.pressed_button == Some(gpui::MouseButton::Left)
                {
                    this.set_contact(e.position, bounds.get(), cx);
                }
            }))
            .on_mouse_up(gpui::MouseButton::Left, cx.listener(finish))
            .on_mouse_up_out(gpui::MouseButton::Left, cx.listener(finish));
        Some(
            div()
                .flex_none()
                .mt(px(10.))
                .p(px(9.))
                .rounded(px(12.))
                .bg(rgb(theme::BG_CONTENT))
                .child(emoji_label("👋 摸摸手落在哪".into(), 12.))
                .child(
                    div()
                        .mt(px(6.))
                        .flex()
                        .gap(px(9.))
                        .items_center()
                        .child(pad)
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_size(px(10.))
                                .line_height(px(15.))
                                .child("点按或拖动到头顶或背上，松开后保存在本机。")
                                .child(div().my(px(4.)).child(contact.map_or_else(
                                    || "自动估计".into(),
                                    |(x, y)| format!("{:.1}% / {:.1}%", x * 100., y * 100.),
                                )))
                                .when(contact.is_some(), |body| {
                                    body.child(
                                        mini_button("contact-auto", "恢复自动", false).on_click(
                                            cx.listener(|this, _, _, cx| {
                                                this.device
                                                    .contacts
                                                    .remove(&this.view.current_skin);
                                                this.save_device_preferences(cx);
                                            }),
                                        ),
                                    )
                                }),
                        ),
                ),
        )
    }

    fn set_contact(
        &mut self,
        point: gpui::Point<gpui::Pixels>,
        bounds: Bounds<gpui::Pixels>,
        cx: &mut Context<Self>,
    ) {
        let delta = point - bounds.origin;
        let x = (delta.x / bounds.size.width).clamp(0., 1.);
        let y = (delta.y / bounds.size.height).clamp(0., 1.);
        self.device
            .contacts
            .insert(self.view.current_skin.clone(), (x, y));
        self.device.preview = Some(Instant::now());
        cx.notify();
    }

    pub(crate) fn save_device_preferences(&mut self, cx: &mut Context<Self>) {
        self.notice = self
            .device
            .save()
            .err()
            .map(|e| format!("本机设置保存失败，{e}"));
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contact_and_names_are_local_and_preview_is_transient() {
        let mut prefs = DevicePreferences::default();
        assert!(prefs.show_names);
        prefs.show_names = false;
        prefs.preview = Some(Instant::now());
        prefs.contacts.insert("chef".into(), (0.25, 1.2));
        let restored: DevicePreferences =
            serde_json::from_slice(&serde_json::to_vec(&prefs).unwrap()).unwrap();
        assert!(!restored.show_names);
        assert_eq!(restored.contact("chef"), Some((0.25, 1.)));
        assert_eq!(restored.contact("mint"), None);
        assert!(restored.preview.is_none());
    }
}
