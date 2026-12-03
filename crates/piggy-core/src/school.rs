//! School subjects and stage table, frozen from the old `data/school.js`.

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
}
