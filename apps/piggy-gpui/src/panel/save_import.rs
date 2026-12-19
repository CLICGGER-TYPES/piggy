use crate::*;
use piggy_core::save::transfer::{self, ImportedPack};

pub(crate) async fn prompt_for_import_path(
    cx: &mut gpui::AsyncApp,
    env_var: &'static str,
    prompt: &'static str,
) -> (Result<Option<PathBuf>, String>, bool) {
    if let Some(path) = std::env::var_os(env_var) {
        return (Ok(Some(PathBuf::from(path))), false);
    }

    #[cfg(target_os = "linux")]
    let _ = cx.update(|cx| {
        if desktop::panel_is_attached(cx) {
            desktop::hide_panel(cx);
        }
    });

    let receiver = match cx.update(|cx| {
        cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(prompt.into()),
        })
    }) {
        Ok(receiver) => receiver,
        Err(error) => return (Err(format!("打开文件选择器失败：{error}")), true),
    };
    let result = match receiver.await {
        Ok(Ok(Some(paths))) => Ok(paths.into_iter().next()),
        Ok(Ok(None)) => Ok(None),
        Ok(Err(error)) => Err(format!("打开文件选择器失败：{error}")),
        Err(error) => Err(format!("文件选择器已断开：{error}")),
    };
    // The Windows picker may return after its owner HWND was remapped. Keep
    // the existing deferred reopen on every real dialog path, even where the
    // panel was not hidden before opening the picker.
    (result, true)
}

pub(crate) fn finish_file_picker(
    panel: &mut PiggyPanel,
    restore: bool,
    cx: &mut Context<PiggyPanel>,
) {
    panel.importing = false;
    cx.notify();
    if restore {
        cx.defer(desktop::reopen_after_import);
    }
}

impl PiggyPanel {
    pub(crate) fn import_save_pack(&mut self, cx: &mut Context<Self>) {
        if self.importing {
            return;
        }
        if self.store.is_none() {
            self.notice = Some("当前存档只读，无法导入".into());
            cx.notify();
            return;
        }
        self.importing = true;
        cx.spawn(async move |this, cx| {
            let test_path = std::env::var_os("PIGGY_SAVE_IMPORT_PATH").is_some();
            let (path, restore) =
                prompt_for_import_path(cx, "PIGGY_SAVE_IMPORT_PATH", "导入存档（JSON 或 ZIP）")
                    .await;
            let result = match path {
                Ok(Some(path)) => cx
                    .background_executor()
                    .spawn(
                        async move { transfer::read_import(&path).map(Some).map_err(|e| e.zh()) },
                    )
                    .await,
                Ok(None) => Ok(None),
                Err(err) => Err(err),
            };
            let _ = this.update(cx, |panel, cx| {
                panel.importing = false;
                match result {
                    Ok(Some((pack, save))) => match panel.commit_import(pack, save) {
                        Ok(()) => {
                            panel.persist_fish_undo();
                            panel.sync_work_events();
                            panel.start_travel_timer(cx);
                            panel.start_study_timer(cx);
                            panel.start_work_timer(cx);
                            panel.start_interest_timer(cx);
                            panel.start_auto_fish_timer(cx);
                            panel.ensure_pomodoro_state(cx);
                        }
                        Err(err) => panel.notice = Some(format!("导入失败：{err}")),
                    },
                    Err(err) => panel.notice = Some(format!("导入失败：{err}")),
                    Ok(None) => {}
                }
                finish_file_picker(panel, restore || test_path, cx);
            });
        })
        .detach();
    }

    fn commit_import(&mut self, pack: ImportedPack, save: NativeSave) -> Result<(), String> {
        let native = self.store.as_ref().ok_or("当前存档只读")?.native_path();
        let root = native.parent().ok_or("找不到存档目录")?;
        let view = PanelView::from_native(&save);
        transfer::apply_pack(root, &pack, now_ms()).map_err(|e| e.zh())?;
        self.replace_resident(save, view);
        Ok(())
    }

    fn replace_resident(&mut self, save: NativeSave, view: PanelView) {
        let others = save.legacy_opaque["ownerDocument"]["otherPigs"]
            .as_array()
            .map_or(0, Vec::len);
        self.save = Some(save);
        if self.online.client.is_none() && self.online.name_seed == self.view.name {
            self.online.name_seed.clone_from(&view.name);
            self.online.name_input = None;
        }
        self.view = view;
        self.wardrobe_shop_results.clear();
        self.retry_save = None;
        self.fish_sale_undo.clear();
        self.fish_selected.clear();
        self.fish_sell_confirm = None;
        self.selected_fish = None;
        self.farm_ui = Default::default();
        self.mine_ui = Default::default();
        self.fishing_gear = None;
        self.fishing_basket_back = None;
        self.reset_dev_resident_views();
        self.route = if self.view.needs_name() {
            Route::Onboarding
        } else {
            Route::Home
        };
        self.settings_section = None;
        self.home_page = 0;
        self.pager = Default::default();
        self.panel_location = None;
        self.measured_height = None;
        self.talk = Default::default();
        self.toast = None;
        self.switch_ask = None;
        self.onboarding_input = None;
        self.pomodoro_custom = None;
        self.card_edit = None;
        self.owner_edit = None;
        self.birthday_edit = None;
        self.bag_diary_index = None;
        self.bag_souvenir = None;
        self.bag_confirm = None;
        self.dex_detail = None;
        self.dex_browser = Default::default();
        self.cloud_dir_input = None;
        self.proxy_input = None;
        self.quiet_start_input = None;
        self.quiet_end_input = None;
        (self.quiet_start_min, self.quiet_end_min) = notify::quiet_bounds(&self.view.notify_quiet);
        self.status_notify_prev = None;
        self.travel_generation = self.travel_generation.wrapping_add(1);
        self.study_generation = self.study_generation.wrapping_add(1);
        self.work_generation = self.work_generation.wrapping_add(1);
        self.interest_generation = self.interest_generation.wrapping_add(1);
        self.auto_fish_generation = self.auto_fish_generation.wrapping_add(1);
        self.notice = Some(if others > 0 {
            format!("已导入第一只小猪，另 {others} 只保留在存档中")
        } else {
            "存档导入成功".into()
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use piggy_core::extension_ipc::Snapshot;
    use serde_json::json;

    #[test]
    fn replacement_switches_box_and_resident_without_old_timers_or_undo() {
        let temp = tempfile::tempdir().unwrap();
        let store = SaveStore::new(temp.path());
        let mut panel = PiggyPanel::new();
        panel.store = Some(store.clone());
        let src = temp.path().join("piggy-backup.json");
        let previous = store.create_first_run(0).unwrap();
        panel.view = PanelView::from_native(&previous);
        panel.save = Some(previous.clone());
        panel.box_pokes = 2;
        panel.fish_selected.push(10);
        panel.bag_diary_index = Some(9);
        panel.fish_sale_undo.push(FishSaleUndo {
            snapshot: previous,
            at: 0,
            count: 2,
            coins: 123,
        });
        let now = now_ms();
        for hatched in [true, false, true] {
            let generation = panel.pomodoro.generation;
            let input = json!({"version":15,"name":"🍋🐷","hatched":hatched,"stage":if hatched{"young"}else{"box"},
                "skin":"custom-missing","form":"removed","avatarKind":"image","avatarValue":"../ghost.png",
                "panelScale":0,"sceneScale":1e100,"bubbleScale":-8,"stats":null,"health":800,
                "coins":987.5,"xp":488.0,"worn":[null,{},42,"obsolete"],
                "extensions":{"old":true},"pomodoro":if hatched{json!({"startedAt":now,"minutes":25})}else{Value::Null}
            });
            std::fs::write(&src, input.to_string()).unwrap();
            let (pack, save) = transfer::read_import(&src).unwrap();
            panel.commit_import(pack, save).unwrap();
            assert_eq!(panel.save, store.read_native().unwrap());
            assert_eq!(panel.view.hatched, hatched);
            assert_eq!(panel.route, Route::Home);
            assert!(panel.fish_selected.is_empty() && panel.fish_sale_undo.is_empty());
            assert!(panel.bag_diary_index.is_none() && panel.avatar_path().is_none());
            assert_eq!(panel.box_pokes, 0);
            assert_ne!(panel.pomodoro.generation, generation);
            assert_eq!(panel.pomodoro.active, hatched);
            assert_eq!(panel.view.coins, 987);
            assert_eq!(panel.view.health, 5);
            assert_eq!(
                (
                    panel.view.panel_scale,
                    panel.view.scene_scale,
                    panel.view.bubble_scale
                ),
                (70, 250, 70)
            );
            assert!(!panel.view.extension_enabled("old"));
            assert_eq!(Snapshot::from(&panel).name, "🍋🐷");
            assert_eq!(Snapshot::from(&panel).skin, "custom-missing");
            assert!(f32::from(panel.panel_size().width) > 0.);
        }
    }

    #[test]
    fn activity_import_uses_bounded_clocks_and_valid_keys() {
        let now = now_ms();
        for (kind, key) in [
            ("travel", TRIPS[0].key),
            ("work", "bricks"),
            ("study", "chinese"),
            ("interest", "photography"),
            ("fishing", "gone"),
        ] {
            let input = json!({"version":14,"name":"⏰","hatched":true,"activity":{"kind":kind,"key":key,"startedAt":now as f64-500.5,"endsAt":now as f64+4999.5}});
            let save = piggy_core::save::import_legacy(input.to_string().as_bytes()).unwrap();
            let view = PanelView::from_native(&save);
            let progress =
                desktop_visuals::activity_progress(&view, &PomodoroState::default(), now);
            assert_eq!(progress.is_some(), kind != "fishing", "{kind}");
            if let Some(p) = progress {
                assert!((0.0..=1.).contains(&p.fraction));
            }
        }
        let mut save = NativeSave::empty();
        for field in [
            "pomodoroWorkRemainingSecs",
            "pomodoroRestRemainingSecs",
            "pomodoroWorkEndsAtMs",
            "pomodoroRestEndsAtMs",
        ] {
            save.pig = json!({field:if field.ends_with("Secs"){u64::MAX}else{i64::MAX as u64}});
            let timer = pomodoro_from_save(Some(&save), now);
            let end = timer.ends_at_ms.or(timer.break_ends_at_ms).unwrap();
            assert!(end > now && end - now <= 86_400_000);
        }
    }

    #[test]
    fn failed_import_does_not_mutate_the_panel() {
        let mut panel = PiggyPanel::new();
        let old = panel.view.name.clone();
        panel.importing = true;
        assert!(!panel.dismiss_on_outside());
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("state.json");
        std::fs::write(&file, br#"{"version":15,"name":"new","xp":2}"#).unwrap();
        let (pack, save) = transfer::read_import(&file).unwrap();
        panel.store = None;
        assert!(panel.commit_import(pack, save).is_err());
        assert_eq!(panel.view.name, old);
    }
}
