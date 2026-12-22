use crate::*;

#[derive(Clone, Copy)]
pub(crate) enum ActivityKind {
    Trip,
    Study,
    Work,
    Pomodoro,
}

pub(crate) type Rect = (f32, f32, f32, f32);

#[derive(Clone, Copy)]
pub(crate) struct ActivityProgress {
    pub(crate) icon: &'static str,
    pub(crate) kind: ActivityKind,
    pub(crate) fraction: f32,
    pub(crate) seconds: i64,
}

impl ActivityProgress {
    pub(crate) fn time(self) -> String {
        let seconds = self.seconds;
        if seconds < 3600 || matches!(self.kind, ActivityKind::Pomodoro) {
            format!("{:02}:{:02}", seconds / 60, seconds % 60)
        } else {
            format!(
                "{}:{:02}:{:02}",
                seconds / 3600,
                seconds / 60 % 60,
                seconds % 60
            )
        }
    }

    pub(crate) fn size(self, style: ProgressBarStyle, scale: f32) -> (f32, f32) {
        let clock = if style == ProgressBarStyle::BarOnly {
            0.
        } else {
            self.time().len() as f32 * 6.6 + 5.
        };
        let bar = match style {
            ProgressBarStyle::Both => 43.,
            ProgressBarStyle::BarOnly => 72.,
            ProgressBarStyle::TimeOnly => 0.,
        };
        (((32. + clock + bar) * scale).ceil(), (24. * scale).ceil())
    }
}

pub(crate) fn activity_progress(
    view: &PanelView,
    pomodoro: &PomodoroState,
    now: i64,
) -> Option<ActivityProgress> {
    if !view.hatched || view.dead {
        return None;
    }
    let trip = view
        .activity
        .as_ref()
        .map(|task| ("🧳", ActivityKind::Trip, task.started_at, task.ends_at));
    let study = view
        .study_activity
        .as_ref()
        .map(|task| ("📚", ActivityKind::Study, task.started_at, task.ends_at));
    let work = view
        .work_activity
        .as_ref()
        .map(|task| ("💼", ActivityKind::Work, task.started_at, task.ends_at));
    let interest = view
        .interest_activity
        .as_ref()
        .map(|task| ("🎨", ActivityKind::Study, task.started_at, task.ends_at));
    let focus = pomodoro
        .active
        .then(|| {
            let end = pomodoro
                .paused
                .map(|left| now.saturating_add(left.as_millis() as i64))
                .or(pomodoro.ends_at_ms)?;
            Some((
                "🍅",
                ActivityKind::Pomodoro,
                end.saturating_sub(i64::from(pomodoro.minutes) * 60_000),
                end,
            ))
        })
        .flatten();
    [trip, study, work, interest, focus]
        .into_iter()
        .flatten()
        .find_map(|(icon, kind, start, end)| {
            (end > now && end > start).then(|| ActivityProgress {
                icon,
                kind,
                fraction: (now.saturating_sub(start) as f32 / end.saturating_sub(start) as f32)
                    .clamp(0., 1.),
                seconds: end.saturating_sub(now).saturating_add(999) / 1000,
            })
        })
}

pub(crate) fn dress_overlays(
    worn: &[String],
    body: Rect,
    facing_left: bool,
) -> Vec<(&'static str, Rect)> {
    let (left, top, width, height) = body;
    worn.iter()
        .filter_map(|key| {
            let item = item_by_key(key)?;
            let slot = piggy_core::items::dress_info(key)?.slot;
            let (x, y, scale) = match slot {
                "head" => (0.52, 0.08, 0.24),
                "face" => (0.65, 0.36, 0.20),
                "neck" => (0.58, 0.62, 0.22),
                "back" => (0.25, 0.46, 0.24),
                "body" => (0.48, 0.71, 0.25),
                "feet" => (0.51, 0.91, 0.20),
                "hand" | "held" => (0.80, 0.71, 0.22),
                _ => return None,
            };
            let x = if facing_left { 1. - x } else { x };
            let size = width * scale;
            Some((
                item.emoji,
                (
                    left + width * x - size / 2.,
                    top + height * y - size / 2.,
                    size,
                    size,
                ),
            ))
        })
        .collect()
}

pub(crate) fn burst(effect: sound::Effect) -> &'static [&'static str] {
    use sound::Effect::*;
    match effect {
        Poke(_) => &["💨", "💨"],
        Hatch => &["✨", "🎉", "💨", "✨", "🎉", "💨"],
        Feed => &[],
        Oink(_) => &[],
        Bathe => &["🫧", "✨"],
        Pet => &["❤️", "✨"],
        Play => &["🎾", "⭐"],
        LevelUp => &["🎉", "⭐"],
        Click | Coin | Chime | Toss | Bounce => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_clamps_and_expires_and_skips_an_expired_primary_task() {
        let mut view = PanelView::demo();
        view.work_activity = Some(WorkActivity::start(&JOBS[0], 1000, 10));
        assert_eq!(
            activity_progress(&view, &Default::default(), 6000)
                .unwrap()
                .fraction,
            0.5
        );
        let focus = PomodoroState {
            active: true,
            ends_at_ms: Some(12000),
            ..Default::default()
        };
        let progress = activity_progress(&view, &focus, 11000).unwrap();
        assert_eq!(progress.icon, "🍅");
        assert_eq!(progress.time(), "00:01");
        assert!(activity_progress(&view, &focus, 12000).is_none());
        view.dead = true;
        assert!(activity_progress(&view, &focus, 1000).is_none());
    }

    #[test]
    fn all_floating_indicators_size_only_the_selected_content() {
        use ProgressBarStyle::*;
        for kind in [
            ActivityKind::Trip,
            ActivityKind::Study,
            ActivityKind::Work,
            ActivityKind::Pomodoro,
        ] {
            for seconds in [1, 59, 60, 3599, 3600, 10800, 86400] {
                let item = ActivityProgress {
                    kind,
                    icon: "",
                    fraction: 0.75,
                    seconds,
                };
                for scale in [0.7, 1., 1.8, 2.2] {
                    let (both, h) = item.size(Both, scale);
                    let (time, th) = item.size(TimeOnly, scale);
                    let (bar, bh) = item.size(BarOnly, scale);
                    assert!(time < both && bar < both && both <= 168. * scale);
                    assert_eq!((h, h), (th, bh));
                }
            }
        }
    }

    #[test]
    fn dress_overlays_use_body_anchors_and_mirror_with_the_pig() {
        let worn = [
            "scarf".to_string(),
            "strawhat".to_string(),
            "apple".to_string(),
        ];
        let body = (0., 10., 100., 100.);
        let right = dress_overlays(&worn, body, false);
        let left = dress_overlays(&worn, body, true);
        assert_eq!(right.len(), 2);
        assert!(right[1].1.1 < right[0].1.1);
        for ((_, (x, y, width, _)), (_, (mirrored_x, mirrored_y, _, _))) in right.iter().zip(left) {
            assert!((x + mirrored_x + width - 100.).abs() < 0.001);
            assert_eq!(*y, mirrored_y);
        }
    }
}
