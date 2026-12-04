use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_extensions(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            this.route = Route::Home;
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });

        let removed = &self.view.extensions_removed;
        let installed: Vec<_> = EXTENSIONS
            .iter()
            .filter(|extension| !removed.iter().any(|key| key == extension.key))
            .collect();
        let missing: Vec<_> = EXTENSIONS
            .iter()
            .filter(|extension| removed.iter().any(|key| key == extension.key))
            .collect();

        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }
        content = content
            .child(app_header(
                "🧩",
                "扩展",
                Some(format!("{} / {}", installed.len(), EXTENSIONS.len()).into()),
                on_back,
            ))
            .child(
                div()
                    .mb(px(6.))
                    .text_size(px(9.5))
                    .line_height(px(14.))
                    .text_color(rgb(theme::TEXT_2))
                    .child("开关/安装/移除写入 piggy.save.json。"),
            )
            .child(section_title(
                "已安装",
                Some(format!("{} 个", installed.len()).into()),
            ));

        if installed.is_empty() {
            content = content.child(empty_state("一个扩展都没装。"));
        } else {
            let enabled = |key: &str| {
                self.view
                    .extensions
                    .get(key)
                    .and_then(Value::as_bool)
                    .unwrap_or(true)
            };
            let mut list = div().flex().flex_col();
            for extension in installed {
                let key = extension.key;
                let on = enabled(key);
                let control = div()
                    .flex()
                    .flex_none()
                    .flex_col()
                    .items_end()
                    .gap(px(3.))
                    .child(
                        switch(gpui::SharedString::from(format!("ext-toggle-{key}")), on).on_click(
                            cx.listener(move |this, _, window, cx| {
                                this.apply_extension_toggle(key, !on, window, cx);
                            }),
                        ),
                    )
                    .child(
                        mini_button(
                            gpui::SharedString::from(format!("ext-remove-{key}")),
                            "移除",
                            false,
                        )
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                this.apply_extension_installed(key, false, window, cx);
                            },
                        )),
                    );
                list = list.child(extension_card(
                    extension.emoji,
                    extension.label,
                    extension.description,
                    true,
                    control,
                ));
            }
            content = content.child(list);
        }

        content = content.child(div().mt(px(10.)).child(section_title(
            "未安装",
            Some(format!("{} 个", missing.len()).into()),
        )));
        if missing.is_empty() {
            content = content.child(empty_state("内置扩展都已安装。"));
        } else {
            let mut list = div().flex().flex_col();
            for extension in missing {
                let key = extension.key;
                let control = mini_button(
                    gpui::SharedString::from(format!("ext-install-{key}")),
                    "安装",
                    true,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_extension_installed(key, true, window, cx);
                }));
                list = list.child(extension_card(
                    extension.emoji,
                    extension.label,
                    extension.description,
                    false,
                    control,
                ));
            }
            content = content.child(list);
        }
        content
    }
}
