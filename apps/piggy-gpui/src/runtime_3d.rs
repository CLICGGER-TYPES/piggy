use crate::*;
use piggy_core::extension_ipc::{Message, Snapshot, VisitorSnapshot};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Stage {
    #[default]
    Closed,
    Starting,
    Open,
    Stopping,
    Failed,
}

#[derive(Default)]
pub(crate) struct Runtime3d {
    stage: Stage,
    #[cfg(unix)]
    process: Option<child::Process>,
}

impl Runtime3d {
    pub(crate) fn stage(&self) -> Stage {
        self.stage
    }

    #[cfg(unix)]
    fn start(&mut self) -> bool {
        match child::Process::spawn() {
            Ok(process) => {
                self.process = Some(process);
                self.stage = Stage::Starting;
                true
            }
            Err(error) => {
                eprintln!("我的家园启动失败：{error}");
                self.stage = Stage::Failed;
                false
            }
        }
    }

    #[cfg(unix)]
    fn tick(&mut self, snapshot: Snapshot) -> Vec<Message> {
        let mut commands = Vec::new();
        let Some(process) = self.process.as_mut() else {
            return commands;
        };
        match process.poll(snapshot, &mut commands) {
            Ok(stage) => {
                self.stage = stage;
                if stage == Stage::Closed {
                    self.process = None;
                }
            }
            Err(error) => {
                eprintln!("我的家园已结束：{error}");
                self.stage = Stage::Failed;
                self.process = None;
            }
        }
        commands
    }
}

impl PiggyPanel {
    pub(crate) fn toggle_3d(&mut self, cx: &mut Context<Self>) {
        #[cfg(unix)]
        {
            if let Some(process) = self.runtime_3d.process.as_mut() {
                if self.runtime_3d.stage != Stage::Stopping {
                    process.stop();
                    self.runtime_3d.stage = Stage::Stopping;
                    self.notice = Some("正在关闭我的家园".into());
                }
            } else if self.runtime_3d.start() {
                cx.spawn(async move |this, cx| {
                    loop {
                        Timer::after(Duration::from_millis(28)).await;
                        if !this
                            .update(cx, |state, cx| {
                                let previous = state.runtime_3d.stage;
                                let snapshot = Snapshot::from(&*state);
                                let commands = state.runtime_3d.tick(snapshot);
                                let mut changed = false;
                                for message in commands {
                                    if let Message::Chirp {
                                        profile,
                                        pitch_hz,
                                        duration_ms,
                                        soft,
                                    } = message
                                    {
                                        state.chirp(piggy_core::animalese::Syllable {
                                            profile: profile.min(24),
                                            pitch_hz: pitch_hz.clamp(420, 680) as f32,
                                            duration_ms: u32::from(duration_ms.clamp(45, 62)),
                                            gain: if soft { 0.68 } else { 1. },
                                        });
                                    } else {
                                        state.handle_room_command(message);
                                        changed = true;
                                    }
                                }
                                if previous != state.runtime_3d.stage {
                                    state.notice = match state.runtime_3d.stage {
                                        Stage::Failed => {
                                            Some("我的家园启动异常，请检查运行时后重试".into())
                                        }
                                        Stage::Closed => Some("已关闭我的家园".into()),
                                        Stage::Open => Some("已打开我的家园".into()),
                                        _ => None,
                                    };
                                }
                                if changed || previous != state.runtime_3d.stage {
                                    cx.notify();
                                }
                                state.runtime_3d.process.is_some()
                            })
                            .unwrap_or(false)
                        {
                            break;
                        }
                    }
                })
                .detach();
            }
        }
        #[cfg(not(unix))]
        {
            self.runtime_3d.stage = Stage::Failed;
        }
        if self.runtime_3d.stage == Stage::Failed {
            self.notice = Some("无法打开我的家园，请检查是否已安装 piggy-scene".into());
        }
        cx.notify();
    }
}

impl From<&PiggyPanel> for Snapshot {
    fn from(panel: &PiggyPanel) -> Self {
        let view = &panel.view;
        let visitors: Vec<_> = panel
            .online
            .desktop_visitors()
            .into_iter()
            .map(|v| VisitorSnapshot {
                player_id: v.player_id,
                name: v.name,
                skin: v.skin,
                action: v.action,
                bubble: v.bubble.or(v.reaction),
            })
            .collect();
        let session = panel.online.joined_session();
        let bubble = panel.online.host_bubble().map(str::to_owned);
        Self {
            name: view.name.chars().take(80).collect(),
            skin: view.current_skin.chars().take(80).collect(),
            happiness: view.happiness,
            satiety: view.satiety,
            room_commands: true,
            scene_voice: view.voice_on && view.sound_on && !view.quiet && view.volume > 0,
            room_connected: session.is_some(),
            room_code: session.map(|me| me.room_code),
            room_chat: panel.online.recent_chat(),
            has_visitors: !visitors.is_empty(),
            visitors,
            save_dir: save_root().and_then(|p| p.into_os_string().into_string().ok()),
            bubble,
        }
    }
}

#[cfg(unix)]
mod child {
    use super::*;
    use piggy_core::extension_ipc::{Message, Peer, Role};
    use std::io;
    use std::os::fd::OwnedFd;
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::UnixStream;
    use std::process::{Child, Command, Stdio};

    pub(super) struct Process {
        child: Child,
        peer: Peer,
        sent: Option<Snapshot>,
        stopping: Option<(Instant, bool)>,
        disconnected_at: Option<Instant>,
    }

    fn resolve_executable(exe_dir: &Path, override_path: Option<PathBuf>) -> io::Result<PathBuf> {
        let candidates = [
            "libexec/piggy-scene",
            "piggy-scene",
            "../../apps/piggy-scene/target/release/piggy-scene",
            "../../apps/piggy-scene/target/debug/piggy-scene",
            "../apps/piggy-scene/target/release/piggy-scene",
        ];
        let runnable = |path: &PathBuf| {
            path.metadata()
                .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        };
        // Preserve Command's PATH lookup for an explicit bare program name.
        let override_path = override_path.and_then(|path| {
            if path.parent() == Some(Path::new("")) {
                std::env::split_paths(&std::env::var_os("PATH")?)
                    .map(|dir| dir.join(&path))
                    .find(runnable)
            } else {
                Some(path)
            }
        });
        override_path
            .into_iter()
            .chain(candidates.map(|path| exe_dir.join(path)))
            .find(runnable)
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    "找不到可执行的 piggy-scene，请安装 我的家园运行时或设置 PIGGY_3D_RUNTIME",
                )
            })
    }

    impl Process {
        pub(super) fn spawn() -> io::Result<Self> {
            let exe = std::env::current_exe()?;
            let executable = resolve_executable(
                exe.parent()
                    .ok_or_else(|| io::Error::other("无法确定主程序目录"))?,
                std::env::var_os("PIGGY_3D_RUNTIME").map(PathBuf::from),
            )?;
            let (host, child) = UnixStream::pair()?;
            let peer = Peer::new(host, Role::Host, Instant::now())?;
            let mut command = Command::new(executable);
            piggy_core::gpu::configure_3d_child_env(&mut command);
            if let Some(display) = std::env::var_os("PIGGY_3D_WAYLAND_DISPLAY") {
                command.env("WAYLAND_DISPLAY", display);
            }
            let process = command
                .arg("--extension")
                .env_remove("PIGGY_SAVE_DIR")
                .stdin(Stdio::from(OwnedFd::from(child)))
                .spawn()?;
            Ok(Self {
                child: process,
                peer,
                sent: None,
                stopping: None,
                disconnected_at: None,
            })
        }

        pub(super) fn stop(&mut self) {
            self.stopping = Some((Instant::now(), false));
        }

        pub(super) fn poll(
            &mut self,
            snapshot: Snapshot,
            commands: &mut Vec<Message>,
        ) -> io::Result<Stage> {
            if let Some(status) = self.child.try_wait()? {
                return if status.success() || self.stopping.is_some() {
                    Ok(Stage::Closed)
                } else {
                    Err(io::Error::other(format!("我的家园已退出（{status}）")))
                };
            }
            let now = Instant::now();
            if let Some(started) = self
                .stopping
                .map(|(started, _)| started)
                .or(self.disconnected_at)
                && now.duration_since(started) >= Duration::from_secs(3)
            {
                self.child.kill()?;
                self.child.wait()?;
                return Ok(Stage::Closed);
            }
            match self.peer.poll(now) {
                Ok(messages) => commands.extend(messages),
                // The window can close between try_wait() and reading EOF.
                // Let it finish teardown before reading the final status.
                Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => {
                    self.disconnected_at.get_or_insert(now);
                    return Ok(Stage::Stopping);
                }
                Err(error) => return Err(error),
            }
            if let Some((_, sent)) = &mut self.stopping {
                if !*sent && self.peer.connected() {
                    self.peer.send(&Message::Shutdown)?;
                    *sent = true;
                }
                return Ok(Stage::Stopping);
            }
            if !self.peer.connected() {
                return Ok(Stage::Starting);
            }
            if self.sent.as_ref() != Some(&snapshot) {
                self.peer.send(&Message::Snapshot(snapshot.clone()))?;
                self.sent = Some(snapshot);
            }
            Ok(Stage::Open)
        }
    }

    impl Drop for Process {
        fn drop(&mut self) {
            if !matches!(self.child.try_wait(), Ok(Some(_))) {
                let _ = self.child.kill();
                let _ = self.child.wait();
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::{fs, os::unix::fs::symlink};

        #[test]
        fn resolves_only_executables_in_packaged_then_development_order() {
            let root = std::env::temp_dir().join(format!("piggy-3d-{}", std::process::id()));
            let dir = root.join("target/release");
            fs::create_dir(&root).unwrap();
            fs::create_dir_all(dir.join("libexec")).unwrap();
            let custom = root.join("custom");
            fs::write(&custom, "").unwrap();
            let resolve = || resolve_executable(&dir, Some(custom.clone()));
            assert_eq!(resolve().unwrap_err().kind(), io::ErrorKind::NotFound);
            let binary = std::env::current_exe().unwrap();
            for path in [
                root.join("target/apps/piggy-scene/target/release/piggy-scene"),
                root.join("apps/piggy-scene/target/debug/piggy-scene"),
                root.join("apps/piggy-scene/target/release/piggy-scene"),
                dir.join("piggy-scene"),
                dir.join("libexec/piggy-scene"),
            ] {
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                symlink(&binary, &path).unwrap();
                assert_eq!(
                    resolve().unwrap().parent().unwrap().canonicalize().unwrap(),
                    path.parent().unwrap().canonicalize().unwrap()
                );
            }
            fs::set_permissions(&custom, fs::Permissions::from_mode(0o700)).unwrap();
            assert_eq!(resolve().unwrap(), custom);
            fs::remove_dir_all(root).unwrap();
        }
    }
}

#[cfg(test)]
mod voice_tests {
    use super::*;

    #[test]
    fn scene_voice_honors_all_desktop_sound_controls() {
        let mut panel = PiggyPanel::new();
        panel.view = PanelView::from_native(&SaveStore::first_run_save().unwrap());
        assert!(Snapshot::from(&panel).scene_voice);
        panel.view.voice_on = false;
        assert!(!Snapshot::from(&panel).scene_voice);
        panel.view.voice_on = true;
        panel.view.sound_on = false;
        assert!(!Snapshot::from(&panel).scene_voice);
        panel.view.sound_on = true;
        panel.view.quiet = true;
        assert!(!Snapshot::from(&panel).scene_voice);
        panel.view.quiet = false;
        panel.view.volume = 0;
        assert!(!Snapshot::from(&panel).scene_voice);
    }
}
