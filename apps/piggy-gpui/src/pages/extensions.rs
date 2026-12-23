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
    matches!(key, HOUSE | "pomodoro" | "farm" | "mine")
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
            "正在关闭出猪屋".into()
        } else {
            format!("点选后可{action}「出猪屋」")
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

fn game_status(panel: &PiggyPanel, entry: &ExtStatus, now: i64) -> Option<(&'static str, String)> {
    if !entry.enabled {
        return None;
    }
    let save = panel.save.as_ref()?;
    match entry.key {
        "farm" => {
            let mut farm = save.farm.clone();
            farm.settle_helper(now);
            let ripe = (0..farm.unlocked)
                .filter(|&index| farm.view(index, now).is_some_and(|plot| plot.ripe))
                .count();
            Some((
                if ripe > 0 { "可收" } else { "开" },
                format!("Lv.{} · {ripe} 块可收获", farm.level),
            ))
        }
        "mine" => Some(("开", save.mine.summary(now))),
        _ => None,
    }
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
            label: "出猪屋",
            emoji: "🏡",
            description: "和小猪逛逛出猪屋，独处时可以装修，联机时好友会来串门。",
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
        let now = now_ms();
        let mut selection = None;
        for entry in catalog.filter(|entry| filter == 0 || entry.installed == (filter == 1)) {
            let key = entry.key;
            let selected = self.ext_selected == Some(key);
            let status = game_status(self, entry, now);
            let preview = match &status {
                Some((_, summary)) => Preview::summary(entry.emoji, entry.label, summary.clone()),
                None => extension_preview(entry, stage),
            };
            if selected {
                selection = Some((entry, status.as_ref().map(|(_, line)| line.clone())));
            }
            let color = match key {
                HOUSE | "farm" => TileColor::Green,
                "mine" => TileColor::Blue,
                _ => TileColor::Red,
            };
            let mut style = TileStyle {
                selected,
                dim: !entry.installed,
                ..Default::default()
            };
            if entry.update_available {
                style.badge = Some("升级");
            } else if entry.enabled {
                style.progress_badge = Some(if key == HOUSE {
                    "已开".into()
                } else if let Some((badge, _)) = status {
                    badge.into()
                } else {
                    "开".into()
                });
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
                    .tooltip(preview.tooltip())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.ext_remove = None;
                        this.ext_selected = (!selected).then_some(key);
                        this.notice = None;
                        this.resize_panel(window, cx);
                        cx.notify();
                    })),
            );
        }
        if filter == 2 && installed == total {
            return content.child(super::grid::empty_tiles("所有扩展都已安装"));
        }
        content = content.child(self.paged_tiles(Grid::Extensions, grid, cx));
        if let Some((entry, summary)) = selection {
            content = content.child(self.extension_actions(entry, summary, cx));
        }
        content
    }

    fn extension_actions(
        &self,
        entry: &ExtStatus,
        summary: Option<String>,
        cx: &mut Context<Self>,
    ) -> Div {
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
        let title = div()
            .flex_1()
            .min_w_0()
            .font_weight(FontWeight::BOLD)
            .child(entry.label);
        let mut row = div().flex().items_center().gap(px(6.));
        let has_summary = summary.is_some();
        let card = if let Some(summary) = summary {
            card.flex().flex_col().gap(px(6.)).child(
                div()
                    .flex()
                    .items_center()
                    .child(title)
                    .child(div().text_color(rgb(theme::TEXT_MUTED)).child(summary)),
            )
        } else {
            row = row.child(title);
            card
        };
        if key == HOUSE {
            let stage = self.runtime_3d.stage();
            let (_, action) = house_status(stage);
            return card.child(if stage == Stage::Stopping {
                row.child(action)
            } else {
                row.child(
                    mini_button(HOUSE, action, true)
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_3d(cx))),
                )
            });
        }
        if !entry.installed {
            return card.child(row.child(
                mini_button("ext-install", format!("安装 v{}", entry.latest), true).on_click(
                    cx.listener(move |this, _, _, cx| {
                        if this.catalogue_filter(Grid::Extensions) == 2 {
                            this.clear_extension_selection();
                        }
                        this.apply_ext_install(key, cx);
                    }),
                ),
            ));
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
        if enabled && key == "pomodoro" {
            row = row.child(mini_button("ext-open", "打开", true).on_click(cx.listener(
                |this, _, window, cx| {
                    this.clear_extension_selection();
                    this.route = Route::App(AppKey::Pomodoro);
                    this.resize_panel(window, cx);
                    cx.notify();
                },
            )));
        }
        if enabled && let Some(game) = game_for(key) {
            if game == AppKey::Farm {
                row = row
                    .child(
                        mini_button("ext-open-small-farm", "进入小农场", true).on_click(
                            cx.listener(move |this, _, window, cx| {
                                if this.view.extension_enabled(key) {
                                    this.clear_extension_selection();
                                    this.farm_ui = Default::default();
                                    this.route = Route::App(AppKey::Farm);
                                    this.notice = None;
                                    this.resize_panel(window, cx);
                                    cx.notify();
                                }
                            }),
                        ),
                    )
                    .child(mini_button("ext-open-big-farm", "大农场", false).on_click(
                        cx.listener(move |this, _, _, cx| {
                            if this.view.extension_enabled(key) {
                                cx.defer(move |cx| {
                                    crate::desktop::open_extension_game(AppKey::Farm, cx)
                                });
                            }
                        }),
                    ));
            } else {
                row = row.child(mini_button("ext-open-game", "进入矿洞挖矿", true).on_click(
                    cx.listener(move |this, _, window, cx| {
                        if this.view.extension_enabled(key) {
                            this.clear_extension_selection();
                            this.mine_ui = Default::default();
                            this.notice = None;
                            this.route = Route::App(game);
                            this.resize_panel(window, cx);
                            cx.notify();
                        }
                    }),
                ));
            }
        }
        card.child(row.when(has_summary, |row| row.justify_between()).child(
            mini_button("ext-remove", "卸载", false).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.ext_remove = Some(key);
                    cx.notify();
                },
            )),
        ))
    }
}

fn game_for(key: &str) -> Option<AppKey> {
    match key {
        "farm" => Some(AppKey::Farm),
        "mine" => Some(AppKey::Mine),
        _ => None,
    }
}

impl PiggyPanel {
    // Derive countdowns from the clock on render. No writes or background
    // simulation are needed between actions, including while the app is closed.
    pub(crate) fn refresh_games(&mut self, cx: &mut Context<Self>) {
        if self.game_tick_pending || !self.shows_games(cx) {
            return;
        }
        self.game_tick_pending = true;
        cx.spawn(async move |panel, cx| {
            Timer::after(Duration::from_secs(1)).await;
            let _ = panel.update(cx, |panel, cx| {
                panel.game_tick_pending = false;
                if panel.shows_games(cx) {
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn shows_games(&self, cx: &App) -> bool {
        desktop::extension_game_open(cx)
            || matches!(
                self.route,
                Route::App(AppKey::Farm | AppKey::Mine | AppKey::Extensions)
            )
    }

    pub(crate) fn play_farm_with_wallet(
        &mut self,
        cx: &mut Context<Self>,
        action: impl FnOnce(&mut NativeSave, i64, &mut i64) -> Result<String, String>,
    ) {
        self.notice = Some(
            self.commit_game_for(AppKey::Farm, action)
                .unwrap_or_else(|error| error),
        );
        cx.notify();
    }

    #[allow(dead_code)]
    pub(crate) fn play_farm_action(
        &mut self,
        cx: &mut Context<Self>,
        action: impl FnOnce(&mut NativeSave, i64) -> Result<String, String>,
    ) {
        self.play_farm_with_wallet(cx, |save, now, _| action(save, now));
    }

    #[cfg(test)]
    fn commit_game(
        &mut self,
        action: impl FnOnce(&mut NativeSave, i64, &mut i64) -> Result<String, String>,
    ) -> Result<String, String> {
        let Route::App(game @ (AppKey::Farm | AppKey::Mine)) = self.route else {
            return Err("请先进入游戏".into());
        };
        self.commit_game_for(game, action)
    }

    pub(crate) fn commit_game_for(
        &mut self,
        game: AppKey,
        action: impl FnOnce(&mut NativeSave, i64, &mut i64) -> Result<String, String>,
    ) -> Result<String, String> {
        if self.retry_save.is_some() {
            return Err("上次操作未保存，请先重试".into());
        }
        let mut save = self.save.clone().ok_or("没有可写入的存档")?;
        if !piggy_core::extensions::enabled(&save, game.key()) {
            return Err("请先启用扩展".into());
        }
        let mut coins = save.owner["coins"].as_i64().unwrap_or(self.view.coins);
        let now = now_ms();
        if game == AppKey::Farm {
            save.farm.settle_helper(now);
        }
        let message = action(&mut save, now, &mut coins)?;
        if coins < 0 {
            return Err("金币不足".into());
        }
        save.owner["coins"] = Value::from(coins);
        self.save_change(save, PendingChange::GameWallet(coins))
            .map_err(|err| format!("保存失败，请重试：{err}"))?;
        Ok(message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game_panel() -> PiggyPanel {
        let mut panel = PiggyPanel::new();
        let mut save = SaveStore::first_run_save().unwrap();
        save.pig["soundOn"] = Value::Bool(false);
        panel.view = PanelView::from_native(&save);
        panel.save = Some(save);
        panel.store = None;
        panel.route = Route::App(AppKey::Farm);
        panel
    }

    #[test]
    fn game_routes_fill_their_design_bounds_at_each_scale() {
        let mut panel = game_panel();
        for (game, w, h) in [(AppKey::Farm, 292_f32, 520_f32), (AppKey::Mine, 344., 628.)] {
            panel.route = Route::App(game);
            for scale in [100, 125, 150] {
                panel.view.panel_scale = scale;
                let zoom = panel.panel_zoom();
                assert_eq!(
                    panel.panel_size(),
                    gpui::size(px((w * zoom).ceil()), px((h * zoom).ceil()))
                );
            }
        }
    }

    #[test]
    fn game_tiles_keep_details_off_the_badge() {
        let mut panel = game_panel();
        panel
            .save
            .as_mut()
            .unwrap()
            .farm
            .plant(0, "radish", 0)
            .unwrap();
        let farm = panel
            .view
            .ext_catalog
            .iter()
            .find(|e| e.key == "farm")
            .unwrap();
        assert_eq!(game_status(&panel, farm, 0).unwrap().0, "开");
        let (badge, summary) = game_status(&panel, farm, 24 * 3_600_000).unwrap();
        assert_eq!(badge, "可收");
        assert!(summary.contains("1 块可收获"));
        let mine = panel
            .view
            .ext_catalog
            .iter()
            .find(|e| e.key == "mine")
            .unwrap();
        let (badge, summary) = game_status(&panel, mine, 0).unwrap();
        assert_eq!(badge, "开");
        assert!(summary.contains("层") && summary.contains("体力"));
    }

    #[test]
    fn play_returns_to_extensions_then_to_the_origin() {
        let mut panel = game_panel();
        for game in [AppKey::Farm, AppKey::Mine] {
            assert!(panel.view.extension_enabled(game.key()));
            assert_eq!(game_for(game.key()), Some(game));
            for settings in [false, true] {
                panel.extensions_from_settings = settings;
                panel.route = Route::App(game);
                assert!(panel.back_one_level());
                assert_eq!(panel.route, Route::App(AppKey::Extensions));
                assert!(panel.back_one_level());
                assert_eq!(
                    panel.route,
                    if settings {
                        Route::App(AppKey::Settings)
                    } else {
                        Route::Home
                    }
                );
            }
        }
    }

    #[test]
    fn game_actions_commit_wallet_and_progress_together() {
        let temp = tempfile::tempdir().unwrap();
        let mut panel = game_panel();
        panel.store = Some(SaveStore::new(temp.path()));
        let start = panel.view.coins;
        panel
            .commit_game(|save, now, coins| {
                save.farm.buy_seed("radish", 1, coins)?;
                save.farm.plant(0, "radish", now)?;
                Ok("已种植".into())
            })
            .unwrap();
        let balance = panel.view.coins;
        assert!(balance < start);
        panel.route = Route::App(AppKey::Mine);
        panel
            .commit_game(|save, now, coins| save.mine.dig(6, now, coins))
            .unwrap();
        let saved = panel
            .store
            .as_ref()
            .unwrap()
            .read_native()
            .unwrap()
            .unwrap();
        assert_eq!(saved.owner["coins"], balance);
        assert!(saved.farm.plots[0].is_some());
        assert!(saved.mine.stamina < piggy_core::mine::MAX_STAMINA);
        assert_eq!(panel.save.as_ref().unwrap().farm, saved.farm);
        assert_eq!(panel.save.as_ref().unwrap().mine, saved.mine);
        let pack = save::transfer::export_pack(temp.path(), now_ms()).unwrap();
        let path = temp.path().join("test.zip");
        std::fs::write(&path, pack).unwrap();
        let (_, restored) = save::transfer::read_import(&path).unwrap();
        assert_eq!(restored.farm, saved.farm);
        assert_eq!(restored.mine, saved.mine);
        assert_eq!(restored.owner["coins"], balance);
    }

    #[test]
    fn failed_action_and_failed_write_leave_live_wallet_and_game_untouched() {
        let mut panel = game_panel();
        let before = panel.save.clone();
        let coins = panel.view.coins;
        assert!(
            panel
                .commit_game(|save, _, wallet| {
                    save.farm.exp += 1;
                    *wallet -= 1;
                    Err("操作取消".into())
                })
                .is_err()
        );
        assert!(panel.retry_save.is_none());
        assert!(
            panel
                .commit_game(|save, _, wallet| {
                    save.farm.exp += 1;
                    *wallet -= 1;
                    Ok("完成".into())
                })
                .is_err()
        );
        assert!(panel.retry_save.is_some());
        assert!(
            panel
                .commit_game(|_, _, _| panic!("pending save must not be replaced"))
                .is_err()
        );
        assert_eq!(panel.save, before);
        assert_eq!(panel.view.coins, coins);
    }
}
