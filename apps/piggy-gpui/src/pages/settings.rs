use crate::*;
use gpui::prelude::*;
use piggy_ui::components::{Slider, SliderChange};

#[derive(Clone, Copy)]
enum Percent {
    Volume,
    Animation,
    Panel,
    Bubble,
    Pet,
}

impl Percent {
    fn control(self, view: &PanelView, cx: &Context<PiggyPanel>) -> Div {
        let (title, range, value) = match self {
            Self::Volume => ("音量", save::VOLUME, view.volume),
            Self::Animation => ("手感 / 动画强度", save::ANIMATION, view.anim_intensity),
            Self::Panel => ("面板尺寸", save::PANEL_SCALE, view.panel_scale),
            Self::Bubble => ("气泡大小", save::BUBBLE_SCALE, view.bubble_scale),
            Self::Pet => ("小猪大小", save::PET_SCALE, view.scene_scale),
        };
        let owner = cx.weak_entity();
        let limits = format!("{}% – {}%", range.start(), range.end());
        let control = Slider::new(title, range, value, move |change, cx| {
            desktop::slider_drag(matches!(change, SliderChange::Preview(_)), cx);
            let _ = owner.update(cx, |panel, cx| {
                match change {
                    // Resizing the grabbed popup changes its origin under the
                    // pointer and may even flip it to the other side of the pet.
                    // Preview its percentage inline, resize on release.
                    SliderChange::Preview(_) if matches!(self, Self::Panel) => (),
                    SliderChange::Preview(value) => self.preview(&mut panel.view, value),
                    SliderChange::Commit(value) => self.commit(panel, value),
                }
                cx.notify();
            });
        });
        div()
            .flex_none()
            .py(px(6.))
            .border_b_1()
            .border_dashed()
            .border_color(rgb(theme::BORDER_LIGHT))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .mb(px(2.))
                    .child(
                        div()
                            .text_size(px(12.))
                            .font_weight(FontWeight::BOLD)
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child(limits),
                    ),
            )
            .child(control)
    }

    fn preview(self, view: &mut PanelView, value: u8) {
        match self {
            Self::Volume => view.volume = value,
            Self::Animation => view.anim_intensity = value,
            Self::Panel => view.panel_scale = value,
            Self::Bubble => view.bubble_scale = value,
            Self::Pet => view.scene_scale = value,
        }
    }

    fn commit(self, panel: &mut PiggyPanel, value: u8) {
        let Some(mut candidate) = panel.save.clone() else {
            self.preview(&mut panel.view, value);
            panel.notice = Some("没有可写入的存档".into());
            return;
        };
        let change = match self {
            Self::Panel => {
                update_panel_scale_field(&mut candidate, value);
                PendingChange::PanelScale(value)
            }
            Self::Bubble => {
                update_bubble_scale_field(&mut candidate, value);
                PendingChange::BubbleScale(value)
            }
            Self::Pet => {
                update_scene_scale_field(&mut candidate, value);
                PendingChange::SceneScale(value)
            }
            Self::Volume | Self::Animation => {
                let key = if matches!(self, Self::Volume) {
                    "volume"
                } else {
                    "animIntensity"
                };
                candidate.pig[key] = Value::from(value);
                PendingChange::View(PanelView::from_native(&candidate))
            }
        };
        if let Err(error) = panel.save_change(candidate, change) {
            if let Some(save) = &panel.save {
                panel.view = PanelView::from_native(save);
            }
            panel.notice = Some(format!("保存失败，可点重试：{error}"));
        } else if matches!(self, Self::Volume) {
            panel.play_sound(sound::Effect::Click);
        }
    }
}

impl SettingsSection {
    const ALL: [Self; 6] = [
        Self::SoundMotion,
        Self::Appearance,
        Self::Notifications,
        Self::SaveSync,
        Self::SystemNet,
        Self::Updates,
    ];

    fn summary(self) -> &'static str {
        match self {
            Self::SoundMotion => "总声音、提示音、小猪说话声、音量与动画强度",
            Self::Appearance => "调整大小、点击外部收起菜单、活动进度条样式和置顶",
            Self::Notifications => "提醒与勿扰：主动冒泡频率、静音时段与提醒",
            Self::SaveSync => "导入或导出存档包，设置本地云存档和同步目录",
            Self::SystemNet => "本机工作事件、开机自启、代理、时间倍率与离线照顾",
            Self::Updates => "查看当前版本，检查和下载更新",
        }
    }

    fn tile(self) -> (&'static str, &'static str, &'static str, TileColor) {
        match self {
            Self::SoundMotion => ("sound", "🔊", "声音动效", TileColor::Pink),
            Self::Appearance => ("appearance", "🖥️", "外观窗口", TileColor::Blue),
            Self::Notifications => ("notifications", "🔔", "提醒与勿扰", TileColor::Yellow),
            Self::SaveSync => ("save", "💾", "存档同步", TileColor::Teal),
            Self::SystemNet => ("system", "🌐", "系统网络", TileColor::Lime),
            Self::Updates => ("updates", "🔄", "版本更新", TileColor::Peach),
        }
    }
}

impl PiggyPanel {
    pub(crate) fn render_settings(&mut self, cx: &mut Context<Self>) -> PanelFrame {
        let frame = self.panel_frame(cx);
        let back = cx.listener(Self::back_click);
        let Some(section) = self.settings_section else {
            let grid = Tiles::default().children(SettingsSection::ALL.map(|section| {
                let (key, icon, title, color) = section.tile();
                let badge =
                    (section == SettingsSection::Updates && self.update_badge()).then_some("!");
                app_tile(
                    key,
                    icon,
                    title,
                    color,
                    TileStyle {
                        badge,
                        ..Default::default()
                    },
                )
                .id(key)
                .tooltip(super::hover::Preview::summary(icon, title, section.summary()).tooltip())
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.settings_section = Some(section);
                    this.notice = None;
                    this.resize_panel(window, cx);
                    cx.notify();
                }))
            }));
            return frame
                .header(app_header("⚙️", "设置", None, back))
                .child(self.paged_tiles(Grid::Settings, grid, cx));
        };
        let (_, icon, title, _) = section.tile();
        let frame = frame.header(app_header(icon, title, None, back));
        match section {
            SettingsSection::SoundMotion => self.sound_settings(frame, cx),
            SettingsSection::Appearance => self.appearance_settings(frame, cx),
            SettingsSection::Notifications => self.notification_settings(frame, cx),
            SettingsSection::SaveSync => self.save_settings(frame, cx),
            SettingsSection::SystemNet => self.system_settings(frame, cx),
            SettingsSection::Updates => self.update_settings(frame, cx),
        }
    }

    fn sound_settings(&mut self, content: PanelFrame, cx: &mut Context<Self>) -> PanelFrame {
        let sound = switch("setting-sound", self.view.sound_on).on_click(cx.listener(
            |this, _, window, cx| {
                this.apply_sound(!this.view.sound_on, window, cx);
            },
        ));

        let voice = switch("setting-voice", self.view.voice_on).on_click(cx.listener(
            |this, _, window, cx| {
                this.apply_setting("voice_on", Value::Bool(!this.view.voice_on), window, cx);
            },
        ));
        let sfx =
            switch("setting-sfx", self.view.sfx_on).on_click(cx.listener(|this, _, window, cx| {
                this.apply_setting("sfx_on", Value::Bool(!this.view.sfx_on), window, cx);
            }));
        let muted = !self.view.sound_on;
        let mut voice_style_control = segmented_control();
        for (key, label) in [
            ("animalese", "动森风"),
            ("oink", "猪猪哼唧"),
            ("mixed", "混合"),
        ] {
            voice_style_control = voice_style_control.child(
                segment_button(
                    gpui::SharedString::from(format!("voice-style-{key}")),
                    label,
                    self.view.voice_style == key,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_setting("voiceStyle", Value::from(key), window, cx);
                })),
            );
        }
        let preview_oink = mini_button("voice-oink-preview", "🐷 试听哼唧", false).on_click(
            cx.listener(|this, _, _, _| {
                if this.view.voice_volume().is_some() {
                    this.view.sync_sound_levels();
                    sound::play_oink(2);
                }
            }),
        );
        let mut emoji_control = segmented_control();
        for (key, label) in [("color", "内置"), ("text", "系统自带")] {
            emoji_control = emoji_control.child(
                segment_button(
                    gpui::SharedString::from(format!("emoji-{key}")),
                    label,
                    self.view.emoji_style == key,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_setting("emojiStyle", Value::from(key), window, cx);
                })),
            );
        }
        let pet_hand = switch("setting-pet-hand", self.view.pet_hand_enabled).on_click(
            cx.listener(|this, _, window, cx| {
                this.apply_setting(
                    "petHandEnabled",
                    Value::Bool(!this.view.pet_hand_enabled),
                    window,
                    cx,
                );
            }),
        );
        content
            .child(setting_switch_block(
                "🔊 总声音开关",
                if muted {
                    "已静音，保留下方两项偏好"
                } else {
                    "控制所有提示音和小猪说话声"
                },
                sound,
            ))
            .child(
                div()
                    .flex_none()
                    .pl(px(10.))
                    .when(muted, |d| d.opacity(0.55))
                    .child(setting_switch_block(
                        "🔔 交互提示音",
                        "点击、喂食、签到和番茄钟提示",
                        sfx,
                    ))
                    .child(setting_switch_block(
                        "🗣️ 小猪说话声",
                        "选择小猪说话的声音",
                        voice,
                    )),
            )
            .child(setting_body_block(
                "说话声线",
                "默认使用混合声线",
                voice_style_control,
            ))
            .child(preview_oink)
            .child(Percent::Volume.control(&self.view, cx))
            .child(Percent::Animation.control(&self.view, cx))
            .child(setting_switch_block(
                "摸摸小手",
                "按住小猪时显示摸摸的手",
                pet_hand,
            ))
            .child(setting_body_block(
                "图标风格",
                "使用内置彩色图标或系统字体",
                emoji_control,
            ))
            .children(self.skin_contact_card(cx))
    }

    fn appearance_settings(&mut self, content: PanelFrame, cx: &mut Context<Self>) -> PanelFrame {
        let pin = switch("setting-always-on-top", self.view.always_on_top).on_click(cx.listener(
            |this, _, window, cx| {
                this.apply_setting(
                    "always_on_top",
                    Value::Bool(!this.view.always_on_top),
                    window,
                    cx,
                );
            },
        ));
        let pin_note = match platform::PlatformKind::detect() {
            #[cfg(windows)]
            platform::PlatformKind::Windows if self.view.always_on_top => {
                "已通过 Windows 原生置顶保持在最前，立即生效"
            }
            #[cfg(windows)]
            platform::PlatformKind::Windows => "已关闭。开启后桌宠和随身面板会立即置顶。",
            platform::PlatformKind::X11 if self.view.always_on_top => {
                "已开启绝对置顶（部分独占全屏窗口可能由系统合成器优先）"
            }
            platform::PlatformKind::X11 => "已关闭。开启后桌宠和随身面板会请求跨工作区置顶。",
            platform::PlatformKind::Wayland => {
                "GNOME Wayland 禁止应用强制盖过全屏窗口。可按 Alt+Space → 总在最前，或用 PIGGY_BACKEND=x11 启动，通过 XWayland 实时切换置顶。"
            }
        };
        let mut styles = segmented_control();
        for (style, label) in [
            (ProgressBarStyle::Both, "进度条 + 时间"),
            (ProgressBarStyle::TimeOnly, "仅显示时间"),
            (ProgressBarStyle::BarOnly, "仅显示进度条"),
        ] {
            styles = styles.child(
                segment_button(label, label, self.view.progress_bar_style == style)
                    .text_size(px(10.5))
                    .whitespace_nowrap()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.apply_setting(
                            "progress_bar_style",
                            serde_json::json!(style),
                            window,
                            cx,
                        );
                    })),
            );
        }
        let click_outside = switch("setting-click-outside", self.view.click_outside).on_click(
            cx.listener(|this, _, window, cx| {
                this.apply_setting(
                    "clickOutsideCollapse",
                    Value::Bool(!this.view.click_outside),
                    window,
                    cx,
                );
            }),
        );
        let desktop_walk = switch("setting-desktop-walk", self.view.desktop_walk).on_click(
            cx.listener(|this, _, window, cx| {
                this.apply_setting(
                    "desktopWalk",
                    Value::Bool(!this.view.desktop_walk),
                    window,
                    cx,
                );
            }),
        );
        let nicknames = switch("setting-nicknames", self.device.show_names).on_click(cx.listener(
            |this, _, _, cx| {
                this.device.show_names = !this.device.show_names;
                this.save_device_preferences(cx);
            },
        ));
        let fullscreen = switch("setting-fullscreen", self.view.fullscreen).on_click(cx.listener(
            |this, _, window, cx| {
                this.apply_setting("fullscreen", Value::Bool(!this.view.fullscreen), window, cx);
            },
        ));
        let remember_window = mini_button("remember-window", "记住当前位置", false).on_click(
            cx.listener(|this, _, window, cx| {
                let origin = window.bounds().origin;
                this.apply_window_position(
                    f32::from(origin.x).round() as i32,
                    f32::from(origin.y).round() as i32,
                    window,
                    cx,
                );
            }),
        );

        content
            .child(Percent::Panel.control(&self.view, cx))
            .child(Percent::Bubble.control(&self.view, cx))
            .child(Percent::Pet.control(&self.view, cx))
            .child(setting_switch_block(
                "🖱️ 点击外部收起菜单",
                if desktop::panel_is_attached(cx) {
                    "点击桌宠和菜单以外的位置时收起"
                } else {
                    "面板失去焦点时回到首页"
                },
                click_outside,
            ))
            .child(setting_body_block(
                "⏳ 活动进度条样式",
                "旅游、打工、学习和番茄钟",
                styles,
            ))
            .child(setting_switch_block("📌 窗口置顶", pin_note, pin))
            .child(setting_switch_block("全屏", "切换窗口全屏", fullscreen))
            .child(setting_switch_block(
                "桌面散步",
                "允许桌面猪在屏幕上散步",
                desktop_walk,
            ))
            .child(setting_switch_block(
                "显示昵称",
                "联机时显示自己和访客的名字，只影响这台设备",
                nicknames,
            ))
            .child(setting_body_block(
                "窗口位置",
                format!(
                    "记录 ({}, {})；下次启动恢复",
                    self.view.window_x, self.view.window_y
                ),
                remember_window,
            ))
    }

    fn notification_settings(&mut self, content: PanelFrame, cx: &mut Context<Self>) -> PanelFrame {
        let quiet = switch("setting-quiet", self.view.quiet).on_click(cx.listener(
            |this, _, window, cx| {
                this.apply_quiet(!this.view.quiet, window, cx);
            },
        ));

        let notify_switch = switch("setting-notify", self.view.notify_enabled).on_click(
            cx.listener(|this, _, window, cx| {
                this.apply_notify_change(
                    PendingChange::NotifyEnabled(!this.view.notify_enabled),
                    window,
                    cx,
                );
            }),
        );

        let mut notify_quiet_control = div().flex().items_center().gap(px(3.));
        for mode in [
            notify::QuietMode::Off,
            notify::QuietMode::Night22To8,
            notify::QuietMode::Night23To7,
        ] {
            notify_quiet_control = notify_quiet_control.child(
                mini_button(
                    gpui::SharedString::from(format!("notify-quiet-{}", mode.key())),
                    mode.label(),
                    self.view.notify_quiet == mode.key(),
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_notify_change(
                        PendingChange::NotifyQuiet(mode.key().to_string()),
                        window,
                        cx,
                    );
                })),
            );
        }

        let (quiet_start_input, quiet_end_input) = self.ensure_quiet_inputs(cx);
        let quiet_custom = div()
            .flex()
            .flex_col()
            .gap(px(3.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(3.))
                    .child(
                        div()
                            .w(px(40.))
                            .text_size(px(10.))
                            .text_color(rgb(theme::TEXT_2))
                            .child("起始"),
                    )
                    .child(
                        mini_button("quiet-start-minus", "−", false)
                            .on_click(cx.listener(|this, _, _, cx| this.step_quiet_start(-30, cx))),
                    )
                    .child(div().w(px(64.)).child(quiet_start_input))
                    .child(
                        mini_button("quiet-start-plus", "+", false)
                            .on_click(cx.listener(|this, _, _, cx| this.step_quiet_start(30, cx))),
                    )
                    .on_scroll_wheel(cx.listener(|this, event: &gpui::ScrollWheelEvent, _, cx| {
                        let delta = f32::from(event.delta.pixel_delta(gpui::px(20.)).y);
                        if delta == 0.0 {
                            return;
                        }
                        this.step_quiet_start(if delta > 0.0 { 30 } else { -30 }, cx);
                        cx.stop_propagation();
                    })),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(3.))
                    .child(
                        div()
                            .w(px(40.))
                            .text_size(px(10.))
                            .text_color(rgb(theme::TEXT_2))
                            .child("结束"),
                    )
                    .child(
                        mini_button("quiet-end-minus", "−", false)
                            .on_click(cx.listener(|this, _, _, cx| this.step_quiet_end(-30, cx))),
                    )
                    .child(div().w(px(64.)).child(quiet_end_input))
                    .child(
                        mini_button("quiet-end-plus", "+", false)
                            .on_click(cx.listener(|this, _, _, cx| this.step_quiet_end(30, cx))),
                    )
                    .child(mini_button("quiet-custom-save", "保存", true).on_click(
                        cx.listener(|this, _, window, cx| this.apply_quiet_custom(window, cx)),
                    ))
                    .on_scroll_wheel(cx.listener(|this, event: &gpui::ScrollWheelEvent, _, cx| {
                        let delta = f32::from(event.delta.pixel_delta(gpui::px(20.)).y);
                        if delta == 0.0 {
                            return;
                        }
                        this.step_quiet_end(if delta > 0.0 { 30 } else { -30 }, cx);
                        cx.stop_propagation();
                    })),
            )
            .child(
                div()
                    .text_size(px(9.))
                    .text_color(rgb(theme::TEXT_2))
                    .child("输入 HH:MM；−/+ 或滚轮按 30 分钟步进"),
            );

        let mut notify_interval_control = div().flex().items_center().gap(px(3.));
        for seconds in [300u64, 900, 1800] {
            notify_interval_control = notify_interval_control.child(
                mini_button(
                    gpui::SharedString::from(format!("notify-interval-{seconds}")),
                    format!("{}分", seconds / 60),
                    self.view.notify_interval_secs == seconds,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_notify_change(PendingChange::NotifyInterval(seconds), window, cx);
                })),
            );
        }
        let mut bubble_frequency_control = div().flex().flex_wrap().gap(px(4.));
        for (key, label) in [
            ("frequent", "频繁"),
            ("normal", "适中"),
            ("occasional", "偶尔"),
            ("rare", "极少"),
        ] {
            bubble_frequency_control = bubble_frequency_control.child(
                mini_button(
                    gpui::SharedString::from(format!("bubble-frequency-{key}")),
                    label,
                    self.view.bubble_frequency == key,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_setting("bubbleFrequency", Value::from(key), window, cx);
                })),
            );
        }
        let silent = switch("idle-bubble-silent", self.view.idle_bubble_silent).on_click(
            cx.listener(|this, _, window, cx| {
                this.apply_setting(
                    "idleBubbleSilent",
                    Value::Bool(!this.view.idle_bubble_silent),
                    window,
                    cx,
                );
            }),
        );
        let mut activity_controls = div().flex().flex_wrap().gap(px(4.));
        for (key, label) in [
            ("study", "上课"),
            ("work", "打工"),
            ("travel", "外出"),
            ("sleep", "睡觉"),
        ] {
            let selected = self.view.bubble_quiet_activities[key]
                .as_bool()
                .unwrap_or(false);
            activity_controls = activity_controls.child(
                mini_button(
                    gpui::SharedString::from(format!("bubble-quiet-{key}")),
                    label,
                    selected,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    let mut activities = this
                        .view
                        .bubble_quiet_activities
                        .as_object()
                        .cloned()
                        .unwrap_or_default();
                    activities.insert(
                        key.into(),
                        Value::Bool(
                            !this.view.bubble_quiet_activities[key]
                                .as_bool()
                                .unwrap_or(false),
                        ),
                    );
                    this.apply_setting(
                        "bubbleQuietActivities",
                        Value::Object(activities),
                        window,
                        cx,
                    );
                })),
            );
        }

        content
            .child(setting_switch_block(
                "免打扰",
                "不主动弹气泡，手动操作仍有反馈",
                quiet,
            ))
            .child(setting_body_block(
                "主动冒泡频率",
                "频繁 1 分钟 · 适中 3 分钟 · 偶尔 8 分钟 · 极少 20 分钟",
                bubble_frequency_control,
            ))
            .child(setting_switch_block(
                "主动气泡静音",
                "只静音主动冒泡，手动互动照常",
                silent,
            ))
            .child(setting_body_block(
                "特定行为不冒泡",
                "上课、打工、外出或睡觉时跳过主动闲聊",
                activity_controls,
            ))
            .child(setting_notify_block(
                notify_switch,
                notify_quiet_control,
                quiet_custom,
                notify_interval_control,
            ))
            .children(
                [
                    (notify::EVENT_HUNGRY, "饥饿提醒", "饱食度低于 20% 时提醒"),
                    (notify::EVENT_UNHAPPY, "心情提醒", "心情低于 20% 时提醒"),
                    (
                        notify::EVENT_POMODORO_DONE,
                        "专注结束",
                        "完成一个番茄钟时提醒",
                    ),
                    (
                        notify::EVENT_POMODORO_REST_DONE,
                        "休息结束",
                        "番茄钟休息结束时提醒",
                    ),
                ]
                .map(|(event, label, note)| {
                    let enabled = self.notification_enabled(event);
                    setting_switch_block(
                        label,
                        note,
                        switch(event, enabled).on_click(cx.listener(move |this, _, window, cx| {
                            this.toggle_notification(event, window, cx)
                        })),
                    )
                }),
            )
    }
}

fn setting_switch_block(
    title: &'static str,
    note: impl Into<gpui::SharedString>,
    control: impl IntoElement,
) -> Div {
    let note: gpui::SharedString = note.into();
    div()
        .flex_none()
        .py(px(10.))
        .border_b(px(1.5))
        .border_color(rgb(theme::BORDER_LIGHT))
        .border_dashed()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .text_size(px(12.))
                                .font_weight(FontWeight(700.))
                                .text_color(rgb(theme::TEXT))
                                .child(emoji_label(title.into(), 12.)),
                        )
                        .child(
                            div()
                                .text_size(px(10.))
                                .line_height(px(14.))
                                .text_color(rgb(theme::TEXT_2))
                                .child(note),
                        ),
                )
                .child(control),
        )
}

fn setting_body_block(
    title: &'static str,
    note: impl Into<gpui::SharedString>,
    body: impl IntoElement,
) -> Div {
    let note: gpui::SharedString = note.into();
    div()
        .flex_none()
        .py(px(10.))
        .border_b(px(1.5))
        .border_color(rgb(theme::BORDER_LIGHT))
        .border_dashed()
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight(700.))
                        .text_color(rgb(theme::TEXT))
                        .child(emoji_label(title.into(), 12.)),
                )
                .child(
                    div()
                        .text_size(px(10.))
                        .line_height(px(14.))
                        .text_color(rgb(theme::TEXT_2))
                        .child(note),
                ),
        )
        .child(body)
}

fn setting_notify_block(
    enabled: impl IntoElement,
    quiet: impl IntoElement,
    custom: impl IntoElement,
    interval: impl IntoElement,
) -> Div {
    div()
        .py(px(6.))
        .border_b(px(1.5))
        .border_color(rgb(theme::BORDER_LIGHT))
        .border_dashed()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight(700.))
                        .text_color(rgb(theme::TEXT))
                        .child("系统通知"),
                )
                .child(enabled),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .mt(px(4.))
                .child(
                    div()
                        .w(px(44.))
                        .text_size(px(10.))
                        .text_color(rgb(theme::TEXT_2))
                        .child("免打扰"),
                )
                .child(quiet),
        )
        .child(div().mt(px(4.)).child(custom))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .mt(px(4.))
                .child(
                    div()
                        .w(px(44.))
                        .text_size(px(10.))
                        .text_color(rgb(theme::TEXT_2))
                        .child("间隔"),
                )
                .child(interval),
        )
}

fn format_cloud_time(ms: i64) -> String {
    use chrono::{Local, TimeZone};
    Local
        .timestamp_millis_opt(ms)
        .single()
        .map(|dt| dt.format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_else(|| "刚刚".to_string())
}

mod system;
#[cfg(test)]
mod tests;
