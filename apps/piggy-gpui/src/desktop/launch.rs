use super::*;

impl Launch {
    pub(crate) fn parse(
        args: impl IntoIterator<Item = OsString>,
        legacy: bool,
    ) -> Result<Option<Self>, String> {
        let mut mode = None;
        let mut open_panel = false;
        let mut save_dir = None;
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--help" | "-h") => return Ok(None),
                Some("--panel-only" | "--pet-only") => {
                    let next = if arg == "--panel-only" {
                        Mode::Panel
                    } else {
                        Mode::Pet
                    };
                    if mode.is_some_and(|mode| mode != next) {
                        return Err("--panel-only 与 --pet-only 只能选一个".into());
                    }
                    mode = Some(next);
                }
                Some("--open-panel") => open_panel = true,
                Some("--save-dir") => {
                    let path = args
                        .next()
                        .filter(|s| !s.is_empty() && !s.to_string_lossy().starts_with("--"));
                    save_dir = Some(PathBuf::from(path.ok_or("--save-dir 需要目录路径")?));
                }
                _ => return Err(format!("无法识别的选项：{}", arg.to_string_lossy())),
            }
        }
        let mode = mode.unwrap_or(if legacy { Mode::Panel } else { Mode::Desktop });
        if open_panel && mode == Mode::Pet {
            return Err("--pet-only 与 --open-panel 只能选一个".into());
        }
        Ok(Some(Self {
            mode,
            open_panel,
            save_dir,
        }))
    }

    pub(crate) fn show_pet(&self) -> bool {
        self.mode != Mode::Panel
    }

    pub(super) fn show_panel(&self) -> bool {
        self.mode == Mode::Panel || self.open_panel
    }
}
