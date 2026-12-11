use super::actions::{Action, DAY};
use super::catalog::{ART, scenes};
use super::*;
use gpui::{SharedString, prelude::*};
use std::collections::BTreeMap;

const TABS: [(Page, &str); 6] = [
    (Page::Status, "状态"),
    (Page::Growth, "成长生病"),
    (Page::Looks, "形态皮肤"),
    (Page::Activities, "玩法活动"),
    (Page::Time, "时间动作"),
    (Page::Values, "数值"),
];

const ACTIONS: [(&str, DesktopMotion); 8] = [
    ("💫 打滚", DesktopMotion::Roll),
    ("🦋 追蝴蝶", DesktopMotion::Butterfly),
    ("🐾 挠痒", DesktopMotion::Scratch),
    ("🙆 伸懒腰", DesktopMotion::Stretch),
    ("👀 张望", DesktopMotion::Look),
    ("🫧 吹泡泡", DesktopMotion::Bubbles),
    ("💤 打盹", DesktopMotion::Nap),
    ("🐷 点头", DesktopMotion::Nod),
];

#[derive(Clone, Copy)]
enum Tone {
    Cream,
    Mint,
    Danger,
}

struct Entry {
    text: SharedString,
    action: Action,
    tone: Tone,
    disabled: bool,
}

impl Entry {
    fn new(text: impl Into<SharedString>, action: Action) -> Self {
        Self {
            text: text.into(),
            action,
            tone: Tone::Cream,
            disabled: false,
        }
    }

    fn good(mut self) -> Self {
        self.tone = Tone::Mint;
        self
    }

    fn danger(mut self) -> Self {
        self.tone = Tone::Danger;
        self
    }

    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl PiggyPanel {
    pub(crate) fn render_dev(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let close = mini_button("dev-off", "关闭", false)
            .bg(rgb(0xffe8de))
            .border_color(rgb(0xd7a595))
            .on_click(cx.listener(|this, _, window, cx| this.close_dev(window, cx)));
        let back = app_header(
            "🔧",
            "测试后台",
            None,
            cx.listener(|this, _, window, cx| {
                this.route = Route::Home;
                this.notice = None;
                this.resize_panel(window, cx);
                cx.notify();
            }),
        )
        .flex_1();
        let header = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(back)
            .child(
                div()
                    .flex_none()
                    .rounded_full()
                    .bg(rgb(theme::BG_CONTENT))
                    .px(px(5.))
                    .py(px(3.))
                    .text_size(px(9.))
                    .text_color(rgb(theme::TEXT_BODY))
                    .child(format!("v{}", piggy_core::VERSION)),
            )
            .child(close);
        let mut summary = div().grid().grid_cols(4).gap(px(4.));
        let level = if self.view.hatched {
            format!("Lv.{}", level_progress(self.view.xp).level)
        } else {
            "纸盒".into()
        };
        for stat in [
            level,
            format!("🪙 {}", self.view.coins),
            format!("🍚 {}%", self.view.satiety),
            format!("💚 {}/{}", self.view.health, self.view.max_health),
        ] {
            summary = summary.child(
                div()
                    .min_w_0()
                    .flex()
                    .justify_center()
                    .items_center()
                    .px(px(3.))
                    .py(px(4.))
                    .rounded(px(9.))
                    .border_1()
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .bg(rgb(theme::BG_INPUT))
                    .text_size(px(10.))
                    .font_weight(FontWeight::BOLD)
                    .child(emoji_label(stat.into(), 10.)),
            );
        }
        let mut tabs = div().grid().grid_cols(3).gap(px(5.));
        for (idx, (page, name)) in TABS.into_iter().enumerate() {
            tabs = tabs.child(
                mini_button(("dev-tab", idx), name, self.dev.page == page).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.dev.page = page;
                        this.notice = None;
                        cx.notify();
                    },
                )),
            );
        }
        let current = match self.dev.page {
            Page::Status => self.dev_status(cx),
            Page::Growth => self.dev_growth(cx),
            Page::Looks => self.dev_looks(cx),
            Page::Activities => self.dev_activities(cx),
            Page::Time => self.dev_time(cx),
            Page::Values => self.dev_values(),
        };
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap(px(9.))
            .px(px(12.))
            .pt(px(10.))
            .child(header)
            .child(summary)
            .child(tabs)
            .child(
                div()
                    .id(("dev-scroll", self.dev.page as usize))
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(px(1.))
                    .pb(px(11.))
                    .child(current),
            )
    }

    fn group(
        &self,
        title: &'static str,
        subtitle: impl Into<SharedString>,
        entries: impl IntoIterator<Item = Entry>,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut grid = div().grid().grid_cols(2).gap(px(5.));
        for (index, entry) in entries.into_iter().enumerate() {
            let (bg, border, ink) = match entry.tone {
                Tone::Cream => (theme::BG_INPUT, theme::BORDER_LIGHT, theme::TEXT),
                Tone::Mint => (0xe4f5e7, 0xb4d7bb, 0x315e41),
                Tone::Danger => (0xffebe3, 0xedbfad, 0x843e33),
            };
            let disabled = entry.disabled || self.retry_save.is_some();
            let label = entry.text.clone();
            let chip = div()
                .id((title, index))
                .relative()
                .min_w_0()
                .min_h(px(29.))
                .px(px(5.))
                .py(px(4.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(11.))
                .border_2()
                .border_color(rgb(border))
                .bg(rgb(bg))
                .text_size(px(11.))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(ink))
                .child(emoji_label(entry.text, 12.))
                .when(disabled, |chip| chip.opacity(0.49))
                .when(!disabled, |chip| {
                    chip.cursor_pointer()
                        .shadow(vec![theme::tile_shadow(2.)])
                        .hover(|chip| chip.top(px(-1.)).border_color(rgb(theme::BORDER)))
                        .active(|chip| chip.top(px(1.)).shadow(vec![theme::tile_shadow(0.5)]))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.run_dev_action(entry.action.clone(), &label, window, cx);
                        }))
                });
            grid = grid.child(chip);
        }
        card(title, subtitle).child(grid)
    }

    fn dev_status(&self, cx: &mut Context<Self>) -> Div {
        let cause = if !self.view.hatched {
            "先孵化才能测试死亡。"
        } else if self.view.dead {
            "小猪已去世，可以直接复活。"
        } else {
            "复活仅在死亡时可用。重置后回到新纸盒。"
        };
        rows()
            .child(
                self.group(
                    "照料状态",
                    "一键设置饱食、心情、清洁和健康。",
                    [
                        Entry::new("😊 满状态", Action::Full)
                            .good()
                            .disabled(self.view.dead),
                        Entry::new("🍎 饿", Action::Need("satiety")),
                        Entry::new("🫧 脏", Action::Need("cleanliness")),
                        Entry::new("🥺 孤单", Action::Need("happiness")),
                    ],
                    cx,
                ),
            )
            .child(self.group(
                "资源",
                "金币、三维与全店道具。",
                [
                    Entry::new("🪙 +100", Action::Coins(None)).good(),
                    Entry::new("🪙 9999", Action::Coins(Some(9999))),
                    Entry::new("🧠+5 ✨+5 💪+5", Action::Traits),
                    Entry::new("🎁 一键拿齐", Action::GiveAll).good(),
                ],
                cx,
            ))
            .child(
                self.group(
                    "生死",
                    cause,
                    [
                        Entry::new("💀 弄死", Action::Kill)
                            .danger()
                            .disabled(!self.view.hatched || self.view.dead),
                        Entry::new("✨ 复活", Action::Revive)
                            .good()
                            .disabled(!self.view.dead),
                        Entry::new("📦 领养", Action::Adopt),
                        Entry::new("🔄 重置", Action::Reset).danger(),
                    ],
                    cx,
                ),
            )
    }

    fn dev_growth(&self, cx: &mut Context<Self>) -> Div {
        let live = self.view.hatched && !self.view.dead;
        let levels = [
            (0, "📦 纸盒"),
            (1, "幼年 Lv1"),
            (10, "青年 Lv10"),
            (40, "成年 Lv40"),
            (60, "满级 Lv60"),
        ];
        let illness = [
            ("🤧 感冒 1期", 0, 1),
            ("🤒 发烧 2期", 0, 2),
            ("😷 咳嗽", 1, 1),
            ("🤢 肚子胀", 2, 1),
            ("😵 头晕", 3, 1),
            ("🩹 瘙痒", 4, 1),
            ("☠️ 肺炎 4期", 0, 4),
        ];
        rows()
            .child(
                self.group(
                    "成长阶段",
                    "等级对应阶段，天数可单独归零。",
                    levels
                        .into_iter()
                        .map(|(level, label)| {
                            Entry::new(label, Action::Level(level))
                                .disabled(level > 0 && self.view.dead)
                        })
                        .chain([Entry::new("⏪ 天数归零", Action::ResetAge)]),
                    cx,
                ),
            )
            .child(self.group(
                "体重",
                "按当前等级的理想体重切换。",
                [
                    Entry::new("⚖️ 正常", Action::Weight(1.)),
                    Entry::new("🐷 圆润", Action::Weight(1.31)),
                    Entry::new("🐖 胖胖", Action::Weight(1.61)),
                ],
                cx,
            ))
            .child(
                self.group(
                    "疾病",
                    if live {
                        "五条病链，肺炎为危重（健康 1）。"
                    } else {
                        "孵化并存活后可测试疾病。"
                    },
                    illness
                        .into_iter()
                        .map(|(label, chain, stage)| {
                            Entry::new(label, Action::Illness(chain, stage)).disabled(!live)
                        })
                        .chain([Entry::new("💚 治好", Action::Cure)
                            .good()
                            .disabled(!live || self.view.illness.is_none())]),
                    cx,
                ),
            )
    }

    fn dev_looks(&self, cx: &mut Context<Self>) -> Div {
        let stop = !self.view.hatched || self.view.dead;
        let skins = std::iter::once(Entry::new("🐖 默认皮肤", Action::Skin("default".into())))
            .chain(SKINS.iter().map(|skin| {
                Entry::new(
                    format!("{} {}", skin.emoji, skin.label),
                    Action::Skin(skin.key.into()),
                )
            }))
            .chain(self.view.custom_skins.iter().map(|skin| {
                Entry::new(
                    format!("{} {}", skin.emoji, skin.label),
                    Action::Skin(skin.key.clone()),
                )
            }));
        rows()
            .child(
                self.group(
                    "形态",
                    if !self.view.hatched {
                        "先孵化。"
                    } else if self.view.dead {
                        "先复活。"
                    } else {
                        "切换特殊形态时会补足等级。"
                    },
                    [
                        Entry::new("👑 猪猪王", Action::Form(Some("king")))
                            .good()
                            .disabled(stop),
                        Entry::new("😈 恶魔猪", Action::Form(Some("devil"))).disabled(stop),
                        Entry::new("🐖 恢复普通", Action::Form(None)).disabled(stop),
                    ],
                    cx,
                ),
            )
            .child(self.group(
                "晋升道具",
                "每次往背包发一件，供正常晋升使用。",
                [
                    Entry::new("👑 给猪猪王道具", Action::Give("crown")),
                    Entry::new("😈 给恶魔猪道具", Action::Give("contract")),
                ],
                cx,
            ))
            .child(self.group(
                "内置与导入皮肤",
                "职业皮肤可直接试穿。特殊形态会盖住皮肤。",
                skins,
                cx,
            ))
    }

    fn dev_activities(&self, cx: &mut Context<Self>) -> Div {
        let waiting = matches!(self.fishing_phase, FishingPhase::Waiting(_));
        let fish_full = self.view.fish_bag >= self.view.fish_bag_cap as i64;
        let fish_entries = |keys: &[&str]| -> Vec<Entry> {
            FISH.iter()
                .filter(|fish| keys.contains(&fish.key))
                .map(|fish| {
                    Entry::new(
                        format!("{} {}", fish.emoji, fish.label),
                        Action::Fish(fish.key),
                    )
                    .disabled(fish_full)
                })
                .collect()
        };
        let extensions: Vec<_> = self
            .view
            .ext_catalog
            .iter()
            .filter(|ext| ext.installed)
            .map(|ext| {
                let label = if ext.enabled { "关掉" } else { "打开" };
                Entry::new(
                    format!("{} {label}{}", ext.emoji, ext.label),
                    Action::Extension(ext.key, !ext.enabled),
                )
            })
            .collect();
        rows()
            .child(
                self.group(
                    "番茄钟",
                    if self.pomodoro.active {
                        "立刻到点并结算专注奖励。"
                    } else {
                        "没有正在进行的番茄钟。"
                    },
                    [Entry::new("🍅 完成当前", Action::FinishFocus)
                        .good()
                        .disabled(!self.pomodoro.active)],
                    cx,
                ),
            )
            .child(
                self.group(
                    "钓鱼",
                    if fish_full {
                        "鱼篓已满。卖出几条后可以继续放鱼。"
                    } else if waiting {
                        "已经抛竿，可以跳过等待。"
                    } else {
                        "抛竿后可跳过等待，点鱼可直接放入鱼篓。"
                    },
                    std::iter::once(Entry::new("❗ 跳过等待", Action::SkipBite).disabled(!waiting))
                        .chain(fish_entries(&[
                            "fish_crucian",
                            "fish_koi",
                            "fish_abyss_king",
                        ])),
                    cx,
                ),
            )
            .child(self.group(
                "签到",
                "设定下一次签到的天数，今天可再签。",
                (1..=7).map(|day| Entry::new(format!("📅 第 {day} 天"), Action::SignIn(day))),
                cx,
            ))
            .child(self.group(
                "礼包与生日",
                "桌宠会同步显示待领礼包和生日蛋糕。",
                [
                    Entry::new("🎁 攒 1 个", Action::Gifts(1)).good(),
                    Entry::new("🎁 攒满 3 个", Action::Gifts(3)).good(),
                    Entry::new("🚫 清空", Action::Gifts(0)).danger(),
                    Entry::new("🎂 过生日", Action::Birthday).good(),
                ],
                cx,
            ))
            .child(self.group(
                "更新",
                "测试设置页和首页的更新红点。",
                [
                    Entry::new("🔴 假装有新版", Action::FakeUpdate),
                    Entry::new("✅ 标为已读", Action::ReadUpdate).good(),
                ],
                cx,
            ))
            .child(self.group("扩展", "在当前存档启停已安装的扩展。", extensions, cx))
            .child(
                card("鱼种列表", "找到想要的鱼，点一下加入鱼篓。").child(self.disclosure(
                    "dev-list-fish",
                    self.dev.show_fish,
                    |state| &mut state.show_fish,
                    cx,
                )),
            )
            .when(self.dev.show_fish, |body| {
                body.child(self.group(
                    "全部鱼种",
                    "按图鉴顺序。",
                    FISH.iter().map(|fish| {
                        Entry::new(
                            format!("{} {}", fish.emoji, fish.label),
                            Action::Fish(fish.key),
                        )
                        .disabled(fish_full)
                    }),
                    cx,
                ))
            })
    }

    fn dev_time(&self, cx: &mut Context<Self>) -> Div {
        let motion_disabled = !self.view.hatched || self.view.dead || !desktop::has_desktop_pet(cx);
        rows()
            .child(self.group(
                "时间倍率",
                format!("当前 ×{}。", self.view.time_scale),
                [
                    Entry::new("×1 真实", Action::Scale(1)),
                    Entry::new("×12", Action::Scale(12)),
                    Entry::new("×30", Action::Scale(30)),
                    Entry::new("×60", Action::Scale(60)),
                ],
                cx,
            ))
            .child(self.group(
                "时间快进",
                "推进离线结算、外出和番茄时钟。",
                [
                    Entry::new("⏩ +1 小时", Action::Advance(DAY / 24)),
                    Entry::new("⏩ +1 天", Action::Advance(DAY)),
                    Entry::new("展开 / 收起面板", Action::Panel),
                    Entry::new("🕐 按时间说", Action::TimeTalk).disabled(self.view.quiet),
                ],
                cx,
            ))
            .child(
                self.group(
                    "桌宠动作",
                    "点击后立刻在桌宠窗口播放。",
                    ACTIONS
                        .into_iter()
                        .map(|(label, clip)| {
                            Entry::new(label, Action::Motion(clip)).disabled(motion_disabled)
                        })
                        .chain([
                            Entry::new("🚶 散步一次", Action::Motion(DesktopMotion::Walk))
                                .disabled(motion_disabled),
                        ]),
                    cx,
                ),
            )
            .child(
                card("立绘姿态预览", "预览仅改变桌宠画面，直到恢复自动。").child(self.disclosure(
                    "dev-list-art",
                    self.dev.show_art,
                    |state| &mut state.show_art,
                    cx,
                )),
            )
            .when(self.dev.show_art, |body| {
                body.child(
                    self.group(
                        "立绘与反馈图",
                        "含基础动作和旧版反馈图。",
                        [
                            ("恢复自动", None),
                            ("待机", Some("piglet/idle")),
                            ("眨眼", Some("piglet/blink")),
                            ("吃饭", Some("piglet/eat")),
                            ("洗澡", Some("piglet/bathe")),
                            ("玩耍", Some("piglet/play")),
                            ("摸头", Some("piglet/shy-pet")),
                            ("睡觉", Some("piglet/sleep")),
                            ("打工", Some("piglet/work")),
                            ("上学", Some("king/study")),
                            ("旅行", Some("round/trip")),
                            ("飞行", Some("devil/fly")),
                        ]
                        .into_iter()
                        .chain(ART.iter().map(|(key, label, _)| (*label, Some(*key))))
                        .map(|(label, art)| {
                            Entry::new(
                                format!("{} {label}", if art.is_none() { "🔄" } else { "🖼️" }),
                                Action::Art(art),
                            )
                        }),
                        cx,
                    ),
                )
            })
            .child(self.group(
                "触发台词",
                if self.view.quiet {
                    "已开启免打扰。"
                } else {
                    "按场景抽取一句，在桌宠气泡显示。"
                },
                scenes().map(|(label, lines)| {
                    Entry::new(format!("💬 {label}"), Action::Say(lines)).disabled(self.view.quiet)
                }),
                cx,
            ))
    }

    fn disclosure(
        &self,
        id: &'static str,
        expanded: bool,
        field: fn(&mut DevMode) -> &mut bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        mini_button(
            id,
            if expanded {
                "收起列表"
            } else {
                "展开列表"
            },
            expanded,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            let flag = field(&mut this.dev);
            *flag = !*flag;
            cx.notify();
        }))
    }

    fn dev_values(&self) -> Div {
        let v = &self.view;
        let level = level_progress(v.xp);
        let body = match v.body_class.as_str() {
            "round" => "圆润",
            "fat" => "胖胖",
            _ => "正常",
        };
        let active = self.activity_banner().unwrap_or_else(|| "在家".into());
        let values = [
            ("阶段", format!("{} · {} 天", v.stage_label, v.age_days)),
            (
                "等级",
                if level.maxed {
                    "Lv.60 · 满级".into()
                } else {
                    format!("Lv.{} · 还差 {} 成长", level.level, level.to_next)
                },
            ),
            (
                "饱食 / 心情 / 清洁",
                format!("{}% / {}% / {}%", v.satiety, v.happiness, v.cleanliness),
            ),
            ("健康", format!("{}/{}", v.health, v.max_health)),
            ("体重", format!("{} g · {body}", v.weight_g)),
            ("金币", v.coins.to_string()),
            (
                "智力 / 魅力 / 武力",
                format!("{} / {} / {}", v.intel, v.charm, v.strong),
            ),
            (
                "当前疾病",
                v.illness
                    .as_ref()
                    .map_or("—".into(), |illness| illness.name.to_string()),
            ),
            ("外出活动", active),
            (
                "签到",
                format!("第 {} 天 · 累计 {} 次", v.daily.day, v.daily.total),
            ),
            ("待领礼包", v.daily.unclaimed.to_string()),
            ("免打扰", if v.quiet { "开" } else { "关" }.into()),
            ("时间倍率", format!("×{}", v.time_scale)),
        ];
        let mut body = rows().child(
            card("实时数值", "当前存档与桌宠状态。").children(
                values
                    .into_iter()
                    .map(|(label, value)| value_row(label, value)),
            ),
        );
        if let Some(save) = &self.save {
            let coin = piggy_core::stats::coin_stats(save);
            let mut economy = card("金币收支", "最近 7 天与累计变化。").child(value_row(
                "累计",
                format!("+{} / −{}", coin.income, coin.expense),
            ));
            let mut days = BTreeMap::<String, (i64, i64)>::new();
            if let Some(history) = save.owner["stats"]["coinHistory"].as_array() {
                for entry in history {
                    if let (Some(at), Some(delta)) = (entry["at"].as_i64(), entry["delta"].as_i64())
                        && at >= now_ms().saturating_sub(7 * DAY)
                    {
                        let (income, expense) = days.entry(current_day_key(at)).or_default();
                        *income += delta.max(0);
                        *expense += delta.saturating_neg().max(0);
                    }
                }
            }
            if days.is_empty() {
                economy = economy.child(value_row("最近 7 天", "暂无记录"));
            }
            for (day, (income, expense)) in days.into_iter().rev().take(7) {
                economy = economy.child(value_row(day, format!("+{income} / −{expense}")));
            }
            body = body.child(economy);
        }
        body.child(
            card("扩展状态", "").children(v.ext_catalog.iter().map(|ext| {
                value_row(
                    ext.label,
                    if !ext.installed {
                        "未安装"
                    } else if ext.enabled {
                        "开启"
                    } else {
                        "关闭"
                    },
                )
            })),
        )
    }
}

fn rows() -> Div {
    div().flex().flex_none().flex_col().gap(px(8.))
}

fn card(title: &'static str, subtitle: impl Into<SharedString>) -> Div {
    let subtitle = subtitle.into();
    div()
        .flex()
        .flex_none()
        .flex_col()
        .gap(px(5.))
        .p(px(8.))
        .rounded(px(14.))
        .border_2()
        .border_color(rgb(theme::BORDER_LIGHT))
        .bg(rgb(theme::BG_CONTENT))
        .child(
            div()
                .font_weight(FontWeight::BOLD)
                .text_size(px(12.))
                .text_color(rgb(theme::TEXT))
                .child(title),
        )
        .when(!subtitle.is_empty(), |body| {
            body.child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(theme::TEXT_BODY))
                    .child(subtitle),
            )
        })
}

fn value_row(key: impl Into<SharedString>, value: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(7.))
        .py(px(2.))
        .border_b_1()
        .border_color(rgb(theme::BORDER_LIGHT))
        .child(div().text_color(rgb(theme::TEXT_BODY)).child(key.into()))
        .child(
            div()
                .text_right()
                .font_weight(FontWeight::BOLD)
                .child(value.into()),
        )
}
