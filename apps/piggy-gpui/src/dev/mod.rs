use crate::*;
use piggy_core::motion::{PetMotionState, desktop::DesktopMotion};

mod actions;
mod catalog;
mod page;

pub(crate) use catalog::art_bytes;

pub(crate) const HEIGHT: f32 = theme::PANEL_HEIGHT;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Page {
    #[default]
    Status,
    Growth,
    Looks,
    Activities,
    Time,
    Values,
}

#[derive(Default)]
pub(crate) struct DevMode {
    pub(crate) enabled: bool,
    first_tap: Option<Instant>,
    taps: u8,
    page: Page,
    show_fish: bool,
    show_art: bool,
    pub(crate) art: Option<&'static str>,
    pub(crate) motion: Option<(DesktopMotion, Instant)>,
    pub(crate) fake_update: bool,
    pub(crate) update_read: bool,
    time_lines: Vec<(chrono::NaiveDate, &'static str)>,
}

#[derive(Debug, PartialEq, Eq)]
enum Tap {
    Silent,
    Hint(u8),
    Open,
}

impl DevMode {
    pub(crate) fn page_index(&self) -> usize {
        self.page as usize
    }

    fn tap(&mut self, now: Instant) -> Tap {
        if self.enabled {
            return Tap::Open;
        }
        if self
            .first_tap
            .is_none_or(|first| now.duration_since(first) > Duration::from_secs(3))
        {
            self.first_tap = Some(now);
            self.taps = 0;
        }
        self.taps += 1;
        match self.taps {
            3 | 4 => Tap::Hint(5 - self.taps),
            5 => {
                self.enabled = true;
                self.taps = 0;
                self.first_tap = None;
                Tap::Open
            }
            _ => Tap::Silent,
        }
    }
}

impl PiggyPanel {
    pub(crate) fn open_dev_activities(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dev.enabled {
            self.dev.page = Page::Activities;
            self.route = Route::App(AppKey::Dev);
            self.notice = None;
            self.resize_panel(window, cx);
            cx.notify();
        }
    }

    pub(crate) fn tap_dev_version(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let was_enabled = self.dev.enabled;
        match self.dev.tap(Instant::now()) {
            Tap::Silent => return,
            Tap::Hint(left) if desktop::has_desktop_pet(cx) => {
                self.pet_line(PetMotionState::Speak, format!("再点 {left} 次"));
            }
            Tap::Hint(_) => {}
            Tap::Open => {
                self.route = Route::App(AppKey::Dev);
                self.notice = None;
                if !was_enabled {
                    self.dev_feedback("🔧 开发者模式已开".into(), cx);
                }
            }
        }
        self.resize_panel(window, cx);
        cx.notify();
    }

    fn close_dev(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dev = DevMode::default();
        self.route = Route::Home;
        self.notice = None;
        self.dev_feedback("开发者模式已关".into(), cx);
        self.resize_panel(window, cx);
        cx.notify();
    }

    pub(crate) fn dev_version_hint(&self) -> Option<String> {
        (matches!(self.dev.taps, 3 | 4)
            && self
                .dev
                .first_tap
                .is_some_and(|start| start.elapsed() <= Duration::from_secs(3)))
        .then(|| format!("再点 {} 次", 5 - self.dev.taps))
    }

    fn dev_feedback(&mut self, text: String, cx: &Context<Self>) {
        if desktop::has_desktop_pet(cx) {
            self.pet_line(PetMotionState::Speak, text);
        } else {
            self.notice = Some(text);
        }
    }

    pub(crate) fn update_badge(&self) -> bool {
        if self.dev.fake_update {
            return !self.dev.update_read;
        }
        let version = self
            .latest_update_release()
            .map(|release| release.version.as_str())
            .or_else(|| {
                self.update_manifest
                    .as_ref()
                    .map(|manifest| manifest.version.as_str())
            });
        version.is_some_and(|version| {
            update_helpers::compare_versions(version, piggy_core::VERSION)
                == std::cmp::Ordering::Greater
                && self.update_read_version.as_deref() != Some(version)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_unlock_needs_five_taps_within_three_seconds() {
        let now = Instant::now();
        let mut mode = DevMode::default();
        assert_eq!(mode.tap(now), Tap::Silent);
        assert_eq!(mode.tap(now + Duration::from_secs(1)), Tap::Silent);
        assert_eq!(mode.tap(now + Duration::from_secs(2)), Tap::Hint(2));
        assert_eq!(mode.tap(now + Duration::from_secs(3)), Tap::Hint(1));
        assert_eq!(mode.tap(now + Duration::from_millis(3001)), Tap::Silent);
        assert_eq!(mode.tap(now + Duration::from_millis(3100)), Tap::Silent);
        assert_eq!(mode.tap(now + Duration::from_millis(3200)), Tap::Hint(2));
        assert_eq!(mode.tap(now + Duration::from_millis(3300)), Tap::Hint(1));
        assert_eq!(mode.tap(now + Duration::from_millis(3400)), Tap::Open);
        assert!(mode.enabled);
        assert!(!DevMode::default().enabled);
    }

    #[test]
    fn update_badge_is_new_release_scoped_and_stops_after_reading() {
        let mut panel = PiggyPanel::new();
        panel.stable_releases = vec![update_helpers::StableRelease {
            version: "0.1.3".into(),
            tag: "v0.1.3".into(),
            url: "https://github.com/CLICGGER-TYPES/piggy/releases/tag/v0.1.3".into(),
            notes: String::new(),
            assets: Vec::new(),
        }];
        assert!(panel.update_badge());
        panel.update_read_version = Some("0.1.3".into());
        assert!(!panel.update_badge());
        panel.stable_releases[0].version = "0.1.4".into();
        assert!(panel.update_badge());
    }
}
