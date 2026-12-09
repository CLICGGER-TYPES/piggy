use crate::*;
use piggy_core::extension_ipc::Snapshot;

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
                eprintln!("3D 预览启动失败：{error}");
                self.stage = Stage::Failed;
                false
            }
        }
    }

    #[cfg(unix)]
    fn tick(&mut self, view: &PanelView) {
        let Some(process) = self.process.as_mut() else {
            return;
        };
        match process.poll(view) {
            Ok(stage) => {
                self.stage = stage;
                if stage == Stage::Closed {
                    self.process = None;
                }
            }
            Err(error) => {
                eprintln!("3D 预览已结束：{error}");
                self.stage = Stage::Failed;
                self.process = None;
            }
        }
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
                }
            } else if self.runtime_3d.start() {
                cx.spawn(async move |this, cx| {
                    loop {
                        Timer::after(Duration::from_millis(120)).await;
                        if !this
                            .update(cx, |state, cx| {
                                let previous = state.runtime_3d.stage;
                                state.runtime_3d.tick(&state.view);
                                if previous != state.runtime_3d.stage {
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
        cx.notify();
    }
}

impl From<&PanelView> for Snapshot {
    fn from(view: &PanelView) -> Self {
        Self {
            name: view.name.chars().take(80).collect(),
            skin: view.current_skin.chars().take(80).collect(),
            happiness: view.happiness,
            satiety: view.satiety,
        }
    }
}

#[cfg(unix)]
mod child {
    use super::*;
    use piggy_core::extension_ipc::{Message, Peer, Role};
    use std::io;
    use std::os::fd::OwnedFd;
    use std::os::unix::net::UnixStream;
    use std::process::{Child, Command, Stdio};

    pub(super) struct Process {
        child: Child,
        peer: Peer,
        sent: Option<Snapshot>,
        stopping: Option<(Instant, bool)>,
        disconnected_at: Option<Instant>,
    }

    impl Process {
        pub(super) fn spawn() -> io::Result<Self> {
            let executable = if let Some(path) = std::env::var_os("PIGGY_3D_RUNTIME") {
                PathBuf::from(path)
            } else {
                std::env::current_exe()?
                    .with_file_name("libexec")
                    .join("piggy-scene")
            };
            let (host, child) = UnixStream::pair()?;
            let peer = Peer::new(host, Role::Host, Instant::now())?;
            let process = Command::new(executable)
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

        pub(super) fn poll(&mut self, view: &PanelView) -> io::Result<Stage> {
            if let Some(status) = self.child.try_wait()? {
                return if status.success() || self.stopping.is_some() {
                    Ok(Stage::Closed)
                } else {
                    Err(io::Error::other(format!("3D runtime exited with {status}")))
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
                Ok(_) => {}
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
            let snapshot = Snapshot::from(view);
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
}
