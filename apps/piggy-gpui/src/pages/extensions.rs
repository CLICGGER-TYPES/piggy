use super::hover::Preview;
use crate::runtime_3d::Stage;
use crate::*;
use gpui::prelude::*;
use piggy_core::extensions::{ExtStatus, extension_by_key};

// Only these bundled activities are released. Preserve all other registry
// entries verbatim in the save, including their versions and inventories.
pub(crate) fn released_catalog(save: &NativeSave) -> Vec<ExtStatus> {
    piggy_core::extensions::statuses(save)
        .into_iter()
        .filter(|entry| released(entry.key))
        .collect()
}

pub(crate) fn released(key: &str) -> bool {
    matches!(key, HOUSE | "pomodoro")
}

impl PanelView {
    pub(crate) fn extension_enabled(&self, key: &str) -> bool {
        released(key)
            && self
                .ext_catalog
                .iter()
                .any(|e| e.key == key && e.installed && e.enabled)
    }
}

const HOUSE: &str = "scene-3d";

fn house_status(stage: Stage) -> (&'static str, &'static str) {
    match stage {
        Stage::Closed => ("关", "打开"),
        Stage::Starting => ("启动中", "取消"),
        Stage::Open => ("已开", "关闭"),
        Stage::Stopping => ("关闭中", "关闭中"),
        Stage::Failed => ("失败", "重试"),
    }
}

pub(super) fn extension_preview(entry: &ExtStatus, stage: Stage) -> Preview {
    let title = format!("{} {}", entry.emoji, entry.label);
    let mut lines = vec![entry.description.to_owned()];
    let hint = if entry.key == HOUSE {
        let (status, action) = house_status(stage);
        lines.push(format!("内置 · v{} · {status}", entry.version));
        if stage == Stage::Stopping {
            "正在关闭我的家园".into()
        } else {
            format!("点选后可{action}「我的家园」")
        }
    } else if entry.installed {
        let status = if entry.enabled {
            "已启用"
        } else {
            "已停用"
        };
        let mut version = format!("v{} · {status}", entry.version);
        if entry.update_available {
            version.push_str(&format!(" · 可升级至 v{}", entry.latest));
        }
        lines.push(version);
        if let Some(shelf) = extension_by_key(entry.key).and_then(|info| info.shelf) {
            lines.push(format!("余额 {} {}", entry.balance, shelf.currency_label));
        } else if entry.balance != 0 {
            lines.push(format!("余额 {}", entry.balance));
        }
        "点选后管理扩展".into()
    } else {
        lines.push(format!("v{} · 未安装", entry.latest));
        "点选后可从本地安装".into()
    };
    lines.push(hint);
    Preview::new(title, lines)
}

impl PiggyPanel {
    pub(crate) fn clear_extension_selection(&mut self) {
        self.ext_selected = None;
        self.ext_remove = None;
    }

    pub(crate) fn render_extensions(&mut self, cx: &mut Context<Self>) -> PanelFrame {
        let stage = self.runtime_3d.stage();
        // The house ships with the app. It participates in Installed, but
        // its process controls never touch the save's extension registry.
        let house = ExtStatus {
            key: HOUSE,
            label: "我的家园",
            emoji: "🏡",
            description: "和小猪逛逛我的家园，独处时可以装修，联机时好友会来串门。",
            version: piggy_core::VERSION.into(),
            latest: piggy_core::VERSION,
            installed: true,
            enabled: stage == Stage::Open,
            builtin: true,
            update_available: false,
            balance: 0,
        };
        let catalog = std::iter::once(&house).chain(&self.view.ext_catalog);
        let installed = catalog.clone().filter(|entry| entry.installed).count();
        let total = self.view.ext_catalog.len() + 1;
        let filter = self.catalogue_filter(Grid::Extensions);
        let mut content = self
            .panel_frame(cx)
            .header(app_header(
                "🧩",
                "扩展",
                Some(format!("{installed} / {total} 已安装").into()),
                cx.listener(Self::back_click),
            ))
            .child(self.catalogue_filters(Grid::Extensions, &["全部", "已安装", "可安装"], cx));
        let mut grid = Tiles::default();
        let mut selection = None;
        for entry in catalog.filter(|entry| filter == 0 || entry.installed == (filter == 1)) {
            let key = entry.key;
            let selected = self.ext_selected == Some(key);
            if selected {
                selection = Some(entry);
            }
            let color = if key == HOUSE {
                TileColor::Green
            } else {
                TileColor::Red
            };
            let mut style = TileStyle {
                selected,
                dim: !entry.installed,
                ..Default::default()
            };
            if entry.update_available {
                style.badge = Some("升级");
            } else if entry.enabled {
                style.progress_badge = Some(if key == HOUSE { "已开" } else { "开" }.into());
            } else {
                style.quantity = Some(
                    if key == HOUSE {
                        house_status(stage).0
                    } else if entry.installed {
                        "关"
                    } else {
                        "未装"
                    }
                    .into(),
                );
            }
            grid = grid.child(
                app_tile(key, entry.emoji, entry.label, color, style)
                    .id(gpui::SharedString::from(format!("ext-tile-{key}")))
                    .tooltip(extension_preview(entry, stage).tooltip())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.ext_remove = None;
                        this.ext_selected = (!selected).then_some(key);
                        this.notice = None;
                        cx.notify();
                    })),
            );
        }
        if filter == 2 && installed == total {
            return content
                .child(empty_state("所有扩展都已安装").min_h(px(NINE_GRID_HEIGHT - 65.)));
        }
        content = content.child(self.paged_tiles(Grid::Extensions, grid, cx));
        if let Some(entry) = selection {
            content = content.child(self.extension_actions(entry, cx));
        }
        content
    }

    fn extension_actions(&self, entry: &ExtStatus, cx: &mut Context<Self>) -> Div {
        let key = entry.key;
        let card = div()
            .flex_none()
            .mt(px(6.))
            .px(px(10.))
            .py(px(8.))
            .rounded(px(14.))
            .border_1()
            .border_color(rgb(theme::BORDER_LIGHT))
            .bg(rgb(theme::BG_CONTENT))
            .text_size(px(11.))
            .text_color(rgb(theme::TEXT));
        if self.ext_remove == Some(key) {
            return card
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(format!("卸载「{}」并清空它的数据？", entry.label))
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .gap(px(6.))
                        .child(
                            mini_button("cancel-remove", "取消", false).on_click(cx.listener(
                                |this, _, _, cx| {
                                    this.ext_remove = None;
                                    cx.notify();
                                },
                            )),
                        )
                        .child(mini_button("remove-extension", "确认卸载", true).on_click(
                            cx.listener(move |this, _, _, cx| {
                                this.clear_extension_selection();
                                this.apply_ext_remove(key, cx);
                            }),
                        )),
                );
        }
        let mut row = card.flex().items_center().gap(px(6.)).child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::BOLD)
                .child(entry.label),
        );
        if key == HOUSE {
            let stage = self.runtime_3d.stage();
            let (_, action) = house_status(stage);
            return if stage == Stage::Stopping {
                row.child(action)
            } else {
                row.child(
                    mini_button(HOUSE, action, true)
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_3d(cx))),
                )
            };
        }
        if !entry.installed {
            return row.child(
                mini_button("ext-install", format!("安装 v{}", entry.latest), true).on_click(
                    cx.listener(move |this, _, _, cx| {
                        if this.catalogue_filter(Grid::Extensions) == 2 {
                            this.clear_extension_selection();
                        }
                        this.apply_ext_install(key, cx);
                    }),
                ),
            );
        }
        let enabled = entry.enabled;
        row = row.child(switch("ext-toggle", enabled).on_click(cx.listener(
            move |this, _, _, cx| {
                this.apply_ext_toggle(key, !enabled, cx);
            },
        )));
        if entry.update_available {
            row = row.child(
                mini_button("ext-upgrade", "升级", true)
                    .on_click(cx.listener(move |this, _, _, cx| this.apply_ext_upgrade(key, cx))),
            );
        }
        if enabled {
            row = row.child(mini_button("ext-open", "打开", true).on_click(cx.listener(
                |this, _, window, cx| {
                    this.clear_extension_selection();
                    this.route = Route::App(AppKey::Pomodoro);
                    this.resize_panel(window, cx);
                    cx.notify();
                },
            )));
        }
        row.child(
            mini_button("ext-remove", "卸载", false).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.ext_remove = Some(key);
                    cx.notify();
                },
            )),
        )
    }
}
