use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_skins(&mut self, cx: &mut Context<Self>) -> PanelFrame {
        let entries = self.collection_entries(DexSection::Skins);
        let unlocked = entries.iter().filter(|entry| entry.unlocked).count();
        let content = self
            .panel_frame(cx)
            .header(app_header(
                "🎨",
                "换肤",
                Some(format!("{unlocked} / {}", entries.len()).into()),
                cx.listener(Self::back_click),
            ))
            .child(self.catalogue_filters(Grid::Wardrobe, &["全部", "已解锁", "玩家皮肤"], cx));
        let filter = self.catalogue_filter(Grid::Wardrobe);
        let mut grid = Tiles::default();
        for entry in entries.into_iter().filter(|entry| match filter {
            1 => entry.unlocked,
            2 => self
                .view
                .custom_skins
                .iter()
                .any(|skin| skin.key == entry.key),
            _ => true,
        }) {
            let current = self.view.current_skin == entry.key;
            let tile = super::dex::collection_tile(DexSection::Skins, &entry, current)
                .id(gpui::SharedString::from(format!("skin-use-{}", entry.key)))
                .tooltip(entry.preview(DexSection::Skins, current).tooltip())
                .on_click(cx.listener(move |this, _, window, cx| {
                    if entry.unlocked {
                        this.apply_skin_change(&entry.key, window, cx);
                    } else {
                        this.notice = Some(format!(
                            "完成{}工作后解锁",
                            entry.name.trim_end_matches('猪')
                        ));
                        cx.notify();
                    }
                }));
            grid = grid.child(tile);
        }
        content
            .when(filter == 2 && self.view.custom_skins.is_empty(), |c| {
                c.child(empty_state("还没有导入玩家皮肤"))
            })
            .child(self.paged_tiles(Grid::Wardrobe, grid, cx))
            .child(
                div().flex().justify_center().mt(px(10.)).child(
                    mini_button("skin-import", "📦 导入皮肤 ZIP", false)
                        .on_click(cx.listener(|this, _, _, cx| this.pick_skin_zip(cx))),
                ),
            )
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
        #[cfg(windows)]
        let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from)?;
        #[cfg(unix)]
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
    pub(super) fn skin_contact_card(&self, cx: &mut Context<Self>) -> Option<Div> {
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
