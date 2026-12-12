use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_extensions(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let on_back = cx.listener(Self::back_click);
        let mut catalog = self.view.ext_catalog.clone();
        let installed = catalog.iter().filter(|entry| entry.installed).count();
        let mut content = self.panel_frame(cx).header(app_header(
            "🧩",
            "扩展",
            Some(format!("{installed} / {} 已安装", catalog.len()).into()),
            on_back,
        ));
        content = content.child(
            div()
                .mb(px(6.))
                .text_size(px(9.5))
                .line_height(px(14.))
                .text_color(rgb(theme::TEXT_2))
                .child("本地目录安装，不访问外网。"),
        );
        content = content.child(section_title("本地扩展", None).flex_none());
        use crate::runtime_3d::Stage;
        let (detail, action, enabled) = match self.runtime_3d.stage() {
            Stage::Closed => ("看看小猪的立体小屋。", "打开", true),
            Stage::Starting => ("小猪正在布置小屋…", "取消", true),
            Stage::Open => ("小屋已打开，随时可以关窗。", "关闭", true),
            Stage::Stopping => ("小屋正在关灯…", "关闭中", false),
            Stage::Failed => ("小屋没能打开或意外关了。", "重试", true),
        };
        content = content.child(extension_card(
            "🏡",
            "3D 小屋",
            detail.to_string(),
            matches!(self.runtime_3d.stage(), Stage::Open),
            true,
            if enabled {
                mini_button("scene-3d", action, true)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.toggle_3d(cx);
                    }))
                    .into_any_element()
            } else {
                div()
                    .text_size(px(10.))
                    .text_color(rgb(theme::TEXT_2))
                    .child(action)
                    .into_any_element()
            },
        ));
        catalog.sort_by_key(|entry| !entry.installed);
        for (index, entry) in catalog.into_iter().enumerate() {
            if index == installed {
                content = content.child(section_title("可安装扩展", None).flex_none());
            }
            let key = entry.key;
            let mut controls = div().flex().flex_none().flex_col().items_end().gap(px(3.));
            if entry.installed {
                controls = controls.child(
                    switch(
                        gpui::SharedString::from(format!("ext-toggle-{key}")),
                        entry.enabled,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.apply_ext_toggle(key, !entry.enabled, cx);
                    })),
                );
                if entry.update_available {
                    controls = controls.child(
                        mini_button(
                            gpui::SharedString::from(format!("ext-upgrade-{key}")),
                            format!("升级 {}", entry.latest),
                            true,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.apply_ext_upgrade(key, cx);
                        })),
                    );
                }
                controls = controls.child(
                    mini_button(
                        gpui::SharedString::from(format!("ext-remove-{key}")),
                        "卸载",
                        false,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.ext_remove = Some(key);
                        cx.notify();
                    })),
                );
            } else {
                controls = controls.child(
                    mini_button(
                        gpui::SharedString::from(format!("ext-install-{key}")),
                        format!("安装 {}", entry.latest),
                        true,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.apply_ext_install(key, cx);
                    })),
                );
            }
            if self.ext_remove == Some(key) {
                content = content.child(
                    div()
                        .flex_none()
                        .p(px(8.))
                        .mb(px(6.))
                        .rounded(px(10.))
                        .bg(rgb(0xffe7d8))
                        .child(format!("删除会清空「{}」的扩展数据，确定吗？", entry.label))
                        .child(
                            div()
                                .mt(px(5.))
                                .flex()
                                .gap(px(6.))
                                .child(mini_button("remove-extension", "删除", true).on_click(
                                    cx.listener(move |this, _, _, cx| {
                                        this.ext_remove = None;
                                        this.apply_ext_remove(key, cx);
                                    }),
                                ))
                                .child(mini_button("cancel-remove", "算了", false).on_click(
                                    cx.listener(|this, _, _, cx| {
                                        this.ext_remove = None;
                                        cx.notify();
                                    }),
                                )),
                        ),
                );
            }
            let copy = format!(
                "{}{}{}",
                entry.description,
                if entry.installed {
                    format!(" · v{}", entry.version)
                } else {
                    String::new()
                },
                if entry.installed && entry.balance > 0 {
                    format!(" · 余额 {}", entry.balance)
                } else {
                    String::new()
                }
            );
            content = content.child(extension_card(
                entry.emoji,
                entry.label,
                copy,
                entry.installed,
                entry.builtin,
                controls,
            ));
        }
        content
    }
}
