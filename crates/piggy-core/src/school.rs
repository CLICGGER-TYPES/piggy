//! School subjects and stage table, frozen from the old `data/school.js`.

use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Subject {
    pub key: &'static str,
    pub label: &'static str,
    pub emoji: &'static str,
    pub primary_trait: &'static str,
    pub secondary_trait: Option<&'static str>,
}

pub const SUBJECTS: &[Subject] = &[
    Subject {
        key: "chinese",
        label: "语文",
        emoji: "📖",
        primary_trait: "intel",
        secondary_trait: Some("charm"),
    },
    Subject {
        key: "mathematics",
        label: "数学",
        emoji: "🔢",
        primary_trait: "intel",
        secondary_trait: None,
    },
    Subject {
        key: "politics",
        label: "政治",
        emoji: "⚖️",
        primary_trait: "intel",
        secondary_trait: Some("strong"),
    },
    Subject {
        key: "music",
        label: "音乐",
        emoji: "🎵",
        primary_trait: "charm",
        secondary_trait: None,
    },
    Subject {
        key: "art",
        label: "艺术",
        emoji: "🎨",
        primary_trait: "charm",
        secondary_trait: Some("intel"),
    },
    Subject {
        key: "manners",
        label: "礼仪",
        emoji: "🎩",
        primary_trait: "charm",
        secondary_trait: None,
    },
    Subject {
        key: "pe",
        label: "体育",
        emoji: "🏃",
        primary_trait: "strong",
        secondary_trait: Some("charm"),
    },
    Subject {
        key: "labour",
        label: "劳技",
        emoji: "🔧",
        primary_trait: "strong",
        secondary_trait: Some("intel"),
    },
    Subject {
        key: "wushu",
        label: "武术",
        emoji: "🥋",
        primary_trait: "strong",
        secondary_trait: None,
    },
];

pub fn subject_by_key(key: &str) -> Option<&'static Subject> {
    SUBJECTS.iter().find(|subject| subject.key == key)
}

pub fn trait_label(key: &str) -> &'static str {
    match key {
        "intel" => "智力",
        "charm" => "魅力",
        "strong" => "武力",
        _ => "属性",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SchoolStage {
    pub key: &'static str,
    pub label: &'static str,
    pub emoji: &'static str,
    /// Lessons up to and including this count belong to the stage.
    pub up_to: Option<u32>,
    pub minutes: u32,
    pub tuition: i64,
    pub gain: i64,
    pub secondary_gain: i64,
    pub satiety: i64,
    pub happiness: i64,
}

pub const SCHOOL_STAGES: &[SchoolStage] = &[
    SchoolStage {
        key: "primary",
        label: "小学",
        emoji: "📚",
        up_to: Some(9),
        minutes: 20,
        tuition: 10,
        gain: 1,
        secondary_gain: 0,
        satiety: -5,
        happiness: -1,
    },
    SchoolStage {
        key: "middle",
        label: "中学",
        emoji: "🏫",
        up_to: Some(20),
        minutes: 30,
        tuition: 25,
        gain: 2,
        secondary_gain: 1,
        satiety: -7,
        happiness: -2,
    },
    SchoolStage {
        key: "college",
        label: "大学",
        emoji: "🏛",
        up_to: Some(40),
        minutes: 45,
        tuition: 60,
        gain: 3,
        secondary_gain: 1,
        satiety: -10,
        happiness: -3,
    },
    SchoolStage {
        key: "graduate",
        label: "研究生",
        emoji: "🔬",
        up_to: Some(95),
        minutes: 60,
        tuition: 120,
        gain: 4,
        secondary_gain: 2,
        satiety: -12,
        happiness: -4,
    },
    SchoolStage {
        key: "beyond",
        label: "学无止境",
        emoji: "🌌",
        up_to: None,
        minutes: 60,
        tuition: 150,
        gain: 5,
        secondary_gain: 2,
        satiety: -12,
        happiness: -4,
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    Done,
    Current,
    Ahead,
}

/// Where a subject's lesson count sits relative to one stage.
pub fn standing_for(taken: u32, stage: &SchoolStage) -> Standing {
    if stage.up_to.is_some_and(|up_to| taken >= up_to) {
        return Standing::Done;
    }
    if stage_for_next_lesson(taken).key == stage.key {
        Standing::Current
    } else {
        Standing::Ahead
    }
}

/// Stage the next lesson belongs to. 0 taken → lesson 1 → primary.
pub fn stage_by_key(key: &str) -> Option<&'static SchoolStage> {
    SCHOOL_STAGES.iter().find(|stage| stage.key == key)
}

pub fn stage_for_next_lesson(taken: u32) -> &'static SchoolStage {
    let lesson = taken + 1;
    SCHOOL_STAGES
        .iter()
        .find(|stage| stage.up_to.map(|up_to| lesson <= up_to).unwrap_or(true))
        .unwrap_or(&SCHOOL_STAGES[SCHOOL_STAGES.len() - 1])
}

/// A study session in progress, stored in `pig.activity`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StudyActivity {
    pub subject_key: String,
    pub stage_key: String,
    pub started_at: i64,
    pub ends_at: i64,
}

impl StudyActivity {
    pub fn start(
        subject: &'static Subject,
        stage: &'static SchoolStage,
        started_at: i64,
        duration_seconds: u64,
    ) -> Self {
        Self {
            subject_key: subject.key.to_string(),
            stage_key: stage.key.to_string(),
            started_at,
            ends_at: started_at + (duration_seconds.max(1) as i64) * 1_000,
        }
    }

    pub fn from_value(value: &Value) -> Option<Self> {
        if value.get("kind").and_then(Value::as_str) != Some("study") {
            return None;
        }
        let subject_key = value.get("key").and_then(Value::as_str)?;
        // Reject keys the school table does not know; the panel should not
        // display a session it cannot settle.
        subject_by_key(subject_key)?;
        let stage_key = value
            .get("stage")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let started_at = value.get("startedAt").and_then(Value::as_i64).unwrap_or(0);
        let ends_at = value.get("endsAt").and_then(Value::as_i64)?;
        Some(Self {
            subject_key: subject_key.to_string(),
            stage_key,
            started_at,
            ends_at,
        })
    }

    pub fn to_value(&self) -> Value {
        let subject = subject_by_key(&self.subject_key);
        json!({
            "kind": "study",
            "key": self.subject_key,
            "stage": self.stage_key,
            "label": subject.map(|subject| subject.label).unwrap_or(""),
            "emoji": subject.map(|subject| subject.emoji).unwrap_or(""),
            "startedAt": self.started_at,
            "endsAt": self.ends_at,
        })
    }

    pub fn seconds_left(&self, now_ms: i64) -> u64 {
        let remaining = (self.ends_at - now_ms).max(0) as u64;
        remaining.div_ceil(1_000)
    }

    pub fn is_due(&self, now_ms: i64) -> bool {
        now_ms >= self.ends_at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subject_table_matches_the_old_nine() {
        assert_eq!(SUBJECTS.len(), 9);
        assert_eq!(subject_by_key("chinese").unwrap().label, "语文");
        assert_eq!(subject_by_key("wushu").unwrap().primary_trait, "strong");
        assert!(subject_by_key("missing").is_none());
    }

    #[test]
    fn stage_boundaries_follow_the_old_curve() {
        assert_eq!(stage_for_next_lesson(0).key, "primary");
        assert_eq!(stage_for_next_lesson(8).key, "primary");
        assert_eq!(stage_for_next_lesson(9).key, "middle");
        assert_eq!(stage_for_next_lesson(19).key, "middle");
        assert_eq!(stage_for_next_lesson(20).key, "college");
        assert_eq!(stage_for_next_lesson(39).key, "college");
        assert_eq!(stage_for_next_lesson(40).key, "graduate");
        assert_eq!(stage_for_next_lesson(94).key, "graduate");
        assert_eq!(stage_for_next_lesson(95).key, "beyond");
    }
    #[test]
    fn standing_tracks_done_current_and_ahead() {
        let primary = stage_by_key("primary").unwrap();
        let middle = stage_by_key("middle").unwrap();
        assert_eq!(standing_for(0, primary), Standing::Current);
        assert_eq!(standing_for(12, primary), Standing::Done);
        assert_eq!(standing_for(12, middle), Standing::Current);
        assert_eq!(standing_for(0, middle), Standing::Ahead);
    }

    #[test]
    fn study_activity_round_trips() {
        let subject = subject_by_key("chinese").unwrap();
        let stage = stage_by_key("college").unwrap();
        let activity = StudyActivity::start(subject, stage, 1_000, 4);
        assert_eq!(activity.ends_at, 5_000);
        assert_eq!(activity.seconds_left(3_000), 2);
        assert!(!activity.is_due(4_999));
        assert!(activity.is_due(5_000));
        assert_eq!(
            StudyActivity::from_value(&activity.to_value()),
            Some(activity)
        );
    }
}
