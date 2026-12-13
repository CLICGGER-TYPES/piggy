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
            Self::Notifications => "免打扰时段、提醒间隔，饥饿、心情和番茄钟提醒",
            Self::SaveSync => "导入或导出存档包，设置本地云存档和同步目录",
            Self::SystemNet => "本机工作事件、开机自启、代理、时间倍率与离线照顾",
            Self::Updates => "查看当前版本，检查和下载更新",
        }
    }

    fn tile(self) -> (&'static str, &'static str, &'static str, TileColor) {
        match self {
            Self::SoundMotion => ("sound", "🔊", "声音动效", TileColor::Pink),
            Self::Appearance => ("appearance", "🖥️", "外观窗口", TileColor::Blue),
            Self::Notifications => ("notifications", "🔔", "通知勿扰", TileColor::Yellow),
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
                        "说话时播放动森风逐字配音",
                        voice,
                    )),
            )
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

        content
            .child(setting_switch_block(
                "免打扰",
                "不主动弹气泡，手动操作仍有反馈",
                quiet,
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

    fn save_settings(&mut self, content: PanelFrame, cx: &mut Context<Self>) -> PanelFrame {
        let cloud_switch = switch("setting-cloud-save", self.view.cloud_save).on_click(
            cx.listener(|this, _, window, cx| {
                this.apply_setting("cloudSave", Value::Bool(!this.view.cloud_save), window, cx);
            }),
        );
        let cloud_sync = mini_button("cloud-sync", "立即同步", true)
            .on_click(cx.listener(|this, _, window, cx| this.sync_cloud_save(window, cx)));
        let cloud_note = if self.view.cloud_last_sync > 0 {
            format!(
                "最近同步：{} · 本地目录",
                format_cloud_time(self.view.cloud_last_sync)
            )
        } else {
            "尚未同步；本地目录副本，不接外部云服务".to_string()
        };

        let backup_count = self
            .store
            .as_ref()
            .and_then(|store| store.backup_files().ok())
            .map(|files| files.len())
            .unwrap_or(0);
        let save_info = match &self.store {
            Some(store) => {
                let path = store.native_path();
                let size = std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
                let schema = self
                    .save
                    .as_ref()
                    .map(|save| save.schema_version)
                    .unwrap_or(0);
                format!(
                    "{} · schema v{} · {:.1} KB · {} 份备份",
                    path.display(),
                    schema,
                    size as f64 / 1024.,
                    backup_count
                )
            }
            None => "没有找到可写入的存档目录".to_string(),
        };
        let clean_backups = mini_button("prune-backups", "清理旧备份", false).on_click(
            cx.listener(|this, _, window, cx| {
                let result = match &this.store {
                    Some(store) => store.prune_backups(10).map_err(|error| error.to_string()),
                    None => Err("没有可清理的存档目录".to_string()),
                };
                this.notice = Some(match result {
                    Ok(removed) => format!("清理了 {removed} 份旧备份，保留最近 10 份"),
                    Err(error) => format!("清理失败：{error}"),
                });
                this.resize_panel(window, cx);
                cx.notify();
            }),
        );

        let export_diagnostics = mini_button("export-diagnostics", "导出诊断", false).on_click(
            cx.listener(move |this, _, window, cx| {
                let result = match save_root() {
                    Some(root) => write_diagnostics(
                        &root,
                        this.save.as_ref(),
                        backup_count,
                        this.update_status.as_deref(),
                    )
                    .map(|path| format!("诊断已导出：{}", path.display()))
                    .map_err(|error| error.to_string()),
                    None => Err("没有可写入的存档目录".to_string()),
                };
                this.notice = Some(match result {
                    Ok(message) => message,
                    Err(error) => format!("导出失败：{error}"),
                });
                this.resize_panel(window, cx);
                cx.notify();
            }),
        );
        let archive_actions = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(clean_backups)
            .child(export_diagnostics);

        let dir = self
            .cloud_dir_input
            .get_or_insert_with(|| {
                cx.new(|cx| {
                    TextField::new(
                        self.view.cloud_dir.clone(),
                        "默认使用存档下的 cloud-save",
                        None,
                        cx,
                    )
                })
            })
            .clone();
        let directory = div()
            .flex()
            .gap(px(6.))
            .items_center()
            .child(div().flex_1().min_w_0().child(dir.clone()))
            .child(
                mini_button("cloud-dir-save", "保存", false).on_click(cx.listener(
                    move |this, _, window, cx| {
                        let path = dir.read(cx).content().trim().to_owned();
                        this.apply_setting("cloudDir", path.into(), window, cx);
                    },
                )),
            );
        content
            .child(setting_body_block(
                "存档包",
                "导出/导入完整存档 ZIP；导入失败不覆盖当前存档",
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        mini_button("export-save-pack", "导出 ZIP", false)
                            .on_click(cx.listener(|this, _, _, cx| this.export_save_pack(cx))),
                    )
                    .child(
                        mini_button("import-save-pack", "导入 ZIP", true)
                            .on_click(cx.listener(|this, _, _, cx| this.import_save_pack(cx))),
                    ),
            ))
            .child(setting_body_block(
                "云存档（本地目录）",
                cloud_note,
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(cloud_switch)
                    .child(cloud_sync),
            ))
            .child(setting_body_block(
                "同步目录",
                "填写本机目录，留空使用默认位置",
                directory,
            ))
            .child(setting_body_block("存档", save_info, archive_actions).border_b(px(0.)))
    }

    fn system_settings(&mut self, content: PanelFrame, cx: &mut Context<Self>) -> PanelFrame {
        let mut time_control = segmented_control();
        for scale in [1u8, 12, 30, 60] {
            time_control = time_control.child(
                segment_button(
                    gpui::SharedString::from(format!("scale-{scale}")),
                    format!("{scale}×"),
                    self.view.time_scale == scale,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_time_scale(scale, window, cx);
                })),
            );
        }

        let offline = switch("setting-offline-feed", self.view.offline_feed).on_click(cx.listener(
            |this, _, window, cx| {
                this.apply_offline_feed(!this.view.offline_feed, window, cx);
            },
        ));

        if self.proxy_input.is_none() {
            let seed = self.view.proxy.clone();
            self.proxy_input =
                Some(cx.new(|cx| TextField::new(seed, "http://主机:端口", Some(200), cx)));
        }
        let proxy_input = self.proxy_input.clone().expect("proxy input");
        let proxy_save_input = proxy_input.clone();
        let proxy_control = div()
            .flex()
            .flex_col()
            .gap(px(5.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .child(
                        mini_button("proxy-direct", "直连", self.view.proxy.is_empty()).on_click(
                            cx.listener(|this, _, window, cx| {
                                this.apply_setting("proxy", Value::from(""), window, cx);
                            }),
                        ),
                    )
                    .child(
                        mini_button(
                            "proxy-local",
                            "本机 7890",
                            self.view.proxy == "http://127.0.0.1:7890",
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.apply_setting(
                                "proxy",
                                Value::from("http://127.0.0.1:7890"),
                                window,
                                cx,
                            );
                        })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .child(div().flex_1().min_w_0().child(proxy_input))
                    .child(
                        mini_button("proxy-save", "保存", true).on_click(cx.listener(
                            move |this, _, window, cx| {
                                let value = proxy_save_input.read(cx).content().trim().to_string();
                                this.apply_setting("proxy", Value::from(value), window, cx);
                            },
                        )),
                    ),
            );
        let mut fish_cap_control = segmented_control();
        for cap in [20usize, 50, 100, 200] {
            fish_cap_control = fish_cap_control.child(
                segment_button(
                    gpui::SharedString::from(format!("fish-cap-{cap}")),
                    format!("{cap} 条"),
                    self.view.fish_bag_cap == cap,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_fish_bag_cap(cap, window, cx);
                })),
            );
        }

        let events = switch("setting-work-events", self.view.work_events_on).on_click(cx.listener(
            |this, _, window, cx| {
                this.apply_setting(
                    "work_events_on",
                    Value::Bool(!this.view.work_events_on),
                    window,
                    cx,
                );
                this.sync_work_events();
            },
        ));
        let autostart_switch = switch("setting-autostart", self.autostart_enabled).on_click(
            cx.listener(|this, _, window, cx| {
                this.apply_autostart(!this.autostart_enabled, window, cx);
            }),
        );

        content
            .child(setting_switch_block(
                "本机工作事件接口 (dsh / agy / opencode)",
                self.work_events.status(),
                events,
            ))
            .child(setting_switch_block(
                "开机自启",
                "随桌面登录自动启动；可随时关闭",
                autostart_switch,
            ))
            .when(self.view.extension_enabled("fishing"), |content| {
                content.child(
                    setting_body_block("鱼篓容量", "鱼篓最多能放多少条", fish_cap_control)
                        .py(px(7.)),
                )
            })
            .child(setting_body_block(
                "代理",
                "更新/下载使用的 HTTPS 代理",
                proxy_control,
            ))
            .child(setting_body_block("时间倍率", "小猪时间流速", time_control).py(px(7.)))
            .child(setting_switch_block(
                "离线自动照顾",
                "关闭后不自动喂食/洗澡",
                offline,
            ))
            .child(setting_switch_block(
                "扩展",
                "已安装的玩法和本地扩展",
                mini_button("settings-extensions", "管理", false).on_click(cx.listener(
                    |this, _, window, cx| {
                        this.clear_extension_selection();
                        this.extensions_from_settings = true;
                        this.route = Route::App(AppKey::Extensions);
                        this.resize_panel(window, cx);
                        cx.notify();
                    },
                )),
            ))
    }

    fn update_settings(&mut self, content: PanelFrame, cx: &mut Context<Self>) -> PanelFrame {
        if self.update_status.is_none() {
            self.start_update_check(cx);
        }
        let update_status = if self.dev.fake_update && !self.dev.update_read {
            "🔴 发现新版 v9.9.9（调试）".to_string()
        } else {
            self.update_status.clone().unwrap_or_default()
        };
        let check_update = mini_button("check-update", "重新检查", true).on_click(cx.listener(
            |this, _, _, cx| {
                this.start_update_check(cx);
            },
        ));
        let download = self.update_manifest.clone().filter(|manifest| {
            manifest.url.is_some()
                && manifest.sha256.is_some()
                && manifest.size.is_some()
                && manifest.signature.is_some()
        });
        let installed = self.update_installed.clone();
        let retry_active = self.retry_state.is_some();
        let retry_update = self.update_error.is_some()
            && self.update_manifest.is_some()
            && self.update_installed.is_none();
        let downloading = self.update_progress.is_some();
        let mut update_actions = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.))
            .child(check_update);
        if downloading {
            update_actions = update_actions.child(
                mini_button("cancel-update-download", "取消", false)
                    .on_click(cx.listener(|this, _, _, cx| this.cancel_update_download(cx))),
            );
        } else if retry_update {
            let manifest = self.update_manifest.clone().expect("retry manifest");
            update_actions = update_actions.child(
                mini_button("retry-update-install", "重新下载安装", true).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.start_update_download(manifest.clone(), cx);
                    },
                )),
            );
        } else if retry_active {
            update_actions = update_actions.child(
                mini_button("cancel-update-retry", "取消自动重试", false).on_click(
                    cx.listener(|this, _, window, cx| this.cancel_rollback_retry(window, cx)),
                ),
            );
        }
        if !downloading && let Some(installed) = installed {
            update_actions = update_actions.child(
                mini_button("restart-update", "重启并更新", true)
                    .on_click(cx.listener(|this, _, _, cx| this.restart_for_update(cx))),
            );
            let _ = installed;
        } else if !downloading
            && !retry_update
            && let Some(manifest) = download
        {
            update_actions =
                update_actions.child(mini_button("download-update", "下载更新", false).on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.start_update_download(manifest.clone(), cx);
                    }),
                ));
        }

        let (url, label) = self.update_sources.fallback(self.update_manifest.as_ref());
        let copy_url = url.clone();
        let content_width = theme::PANEL_WIDTH - 2. * theme::CONTENT_PAD_X - 4.;
        let mut links = div()
            .w(px(content_width))
            .flex()
            .flex_col()
            .gap(px(7.))
            .mt(px(8.))
            .child(
                mini_button("open-releases", "🌐 打开 GitHub Releases", false)
                    .h(px(31.))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open_download_link(piggy_core::update::RELEASES, cx)
                    })),
            )
            .child(
                mini_button("open-pan", "☁️ 国内网盘备用下载（夸克网盘等）", true)
                    .h(px(31.))
                    .on_click(cx.listener(move |this, _, _, cx| this.open_download_link(&url, cx))),
            )
            .child(
                div()
                    .text_size(px(10.5))
                    .text_color(rgb(theme::TEXT_2))
                    .child(label),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .text_size(px(10.))
                            .line_height(px(14.))
                            .text_color(rgb(theme::TEXT_BODY))
                            .child(copy_url.replace('/', "/\u{200b}")),
                    )
                    .child(mini_button("copy-pan", "复制", false).on_click(cx.listener(
                        move |this, _, _, cx| {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                copy_url.clone(),
                            ));
                            this.notice = Some("备用链接已复制".into());
                            cx.notify();
                        },
                    ))),
            )
            .child(
                div()
                    .flex()
                    .justify_between()
                    .gap(px(5.))
                    .child(
                        mini_button(
                            "update-mirrors",
                            if self.source_editor.is_some() {
                                "收起配置"
                            } else {
                                "配置镜像与网盘"
                            },
                            false,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            if this.source_editor.take().is_none() {
                                this.source_editor = Some((
                                    cx.new(|cx| {
                                        TextField::new(
                                            this.update_sources.mirrors.join(", "),
                                            "镜像目录或 latest.json 网址",
                                            Some(2048),
                                            cx,
                                        )
                                    }),
                                    cx.new(|cx| {
                                        TextField::new(
                                            this.update_sources.pan_url.clone(),
                                            "夸克分享链接或备用下载页",
                                            Some(1024),
                                            cx,
                                        )
                                    }),
                                ));
                            }
                            cx.notify();
                        })),
                    )
                    .child(
                        mini_button("update-proxy", "网络代理", false).on_click(cx.listener(
                            |this, _, window, cx| {
                                this.settings_section = Some(SettingsSection::SystemNet);
                                this.reset_scroll();
                                this.resize_panel(window, cx);
                                cx.notify();
                            },
                        )),
                    ),
            );
        if let Some((mirror, pan)) = self.source_editor.clone() {
            // Give the nested GPUI text view a definite width on its first
            // layout, even while the panel is measuring its intrinsic height.
            let field = |label: &'static str, input: Entity<TextField>| {
                div()
                    .flex()
                    .w(px(content_width))
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(theme::TEXT_BODY))
                            .child(label),
                    )
                    .child(div().flex().w(px(content_width - 32.)).child(input))
            };
            links = links
                .child(
                    div()
                        .text_size(px(10.))
                        .child("多个镜像用逗号分隔，代理模板可用 {url}"),
                )
                .child(field("镜像", mirror))
                .child(field("网盘", pan))
                .child(
                    mini_button("save-mirrors", "保存并重新检查", true)
                        .on_click(cx.listener(|this, _, _, cx| this.save_update_sources(cx))),
                );
        }
        content
            .child(setting_body_block(
                "更新来源",
                format!("当前 v{} · {update_status}", piggy_core::VERSION),
                update_actions,
            ))
            .child(setting_body_block(
                "备用下载",
                "自动更新会依次尝试可用镜像。网盘需手动下载。",
                links,
            ))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absent_preferences_default_and_explicit_mutes_survive_round_trip() {
        let mut old = serde_json::to_value(NativeSave::empty()).unwrap();
        for key in ["sfx_on", "voice_on", "progress_bar_style"] {
            old.as_object_mut().unwrap().remove(key);
        }
        let mut save: NativeSave = serde_json::from_value(old).unwrap();
        let view = PanelView::from_native(&save);
        assert!(view.click_outside && view.sound_on && view.sfx_on && view.voice_on);
        assert_eq!(view.progress_bar_style, ProgressBarStyle::Both);
        assert_eq!(
            [
                view.volume,
                view.anim_intensity,
                view.panel_scale,
                view.bubble_scale,
                view.scene_scale
            ],
            [70, 100, 100, 100, 100]
        );
        save.pig["soundOn"] = false.into();
        save.pig["clickOutsideCollapse"] = false.into();
        save.sfx_on = false;
        for (style, wire) in [
            (ProgressBarStyle::Both, "both"),
            (ProgressBarStyle::TimeOnly, "time_only"),
            (ProgressBarStyle::BarOnly, "bar_only"),
        ] {
            save.progress_bar_style = style;
            let json = serde_json::to_value(&save).unwrap();
            assert_eq!(json["progress_bar_style"], wire);
            let view = PanelView::from_native(&serde_json::from_value(json).unwrap());
            assert_eq!(view.progress_bar_style, style);
            assert!(!view.click_outside && !view.sound_on && !view.sfx_on && view.voice_on);
        }
    }

    #[test]
    fn imported_percentages_clamp_before_narrowing_and_zoom_both_axes() {
        let mut save = NativeSave::empty();
        let mut panel = PiggyPanel::new();
        for (value, expected) in [
            (-1, [0, 0, 70, 70, 50]),
            (185, [100, 150, 185, 185, 185]),
            (999, [100, 150, 220, 220, 250]),
        ] {
            for key in [
                "volume",
                "animIntensity",
                "panelScale",
                "bubbleScale",
                "sceneScale",
            ] {
                save.pig[key] = value.into();
            }
            panel.view = PanelView::from_native(&save);
            let v = &panel.view;
            assert_eq!(
                [
                    v.volume,
                    v.anim_intensity,
                    v.panel_scale,
                    v.bubble_scale,
                    v.scene_scale
                ],
                expected
            );
            let scale = f32::from(v.panel_scale) / 100.;
            assert_eq!(
                panel.panel_size(),
                size(
                    px((theme::PANEL_WIDTH * scale).ceil()),
                    px((panel.height_for() * scale).ceil())
                )
            );
        }
    }
}
