use crate::*;
use gpui::prelude::*;
use gpui::{ObjectFit, img};
use std::io::Cursor;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const AVATAR_MAX_BYTES: u64 = 20 * 1024 * 1024;
const AVATAR_MAX_SIDE: u32 = 8192;
const AVATAR_MAX_DECODE_BYTES: u64 = 320 * 1024 * 1024;
const AVATAR_SIZE: u32 = 96;
static AVATAR_FILE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

impl PiggyPanel {
    pub(crate) fn pig_portrait(&self, edge: f32) -> impl IntoElement {
        use crate::pages::skin_art::{Pose, look, pet_art};
        if self.view.dead {
            return img(format!(
                "piggy-skin/{}",
                crate::pages::skin_art::GRAVE_PREVIEW
            ))
            .size(px(edge))
            .object_fit(ObjectFit::Contain);
        }
        let (skin, form) = look(&self.view);
        let wardrobe = &self.view.wardrobe;
        let layers = wardrobe
            .active
            .then(|| super::wardrobe_ui::wardrobe_thumbnail(&wardrobe.equipped))
            .flatten();
        let art = layers.map(gpui::ImageSource::from).unwrap_or_else(|| {
            crate::desktop_pet::custom_skin_path(skin).map_or_else(
                || {
                    gpui::ImageSource::from(format!(
                        "piggy-skin/{}",
                        pet_art(skin, form, Pose::Idle)
                    ))
                },
                gpui::ImageSource::from,
            )
        });
        img(art).size(px(edge)).object_fit(ObjectFit::Contain)
    }

    pub(crate) fn avatar_label(&self) -> String {
        if self.view.avatar_kind == "image" {
            "自定义头像".to_string()
        } else if self.view.avatar_kind == "emoji" && !self.view.avatar_value.is_empty() {
            self.view.avatar_value.clone()
        } else {
            "🐷".into()
        }
    }

    pub(crate) fn avatar_path(&self) -> Option<PathBuf> {
        if self.view.avatar_kind != "image" {
            return None;
        }
        let value = self.view.avatar_value.trim();
        if (value != "avatar.png" && !value.starts_with("avatar-"))
            || !value.ends_with(".png")
            || value.contains(['/', '\\', ':'])
        {
            return None;
        }
        let path = save_root()?.join(value);
        path.is_file().then_some(path)
    }

    pub(crate) fn avatar_inner(&self, size: f32) -> AnyElement {
        if let Some(path) = self.avatar_path() {
            return img(path)
                .size(px(size))
                .rounded(px(size * 0.28))
                .object_fit(ObjectFit::Cover)
                .into_any_element();
        }
        if self.view.avatar_kind == "emoji" && !self.view.avatar_value.is_empty() {
            return emoji_span(self.view.avatar_value.clone(), size * 0.64).into_any_element();
        }
        self.pig_portrait(size).into_any_element()
    }

    pub(crate) fn avatar_choices(&self, cx: &mut Context<Self>) -> Div {
        let mut builtin = div().flex().flex_wrap().items_center().gap(px(4.));
        for emoji in ["🐷", "🐖", "🐽", "👑", "🐹"] {
            builtin = builtin.child(
                mini_button(
                    gpui::SharedString::from(format!("avatar-{emoji}")),
                    emoji,
                    self.view.avatar_kind == "emoji" && self.view.avatar_value == emoji,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.save_avatar("emoji", emoji, cx);
                })),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .p(px(8.))
            .rounded(px(12.))
            .bg(rgb(theme::BG_INPUT))
            .border_2()
            .border_color(rgb(theme::BORDER_LIGHT))
            .child(div().font_weight(FontWeight::BOLD).child("头像"))
            .child(builtin)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(5.))
                    .child(
                        mini_button("avatar-pick-local", "选择本地图片", true)
                            .on_click(cx.listener(|this, _, _, cx| this.pick_avatar_image(cx))),
                    )
                    .child(
                        mini_button("avatar-default", "恢复小猪立绘", false).on_click(cx.listener(
                            |this, _, _, cx| {
                                this.save_avatar("default", "", cx);
                            },
                        )),
                    ),
            )
    }

    pub(crate) fn pick_avatar_image(&mut self, cx: &mut Context<Self>) {
        if self.importing {
            return;
        }
        self.importing = true;
        cx.spawn(async move |this, cx| {
            let (selection, restore) = crate::panel::save_import::prompt_for_import_path(
                cx,
                "PIGGY_AVATAR_TEST_PATH",
                "选择头像图片",
            )
            .await;
            let result = match selection {
                Ok(Some(input)) => {
                    let target = this.update(cx, |_, _| {
                        save_root().map(|root| {
                            let file_name = format!(
                                "avatar-{}-{}.png",
                                now_ms(),
                                AVATAR_FILE_SEQUENCE.fetch_add(1, Ordering::Relaxed)
                            );
                            (root.clone(), root.join(file_name.clone()), file_name)
                        })
                    });
                    match target {
                        Ok(Some((root, output, file_name))) => {
                            cx.background_executor()
                                .spawn(async move {
                                    process_avatar(&input, &output)
                                        .map(|()| Some((root, output, file_name)))
                                        .map_err(|error| format!("头像处理失败：{error}"))
                                })
                                .await
                        }
                        Ok(None) => Err("没有可写入的存档目录".to_string()),
                        Err(error) => Err(format!("读取存档目录失败：{error}")),
                    }
                }
                Ok(None) => Ok(None),
                Err(error) => Err(format!("图片选择器失败：{error}")),
            };
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(Some((root, _output, file_name))) => {
                        this.commit_avatar_file(&root, &file_name, cx);
                    }
                    Ok(None) => {}
                    Err(error) => this.notice = Some(error),
                }
                // The panel entity retains avatar_edit/card_edit across a
                // picker round trip, so the resident card returns in place.
                crate::panel::save_import::finish_file_picker(this, restore, cx);
            });
        })
        .detach();
    }

    fn commit_avatar_file(&mut self, root: &Path, file_name: &str, cx: &mut Context<Self>) {
        if self.save_avatar("image", file_name, cx) {
            cleanup_old_avatars(root, file_name);
            self.notice = Some("头像已更新（已保存）".to_string());
        } else if self.retry_save.is_none() {
            self.notice = Some("头像已更新（当前会话未保存）".to_string());
        }
        cx.notify();
    }

    fn save_avatar(&mut self, kind: &str, value: &str, cx: &mut Context<Self>) -> bool {
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            update_avatar_field(save, kind, value);
        }
        let change = PendingChange::Avatar {
            kind: kind.to_string(),
            value: value.to_string(),
        };
        let saved = match candidate {
            Some(candidate) => match self.save_change(candidate, change) {
                Ok(_) => true,
                Err(error) => {
                    self.notice = Some(format!("头像保存失败：{error}"));
                    false
                }
            },
            None => {
                self.apply_change(change);
                false
            }
        };
        cx.notify();
        saved
    }
}

fn cleanup_old_avatars(root: &Path, keep: &str) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
            continue;
        };
        if name == keep || !name.ends_with(".png") {
            continue;
        }
        if name == "avatar.png" || name.starts_with("avatar-") {
            let _ = std::fs::remove_file(path);
        }
    }
}

pub(crate) fn update_avatar_field(save: &mut NativeSave, kind: &str, value: &str) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("avatarKind".to_string(), Value::String(kind.to_string()));
        pig.insert("avatarValue".to_string(), Value::String(value.to_string()));
    }
}

pub(crate) fn process_avatar(input: &Path, output: &Path) -> Result<(), String> {
    let extension = input
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !matches!(extension.as_str(), "png" | "jpg" | "jpeg" | "webp") {
        return Err("不支持的图片格式，请选择 PNG/JPG/WebP".to_string());
    }
    let metadata = std::fs::metadata(input).map_err(|error| format!("读取文件失败：{error}"))?;
    if !metadata.is_file() {
        return Err("请选择普通图片文件".to_string());
    }
    if metadata.len() > AVATAR_MAX_BYTES {
        return Err("图片超过 20 MB，请先压缩后再选".to_string());
    }
    let mut encoded = Vec::with_capacity(metadata.len().min(AVATAR_MAX_BYTES) as usize);
    std::fs::File::open(input)
        .map_err(|error| format!("读取图片失败：{error}"))?
        .take(AVATAR_MAX_BYTES + 1)
        .read_to_end(&mut encoded)
        .map_err(|error| format!("读取图片失败：{error}"))?;
    if encoded.len() as u64 > AVATAR_MAX_BYTES {
        return Err("图片超过 20 MB，请先压缩后再选".to_string());
    }
    let reader = image::ImageReader::new(Cursor::new(encoded))
        .with_guessed_format()
        .map_err(|error| format!("读取图片格式失败：{error}"))?;
    let mut decoder = reader
        .into_decoder()
        .map_err(|error| format!("无法读取图片尺寸：{error}"))?;
    let (width, height) = image::ImageDecoder::dimensions(&decoder);
    if width == 0 || height == 0 {
        return Err("图片尺寸无效".to_string());
    }
    if width > AVATAR_MAX_SIDE || height > AVATAR_MAX_SIDE {
        return Err(format!(
            "图片尺寸过大（{width}×{height}），最大支持 {AVATAR_MAX_SIDE}×{AVATAR_MAX_SIDE}"
        ));
    }
    if image::ImageDecoder::total_bytes(&decoder) > AVATAR_MAX_DECODE_BYTES {
        return Err(format!(
            "图片解码后超过 {} MiB 内存上限",
            AVATAR_MAX_DECODE_BYTES / (1024 * 1024)
        ));
    }
    image::ImageDecoder::set_limits(&mut decoder, avatar_decode_limits())
        .map_err(|error| format!("无法解码图片：{error}"))?;
    let image = image::DynamicImage::from_decoder(decoder)
        .map_err(|error| format!("无法解码图片：{error}"))?;
    let side = width.min(height);
    let x = (width - side) / 2;
    let y = (height - side) / 2;
    let crop = image::imageops::crop_imm(&image, x, y, side, side);
    let cropped = image::imageops::resize(
        &*crop,
        AVATAR_SIZE,
        AVATAR_SIZE,
        image::imageops::FilterType::Lanczos3,
    );
    if let Some(parent) = output.parent() {
        std::fs::create_dir_all(parent).map_err(|error| format!("创建头像目录失败：{error}"))?;
    }
    cropped
        .save(output)
        .map_err(|error| format!("写入头像失败：{error}"))
}

fn avatar_decode_limits() -> image::Limits {
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(AVATAR_MAX_SIDE);
    limits.max_image_height = Some(AVATAR_MAX_SIDE);
    limits.max_alloc = Some(AVATAR_MAX_DECODE_BYTES);
    limits
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::GenericImageView;

    #[test]
    fn rejects_unsupported_extension_and_oversized_file() {
        let root = std::env::temp_dir().join(format!("piggy-avatar-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let bad = root.join("bad.txt");
        std::fs::write(&bad, b"not an image").unwrap();
        assert!(process_avatar(&bad, &root.join("out.png")).is_err());
        let large = root.join("large.png");
        std::fs::File::create(&large)
            .unwrap()
            .set_len(AVATAR_MAX_BYTES + 1)
            .unwrap();
        assert!(process_avatar(&large, &root.join("out.png")).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn failed_decode_keeps_existing_avatar_file_unchanged() {
        let root =
            std::env::temp_dir().join(format!("piggy-avatar-preserve-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let bad = root.join("broken.png");
        let previous = root.join("avatar.png");
        std::fs::write(&bad, b"not a png").unwrap();
        std::fs::write(&previous, b"previous avatar bytes").unwrap();

        assert!(process_avatar(&bad, &previous).is_err());
        assert_eq!(std::fs::read(&previous).unwrap(), b"previous avatar bytes");

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn cleanup_removes_stale_avatar_files_only() {
        let root = std::env::temp_dir().join(format!("piggy-avatar-clean-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        for name in ["avatar.png", "avatar-1.png", "avatar-2.png", "keep.txt"] {
            std::fs::write(root.join(name), b"x").unwrap();
        }
        cleanup_old_avatars(&root, "avatar-2.png");
        assert!(!root.join("avatar.png").exists());
        assert!(!root.join("avatar-1.png").exists());
        assert!(root.join("avatar-2.png").exists());
        assert!(root.join("keep.txt").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_oversized_dimensions_before_decode() {
        let root = std::env::temp_dir().join(format!("piggy-avatar-big-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let input = root.join("huge.png");
        image::RgbaImage::from_pixel(AVATAR_MAX_SIDE + 1, 1, image::Rgba([10, 20, 30, 255]))
            .save(&input)
            .unwrap();
        let error = process_avatar(&input, &root.join("out.png")).unwrap_err();
        assert!(error.contains("尺寸过大"), "{error}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn crops_and_scales_to_fixed_avatar() {
        let root = std::env::temp_dir().join(format!("piggy-avatar-ok-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let input = root.join("in.png");
        let mut source = image::RgbaImage::from_pixel(8, 4, image::Rgba([0, 200, 0, 255]));
        for x in 0..2 {
            for y in 0..4 {
                source.put_pixel(x, y, image::Rgba([0, 0, 200, 255]));
            }
        }
        for x in 6..8 {
            for y in 0..4 {
                source.put_pixel(x, y, image::Rgba([200, 0, 0, 255]));
            }
        }
        source.save(&input).unwrap();
        let output = root.join("avatar.png");
        process_avatar(&input, &output).unwrap();
        let image = image::open(&output).unwrap();
        assert_eq!((image.width(), image.height()), (AVATAR_SIZE, AVATAR_SIZE));
        assert_eq!(image.get_pixel(12, 48), image::Rgba([0, 200, 0, 255]));
        let _ = std::fs::remove_dir_all(&root);
    }
}
