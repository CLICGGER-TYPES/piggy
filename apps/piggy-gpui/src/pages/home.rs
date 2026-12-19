use crate::*;
use gpui::prelude::*;
use gpui::{Animation, AnimationExt};

impl AppKey {
    fn preview(self) -> super::hover::Preview {
        let summary = match self {
            Self::Status => "看看小猪的状态、成长和正在做的事",
            Self::Card => "编辑头像、名字、生日和个性签名",
            Self::Dex => "查看收集进度、藏品和成就",
            Self::Skins => "换上已解锁的皮肤，或导入玩家皮肤",
            Self::Study => "选择学段和课程，培养兴趣、取得证书",
            Self::Work => "按武力、魅力或智力挑选班次赚金币",
            Self::Shop => "选购食物、玩具、药品和其他用品",
            Self::Travel => "选择目的地，让小猪带回纪念品",
            Self::Bag => "使用物品，翻看日记和纪念品",
            Self::Pomodoro => "让小猪陪你专注，完成后领取奖励",
            Self::Fishing => "挑选钓具和钓点，抛竿钓鱼",
            Self::Farm => "照料作物，收获后到仓库出售",
            Self::Mine => "挖掘矿石，升级装备，前往更深的矿层",
            Self::Extensions => "进入小农场、矿洞挖矿、出猪屋，管理番茄钟",
            Self::Stats => "查看小猪的成长记录",
            Self::Online => "创建或加入房间，和朋友聊天、互动",
            Self::Settings => "调整声音、外观、通知、存档和系统设置",
            Self::Dev => "查看开发者工具和调试操作",
        };
        super::hover::Preview::summary(self.emoji(), self.label(), summary)
    }
}

impl PiggyPanel {
    pub(crate) fn render_home(&mut self, cx: &mut Context<Self>) -> AnyElement {
        if !self.view.hatched {
            return self.render_box_home(cx);
        }
        if !self.fish_sale_undo.is_empty() {
            self.ensure_undo_timer(cx);
        }
        let mut grid = Tiles::default();
        for app in self.home_apps() {
            grid = grid.child(
                piggy_ui::components::tile_with_badge(
                    app.key(),
                    app.emoji(),
                    app.label(),
                    app.color(),
                    self.home_tile_badge(app),
                )
                .id(gpui::SharedString::from(format!("home-tile-{}", app.key())))
                .tooltip(app.preview().tooltip())
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.play_sound(sound::Effect::Click);
                    this.route = Route::App(app);
                    this.notice = None;
                    match app {
                        AppKey::Settings => this.settings_section = None,
                        AppKey::Card => this.close_card_editors(),
                        AppKey::Extensions => {
                            this.clear_extension_selection();
                            this.extensions_from_settings = false;
                        }
                        AppKey::Bag => {
                            this.bag_back = Route::Home;
                            this.bag_shelf = BagShelf::Overview;
                            this.bag_confirm = None;
                            this.bag_diary_index = None;
                            this.bag_souvenir = None;
                        }
                        AppKey::Shop => {
                            this.wardrobe_shop_open = false;
                            this.wardrobe_shop_return = false;
                            this.shop_shelf = None;
                            this.shop_ext = None;
                            this.shop_pick = None;
                        }
                        AppKey::Study => this.study_stage = None,
                        AppKey::Work => {
                            this.work_trait = None;
                            this.work_pick = None;
                        }
                        AppKey::Dex => {
                            this.dex_section = None;
                            this.dex_detail = None;
                        }
                        _ => {}
                    }
                    this.resize_panel(window, cx);
                    cx.notify();
                })),
            );
        }

        grid = grid.child(
            app_tile("quit", "👋", "退出", TileColor::Peach, TileStyle::default())
                .id("home-quit")
                .tooltip(
                    super::hover::Preview::summary("👋", "退出", "关闭面板和桌面小猪").tooltip(),
                )
                .on_click(cx.listener(|_, _, _, cx| cx.quit())),
        );
        let update_notice = self
            .latest_update_release()
            .filter(|_| self.update_badge())
            .cloned();
        let mut content = panel_content().child(
            section_title(
                format!(
                    "{} Lv.{}",
                    self.view.name,
                    level_progress(self.view.xp).level
                ),
                Some(format!("🪙 {}", self.view.coins).into()),
            )
            .flex_none(),
        );
        if let Some(release) = update_notice {
            content = content.child(
                div()
                    .id("home-update-notice")
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .rounded(px(9.))
                    .border_1()
                    .border_color(rgb(theme::CORAL))
                    .px(px(10.))
                    .py(px(8.))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(12.))
                            .font_weight(FontWeight::BOLD)
                            .child(format!("🎉 稳定版 v{} 已发布", release.version)),
                    )
                    .child(mini_button("open-update-notice", "查看更新", true))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.mark_discovery_read();
                        this.route = Route::App(AppKey::Settings);
                        this.settings_section = Some(SettingsSection::Updates);
                        this.reset_scroll();
                        this.resize_panel(window, cx);
                        cx.notify();
                    })),
            );
        }
        content
            .child(self.paged_tiles(Grid::Home, grid, cx))
            .child(self.version_row(cx))
            .into_any_element()
    }
}

impl PiggyPanel {
    pub(crate) fn home_apps(&self) -> impl Iterator<Item = AppKey> + '_ {
        AppKey::ALL
            .into_iter()
            .filter(|app| {
                let key = match app {
                    AppKey::Pomodoro => "pomodoro",
                    AppKey::Fishing => "fishing",
                    _ => return true,
                };
                self.view.extension_enabled(key)
            })
            .chain(self.dev.enabled.then_some(AppKey::Dev))
    }

    pub(crate) fn home_tile_badge(&self, app: AppKey) -> Option<&'static str> {
        if app == AppKey::Status {
            if self.view.dead {
                Some("走了")
            } else if self.view.illness.is_some() {
                Some("生病")
            } else if self.view.activity.is_some()
                || self.view.study_activity.is_some()
                || self.view.work_activity.is_some()
                || self.view.interest_activity.is_some()
            {
                Some("在外面")
            } else {
                None
            }
        } else if app == AppKey::Settings
            && (self.update_badge()
                || self
                    .view
                    .ext_catalog
                    .iter()
                    .any(|e| e.installed && e.update_available))
        {
            Some(if self.dev.fake_update { "🔴" } else { "!" })
        } else if app == AppKey::Online {
            use piggy_room_client::client::ConnectionState;
            match self.online.state() {
                ConnectionState::Reconnecting => Some("重连"),
                ConnectionState::Joined => {
                    let room = self.online.client.as_ref()?.room()?;
                    match room
                        .players
                        .iter()
                        .filter(|player| player.connected)
                        .count()
                    {
                        0 => None,
                        1 => Some("1人"),
                        2 => Some("2人"),
                        3 => Some("3人"),
                        _ => Some("4人"),
                    }
                }
                _ => None,
            }
        } else {
            None
        }
    }

    pub(crate) fn home_page_step(&mut self, delta: isize) -> bool {
        let pages = self.home_pages();
        if pages <= 1 {
            return false;
        }
        let next = (self.home_page as isize + delta).clamp(0, pages as isize - 1);
        let changed = next as usize != self.home_page;
        self.home_page = next as usize;
        changed
    }

    fn version_row(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let version = format!("v{}", piggy_core::VERSION);
        div()
            .id("home-version")
            .w_full()
            .flex_none()
            .mt(px(4.))
            .text_center()
            .text_size(px(10.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(theme::TEXT_2))
            .child(
                self.dev_version_hint()
                    .map_or_else(|| version.clone(), |hint| format!("{version} · {hint}")),
            )
            .on_click(cx.listener(|this, _, window, cx| this.tap_dev_version(window, cx)))
    }

    fn render_box_home(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let reply = self.box_reply().map(str::to_owned);
        let intensity = f32::from(self.view.anim_intensity) / 100.;
        let poke = self.box_pokes;
        let art = crate::desktop_pet::paper_box(88.);
        let art = if intensity > 0. && poke > 0 {
            art.with_animation(
                ("box-shake", usize::from(poke)),
                Animation::new(Duration::from_millis(480)),
                move |element, phase| {
                    let dx = (phase * 29.).sin() * (1. - phase) * f32::from(poke) * 4. * intensity;
                    element.relative().left(px(dx))
                },
            )
            .into_any_element()
        } else {
            art.into_any_element()
        };
        panel_content()
            .items_center()
            .gap(px(4.))
            .child(div().h(px(21.)).when_some(reply, |line, reply| {
                line.px(px(8.))
                    .rounded_full()
                    .bg(rgb(theme::BG_INPUT))
                    .border_1()
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .flex()
                    .items_center()
                    .text_size(px(11.))
                    .child(reply)
            }))
            .child(
                div()
                    .id("box-art")
                    .cursor_pointer()
                    .child(piggy_ui::juice::pop("box-open", art))
                    .on_click(cx.listener(|this, _, window, cx| this.poke_from_panel(window, cx))),
            )
            .child(
                mini_button("box-poke", self.box_prompt(), false)
                    .on_click(cx.listener(|this, _, window, cx| this.poke_from_panel(window, cx))),
            )
            .when(self.dev.enabled, |home| {
                home.child(
                    mini_button("box-dev", "🔧 调试", false).on_click(
                        cx.listener(|this, _, window, cx| this.tap_dev_version(window, cx)),
                    ),
                )
            })
            .child(self.version_row(cx))
            .into_any_element()
    }
}
