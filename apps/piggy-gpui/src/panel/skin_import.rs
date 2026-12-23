use crate::*;
use piggy_core::wardrobe::{MAX_WARDROBE_ZIP_BYTES, import_wardrobe_zip};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

impl PiggyPanel {
    pub(crate) fn pick_skin_zip(&mut self, cx: &mut Context<Self>) {
        if self.importing {
            return;
        }
        self.importing = true;
        cx.spawn(async move |this, cx| {
            let (result, restore) = super::save_import::prompt_for_import_path(
                cx,
                "PIGGY_SKIN_TEST_PATH",
                "选择皮肤或穿搭包 ZIP",
            )
            .await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(Some(path)) => this.apply_skin_zip(&path, cx),
                    Ok(None) => {}
                    Err(error) => this.notice = Some(format!("皮肤选择器失败：{error}")),
                }
                super::save_import::finish_file_picker(this, restore, cx);
            });
        })
        .detach();
    }

    fn apply_skin_zip(&mut self, input: &Path, cx: &mut Context<Self>) {
        let bytes = match std::fs::File::open(input) {
            Ok(file) => {
                let mut bytes = Vec::new();
                if let Err(error) = file
                    .take((MAX_WARDROBE_ZIP_BYTES + 1) as u64)
                    .read_to_end(&mut bytes)
                {
                    self.notice = Some(format!("导入失败：读不到 ZIP（{error}）"));
                    cx.notify();
                    return;
                }
                if bytes.len() > MAX_WARDROBE_ZIP_BYTES {
                    self.notice = Some("导入失败：ZIP 超过 8 MB".to_string());
                    cx.notify();
                    return;
                }
                bytes
            }
            Err(error) => {
                self.notice = Some(format!("导入失败：读不到 ZIP（{error}）"));
                cx.notify();
                return;
            }
        };
        let Some(root) = save_root() else {
            self.notice = Some("导入失败：没有可写入的存档目录".to_string());
            cx.notify();
            return;
        };
        match import_wardrobe_zip(&root, &bytes) {
            Ok(None) => {}
            Ok(Some(count)) => {
                self.notice = Some(format!("已导入 {count} 件穿搭，重启后可用"));
                cx.notify();
                return;
            }
            Err(error) => {
                self.notice = Some(format!("导入失败：{error}"));
                cx.notify();
                return;
            }
        }
        let imported = match piggy_core::skins::validate_package(&bytes) {
            Ok(imported) => imported,
            Err(error) => {
                self.notice = Some(format!("导入失败：{}", error.zh()));
                cx.notify();
                return;
            }
        };
        let skin_dir = root.join("skins").join(&imported.skin.key);
        if skin_dir.exists() {
            let _ = std::fs::remove_dir_all(&skin_dir);
        }
        if let Err(error) = std::fs::create_dir_all(&skin_dir) {
            self.notice = Some(format!("导入失败：建目录失败（{error}）"));
            cx.notify();
            return;
        }
        for (scene, bytes) in &imported.files {
            let path = skin_dir.join(format!("{scene}.png"));
            match std::fs::File::create(&path) {
                Ok(mut file) => {
                    if let Err(error) = file.write_all(bytes) {
                        let _ = std::fs::remove_dir_all(&skin_dir);
                        self.notice = Some(format!("导入失败：写图失败（{error}）"));
                        cx.notify();
                        return;
                    }
                }
                Err(error) => {
                    let _ = std::fs::remove_dir_all(&skin_dir);
                    self.notice = Some(format!("导入失败：建图失败（{error}）"));
                    cx.notify();
                    return;
                }
            }
        }
        let Some(mut candidate) = self.save.clone() else {
            let _ = std::fs::remove_dir_all(&skin_dir);
            self.notice = Some("导入失败：没有可写入的存档".to_string());
            cx.notify();
            return;
        };
        let label = imported.skin.label.clone();
        let view = match register_imported_skin(&mut candidate, &imported.skin, now_ms()) {
            Ok(view) => view,
            Err(error) => {
                let _ = std::fs::remove_dir_all(&skin_dir);
                self.notice = Some(format!("导入失败：{error}"));
                cx.notify();
                return;
            }
        };
        let result = self.save_change(candidate, PendingChange::View(view));
        self.notice = Some(match result {
            Ok(_) => format!("皮肤导入成功 🎨 已换上 {label}"),
            Err(error) => format!("皮肤导入保存失败，可点重试：{error}"),
        });
        cx.notify();
    }

    pub(crate) fn custom_skin_art_path(key: &str) -> Option<PathBuf> {
        crate::desktop_pet::custom_skin_path(key)
    }
}

pub(crate) fn register_imported_skin(
    save: &mut NativeSave,
    skin: &piggy_core::skins::CustomSkin,
    now_ms: i64,
) -> Result<PanelView, String> {
    let Some(pig) = save.pig.as_object_mut() else {
        return Err("存档格式不对".to_string());
    };
    let mut list = pig
        .get("customSkins")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let value = piggy_core::skins::to_value(skin);
    if let Some(slot) = list
        .iter_mut()
        .find(|entry| entry.get("key").and_then(Value::as_str) == Some(&skin.key))
    {
        if let (Some(existing), Some(updated)) = (slot.as_object_mut(), value.as_object()) {
            for (key, value) in updated {
                existing.insert(key.clone(), value.clone());
            }
        } else {
            *slot = value;
        }
    } else {
        list.push(value);
    }
    pig.insert("customSkins".into(), Value::Array(list));
    crate::set_skin_in_save(save, &skin.key);
    piggy_core::life::record_dex_once(save, "skins", &skin.key, now_ms);
    Ok(PanelView::from_native(save))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn importing_the_same_custom_skin_keeps_one_entry_and_one_acquisition() {
        let mut save = NativeSave::empty();
        save.pig["wardrobe"] = serde_json::json!({
            "active": true, "equipped": { "Base": "mint" }, "future": 7
        });
        save.pig["customSkins"] = serde_json::json!([{
            "key": "custom-rain",
            "label": "旧名称",
            "legacyTag": "keep"
        }]);
        save.pig["skin"] = serde_json::json!("default");
        save.owner["dex"]["skins"]["custom-rain"] = serde_json::json!({
            "firstAt": 123,
            "count": 8,
            "unlocked": true,
            "future": {"keep": true}
        });
        let skin = piggy_core::skins::CustomSkin {
            key: "custom-rain".into(),
            label: "雨天".into(),
            author: "主人".into(),
            description: "晴天后的雨".into(),
            emoji: "🌧️".into(),
            scenes: vec!["idle".into()],
        };

        let first = register_imported_skin(&mut save, &skin, 456).unwrap();
        let second = register_imported_skin(&mut save, &skin, 789).unwrap();

        assert!(!first.wardrobe.active);
        assert_eq!(save.pig["wardrobe"]["active"], false);
        assert_eq!(save.pig["wardrobe"]["equipped"]["Base"], "mint");
        assert_eq!(save.pig["wardrobe"]["future"], 7);
        assert_eq!(first.custom_skins.len(), 1);
        assert_eq!(second.custom_skins.len(), 1);
        assert_eq!(second.current_skin, "custom-rain");
        assert_eq!(save.pig["customSkins"][0]["legacyTag"], "keep");
        assert_eq!(save.owner["dex"]["skins"]["custom-rain"]["firstAt"], 123);
        assert_eq!(save.owner["dex"]["skins"]["custom-rain"]["count"], 1);
        assert!(
            save.owner["dex"]["skins"]["custom-rain"]["unlocked"]
                .as_bool()
                .unwrap()
        );
        assert!(
            save.owner["dex"]["skins"]["custom-rain"]["future"]["keep"]
                .as_bool()
                .unwrap()
        );
    }
}
