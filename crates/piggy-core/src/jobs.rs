//! Job table frozen from the old `data/jobs.js`.

use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Job {
    pub key: &'static str,
    pub label: &'static str,
    pub emoji: &'static str,
    pub trait_key: &'static str,
    pub minutes: u32,
    pub coins: i64,
    pub satiety: i64,
    pub cleanliness: i64,
    pub requirements: &'static str,
    pub level: u32,
    pub lessons: &'static [(&'static str, u32)],
    pub every: Option<u32>,
    pub any_of: Option<(u32, u32)>,
    pub certificate: Option<&'static str>,
}

pub const JOBS: &[Job] = &[
    Job {
        key: "bricks",
        label: "搬砖",
        emoji: "🧱",
        trait_key: "strong",
        minutes: 30,
        coins: 40,
        satiety: -6,
        cleanliness: -4,
        requirements: "Lv.1",
        level: 1,
        lessons: &[],
        every: None,
        any_of: None,
        certificate: None,
    },
    Job {
        key: "flyers",
        label: "发传单",
        emoji: "📄",
        trait_key: "charm",
        minutes: 30,
        coins: 40,
        satiety: -6,
        cleanliness: -4,
        requirements: "Lv.1",
        level: 1,
        lessons: &[],
        every: None,
        any_of: None,
        certificate: None,
    },
    Job {
        key: "dishes",
        label: "洗碗工",
        emoji: "🍽",
        trait_key: "strong",
        minutes: 30,
        coins: 45,
        satiety: -6,
        cleanliness: -4,
        requirements: "Lv.3",
        level: 3,
        lessons: &[],
        every: None,
        any_of: None,
        certificate: None,
    },
    Job {
        key: "delivery",
        label: "送外卖",
        emoji: "🛵",
        trait_key: "strong",
        minutes: 45,
        coins: 70,
        satiety: -8,
        cleanliness: -6,
        requirements: "Lv.5 · 体育 3 节",
        level: 5,
        lessons: &[("pe", 3)],
        every: None,
        any_of: None,
        certificate: None,
    },
    Job {
        key: "mason",
        label: "泥瓦工",
        emoji: "🧱",
        trait_key: "strong",
        minutes: 60,
        coins: 150,
        satiety: -15,
        cleanliness: -12,
        requirements: "Lv.3 · 劳技 9 节",
        level: 3,
        lessons: &[("labour", 9)],
        every: None,
        any_of: None,
        certificate: None,
    },
    Job {
        key: "cashier",
        label: "收银员",
        emoji: "🧾",
        trait_key: "intel",
        minutes: 60,
        coins: 150,
        satiety: -15,
        cleanliness: -12,
        requirements: "Lv.5 · 数学 9 节",
        level: 5,
        lessons: &[("mathematics", 9)],
        every: None,
        any_of: None,
        certificate: None,
    },
    Job {
        key: "florist",
        label: "花匠",
        emoji: "💐",
        trait_key: "charm",
        minutes: 60,
        coins: 160,
        satiety: -15,
        cleanliness: -12,
        requirements: "Lv.6 · 礼仪 9 节",
        level: 6,
        lessons: &[("manners", 9)],
        every: None,
        any_of: None,
        certificate: None,
    },
    Job {
        key: "carpenter",
        label: "木匠",
        emoji: "🪚",
        trait_key: "strong",
        minutes: 60,
        coins: 160,
        satiety: -15,
        cleanliness: -12,
        requirements: "Lv.6 · 劳技 9 节",
        level: 6,
        lessons: &[("labour", 9)],
        every: None,
        any_of: None,
        certificate: None,
    },
    Job {
        key: "courier",
        label: "快递员",
        emoji: "📦",
        trait_key: "strong",
        minutes: 60,
        coins: 170,
        satiety: -15,
        cleanliness: -12,
        requirements: "Lv.8 · 体育 9 节 · 武术 9 节",
        level: 8,
        lessons: &[("pe", 9), ("wushu", 9)],
        every: None,
        any_of: None,
        certificate: None,
    },
    Job {
        key: "gardener",
        label: "园丁",
        emoji: "🌳",
        trait_key: "charm",
        minutes: 60,
        coins: 180,
        satiety: -15,
        cleanliness: -12,
        requirements: "Lv.9 · 语文 9 节 · 艺术 9 节",
        level: 9,
        lessons: &[("chinese", 9), ("art", 9)],
        every: None,
        any_of: None,
        certificate: None,
    },
    Job {
        key: "guard",
        label: "保安",
        emoji: "🛡",
        trait_key: "strong",
        minutes: 60,
        coins: 180,
        satiety: -15,
        cleanliness: -12,
        requirements: "Lv.9 · 政治 9 节 · 武术 9 节",
        level: 9,
        lessons: &[("politics", 9), ("wushu", 9)],
        every: None,
        any_of: None,
        certificate: None,
    },
    Job {
        key: "actor",
        label: "演员",
        emoji: "🎭",
        trait_key: "charm",
        minutes: 60,
        coins: 180,
        satiety: -15,
        cleanliness: -12,
        requirements: "Lv.9 · 礼仪 9 节 · 劳技 9 节",
        level: 9,
        lessons: &[("manners", 9), ("labour", 9)],
        every: None,
        any_of: None,
        certificate: None,
    },
    Job {
        key: "chef",
        label: "厨师",
        emoji: "👨‍🍳",
        trait_key: "strong",
        minutes: 120,
        coins: 480,
        satiety: -18,
        cleanliness: -10,
        requirements: "Lv.12 · 劳技 20 节 · 礼仪 9 节",
        level: 12,
        lessons: &[("labour", 20), ("manners", 9)],
        every: None,
        any_of: None,
        certificate: None,
    },
    Job {
        key: "singer",
        label: "歌手",
        emoji: "🎤",
        trait_key: "charm",
        minutes: 120,
        coins: 500,
        satiety: -18,
        cleanliness: -10,
        requirements: "Lv.12 · 音乐 20 节",
        level: 12,
        lessons: &[("music", 20)],
        every: None,
        any_of: None,
        certificate: None,
    },
    Job {
        key: "lawyer",
        label: "律师",
        emoji: "⚖️",
        trait_key: "intel",
        minutes: 120,
        coins: 520,
        satiety: -18,
        cleanliness: -10,
        requirements: "Lv.12 · 政治 20 节",
        level: 12,
        lessons: &[("politics", 20)],
        every: None,
        any_of: None,
        certificate: None,
    },
    Job {
        key: "nurse",
        label: "护士",
        emoji: "💉",
        trait_key: "charm",
        minutes: 120,
        coins: 520,
        satiety: -18,
        cleanliness: -10,
        requirements: "Lv.14 · 语文 20 节 · 礼仪 20 节",
        level: 14,
        lessons: &[("chinese", 20), ("manners", 20)],
        every: None,
        any_of: None,
        certificate: None,
    },
    Job {
        key: "athlete",
        label: "运动员",
        emoji: "🏅",
        trait_key: "strong",
        minutes: 120,
        coins: 540,
        satiety: -18,
        cleanliness: -10,
        requirements: "Lv.14 · 体育 20 节 · 武术 20 节",
        level: 14,
        lessons: &[("pe", 20), ("wushu", 20)],
        every: None,
        any_of: None,
        certificate: None,
    },
    Job {
        key: "cartoonist",
        label: "漫画家",
        emoji: "✏️",
        trait_key: "charm",
        minutes: 120,
        coins: 560,
        satiety: -18,
        cleanliness: -10,
        requirements: "Lv.15 · 艺术 20 节 · 劳技 20 节",
        level: 15,
        lessons: &[("art", 20), ("labour", 20)],
        every: None,
        any_of: None,
        certificate: None,
    },
    Job {
        key: "police",
        label: "警察",
        emoji: "👮",
        trait_key: "strong",
        minutes: 120,
        coins: 560,
        satiety: -18,
        cleanliness: -10,
        requirements: "Lv.15 · 政治 20 节 · 武术 20 节",
        level: 15,
        lessons: &[("politics", 20), ("wushu", 20)],
        every: None,
        any_of: None,
        certificate: None,
    },
    Job {
        key: "songwriter",
        label: "词曲作者",
        emoji: "🎼",
        trait_key: "charm",
        minutes: 120,
        coins: 560,
        satiety: -18,
        cleanliness: -10,
        requirements: "Lv.15 · 语文 20 节 · 音乐 20 节",
        level: 15,
        lessons: &[("chinese", 20), ("music", 20)],
        every: None,
        any_of: None,
        certificate: None,
    },
    Job {
        key: "editor",
        label: "编辑",
        emoji: "📰",
        trait_key: "intel",
        minutes: 240,
        coins: 1500,
        satiety: -34,
        cleanliness: -26,
        requirements: "Lv.18 · 语文 40 节",
        level: 18,
        lessons: &[("chinese", 40)],
        every: None,
        any_of: None,
        certificate: None,
    },
    Job {
        key: "photographer",
        label: "摄影师",
        emoji: "📷",
        trait_key: "charm",
        minutes: 240,
        coins: 1600,
        satiety: -34,
        cleanliness: -26,
        requirements: "Lv.18 · 艺术 40 节 · 证书：摄影",
        level: 18,
        lessons: &[("art", 40)],
        every: None,
        any_of: None,
        certificate: Some("photography"),
    },
    Job {
        key: "coach",
        label: "教练",
        emoji: "🏋",
        trait_key: "strong",
        minutes: 240,
        coins: 1500,
        satiety: -34,
        cleanliness: -26,
        requirements: "Lv.20 · 体育 40 节 · 证书：健身",
        level: 20,
        lessons: &[("pe", 40)],
        every: None,
        any_of: None,
        certificate: Some("fitness"),
    },
    Job {
        key: "programmer",
        label: "程序员",
        emoji: "💻",
        trait_key: "intel",
        minutes: 240,
        coins: 1800,
        satiety: -34,
        cleanliness: -26,
        requirements: "Lv.22 · 数学 40 节 · 证书：编程",
        level: 22,
        lessons: &[("mathematics", 40)],
        every: None,
        any_of: None,
        certificate: Some("coding"),
    },
    Job {
        key: "dancer",
        label: "舞蹈家",
        emoji: "💃",
        trait_key: "charm",
        minutes: 240,
        coins: 1800,
        satiety: -34,
        cleanliness: -26,
        requirements: "Lv.22 · 音乐 40 节 · 体育 40 节 · 证书：舞蹈",
        level: 22,
        lessons: &[("music", 40), ("pe", 40)],
        every: None,
        any_of: None,
        certificate: Some("dancing"),
    },
    Job {
        key: "architect",
        label: "建筑师",
        emoji: "📐",
        trait_key: "intel",
        minutes: 240,
        coins: 1800,
        satiety: -34,
        cleanliness: -26,
        requirements: "Lv.24 · 艺术 40 节 · 数学 40 节",
        level: 24,
        lessons: &[("art", 40), ("mathematics", 40)],
        every: None,
        any_of: None,
        certificate: None,
    },
    Job {
        key: "doctor",
        label: "医生",
        emoji: "🩺",
        trait_key: "intel",
        minutes: 240,
        coins: 2000,
        satiety: -34,
        cleanliness: -26,
        requirements: "Lv.26 · 语文 40 节 · 数学 40 节 · 政治 20 节",
        level: 26,
        lessons: &[("chinese", 40), ("mathematics", 40), ("politics", 20)],
        every: None,
        any_of: None,
        certificate: None,
    },
    Job {
        key: "scientist",
        label: "科研人员",
        emoji: "🔬",
        trait_key: "intel",
        minutes: 480,
        coins: 4800,
        satiety: -60,
        cleanliness: -40,
        requirements: "Lv.30 · 语文 40 节 · 数学 40 节 · 艺术 40 节 · 体育 40 节",
        level: 30,
        lessons: &[
            ("chinese", 40),
            ("mathematics", 40),
            ("art", 40),
            ("pe", 40),
        ],
        every: None,
        any_of: None,
        certificate: None,
    },
    Job {
        key: "official",
        label: "公务员",
        emoji: "🏛",
        trait_key: "intel",
        minutes: 480,
        coins: 5200,
        satiety: -60,
        cleanliness: -40,
        requirements: "Lv.35 · 九门各 40 节",
        level: 35,
        lessons: &[],
        every: Some(40),
        any_of: None,
        certificate: None,
    },
    Job {
        key: "professor",
        label: "大学教授",
        emoji: "👨‍🏫",
        trait_key: "intel",
        minutes: 480,
        coins: 5600,
        satiety: -60,
        cleanliness: -40,
        requirements: "Lv.40 · 任意 3 门各 95 节",
        level: 40,
        lessons: &[],
        every: None,
        any_of: Some((3, 95)),
        certificate: None,
    },
    Job {
        key: "star",
        label: "明星",
        emoji: "🌟",
        trait_key: "charm",
        minutes: 480,
        coins: 6000,
        satiety: -60,
        cleanliness: -40,
        requirements: "Lv.40 · 音乐 95 节 · 礼仪 95 节 · 艺术 40 节",
        level: 40,
        lessons: &[("music", 95), ("manners", 95), ("art", 40)],
        every: None,
        any_of: None,
        certificate: None,
    },
    Job {
        key: "astronaut",
        label: "宇航员",
        emoji: "🚀",
        trait_key: "strong",
        minutes: 480,
        coins: 6400,
        satiety: -60,
        cleanliness: -40,
        requirements: "Lv.45 · 数学 95 节 · 体育 95 节 · 武术 40 节",
        level: 45,
        lessons: &[("mathematics", 95), ("pe", 95), ("wushu", 40)],
        every: None,
        any_of: None,
        certificate: None,
    },
    Job {
        key: "ceo",
        label: "总裁",
        emoji: "💼",
        trait_key: "intel",
        minutes: 480,
        coins: 8000,
        satiety: -60,
        cleanliness: -40,
        requirements: "Lv.50 · 数学 95 节 · 语文 95 节 · 礼仪 95 节 · 政治 40 节",
        level: 50,
        lessons: &[
            ("mathematics", 95),
            ("chinese", 95),
            ("manners", 95),
            ("politics", 40),
        ],
        every: None,
        any_of: None,
        certificate: None,
    },
];

pub fn trait_label(key: &str) -> &'static str {
    match key {
        "intel" => "智力",
        "charm" => "魅力",
        "strong" => "武力",
        _ => "属性",
    }
}

pub fn job_by_key(key: &str) -> Option<&'static Job> {
    JOBS.iter().find(|job| job.key == key)
}

/// A shift in progress, stored in `pig.activity`.
#[derive(Debug, Clone, PartialEq)]
pub struct WorkActivity {
    pub job_key: String,
    pub started_at: i64,
    pub ends_at: i64,
    /// 1.0 for a full shift, <1 for the 10-minute short shift.
    pub share: f64,
}

impl WorkActivity {
    pub fn start(job: &'static Job, started_at: i64, duration_seconds: u64) -> Self {
        Self::start_share(job, started_at, duration_seconds, 1.0)
    }

    pub fn start_share(
        job: &'static Job,
        started_at: i64,
        duration_seconds: u64,
        share: f64,
    ) -> Self {
        Self {
            job_key: job.key.to_string(),
            started_at,
            ends_at: started_at + (duration_seconds.max(1) as i64) * 1_000,
            share: share.clamp(0.01, 1.0),
        }
    }

    pub fn from_value(value: &Value) -> Option<Self> {
        if value.get("kind").and_then(Value::as_str) != Some("work") {
            return None;
        }
        let job_key = value.get("key").and_then(Value::as_str)?;
        job_by_key(job_key)?;
        Some(Self {
            job_key: job_key.to_string(),
            started_at: value.get("startedAt").and_then(Value::as_i64).unwrap_or(0),
            ends_at: value.get("endsAt").and_then(Value::as_i64)?,
            share: value
                .get("share")
                .and_then(Value::as_f64)
                .unwrap_or(1.0)
                .clamp(0.01, 1.0),
        })
    }

    pub fn to_value(&self) -> Value {
        let job = job_by_key(&self.job_key);
        json!({
            "kind": "work",
            "key": self.job_key,
            "label": job.map(|job| job.label).unwrap_or(""),
            "emoji": job.map(|job| job.emoji).unwrap_or(""),
            "minutes": job.map(|job| job.minutes).unwrap_or(0),
            "startedAt": self.started_at,
            "endsAt": self.ends_at,
            "share": self.share,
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
    fn job_table_matches_the_old_33() {
        assert_eq!(JOBS.len(), 33);
        assert_eq!(JOBS[0].key, "bricks");
        assert_eq!(JOBS[0].coins, 40);
        assert_eq!(JOBS[0].level, 1);
        assert!(JOBS.iter().any(|job| job.trait_key == "intel"));
        let chef = JOBS.iter().find(|job| job.key == "chef").unwrap();
        assert_eq!(chef.lessons, &[("labour", 20), ("manners", 9)]);
        assert_eq!(
            JOBS.iter()
                .find(|job| job.key == "editor")
                .unwrap()
                .certificate,
            None
        );
    }
    #[test]
    fn work_activity_round_trips() {
        let job = job_by_key("bricks").unwrap();
        let activity = WorkActivity::start(job, 1_000, 4);
        assert_eq!(activity.ends_at, 5_000);
        assert_eq!(activity.seconds_left(3_000), 2);
        assert!(!activity.is_due(4_999));
        assert!(activity.is_due(5_000));
        assert_eq!(
            WorkActivity::from_value(&activity.to_value()),
            Some(activity)
        );
        assert!(job_by_key("missing").is_none());
    }
}
