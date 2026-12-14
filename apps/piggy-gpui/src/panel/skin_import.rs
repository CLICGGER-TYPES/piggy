use crate::*;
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
                "选择皮肤 ZIP",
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
                let mut bytes = Vec::with_capacity(piggy_core::skins::MAX_ZIP_BYTES + 1);
                if let Err(error) = file
                    .take((piggy_core::skins::MAX_ZIP_BYTES + 1) as u64)
                    .read_to_end(&mut bytes)
                {
                    self.notice = Some(format!("导入失败：读不到 ZIP（{error}）"));
                    cx.notify();
                    return;
                }
                if bytes.len() > piggy_core::skins::MAX_ZIP_BYTES {
                    self.notice = Some("导入失败：皮肤包超过 2 MB".to_string());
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
        let imported = match piggy_core::skins::validate_package(&bytes) {
            Ok(imported) => imported,
            Err(error) => {
                self.notice = Some(format!("导入失败：{}", error.zh()));
                cx.notify();
                return;
            }
        };
        let Some(root) = save_root() else {
            self.notice = Some("导入失败：没有可写入的存档目录".to_string());
            cx.notify();
            return;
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
        let key = imported.skin.key.clone();
        let label = imported.skin.label.clone();
        {
            let Some(pig) = candidate.pig.as_object_mut() else {
                self.notice = Some("导入失败：存档格式不对".to_string());
                cx.notify();
                return;
            };
            let mut list = pig
                .get("customSkins")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let value = piggy_core::skins::to_value(&imported.skin);
            if let Some(slot) = list
                .iter_mut()
                .find(|entry| entry.get("key").and_then(Value::as_str) == Some(&key))
            {
                *slot = value;
            } else {
                list.push(value);
            }
            pig.insert("customSkins".into(), Value::Array(list));
            pig.insert("skin".into(), Value::String(key.clone()));
        }
        piggy_core::life::record_dex(&mut candidate, "skins", &key, now_ms());
        let view = PanelView::from_native(&candidate);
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
