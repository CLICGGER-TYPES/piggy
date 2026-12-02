//! Resident-card static data: personality, zodiac, and life-stage labels.

/// One personality and its default voice lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Personality {
    pub key: &'static str,
    pub label: &'static str,
    pub emoji: &'static str,
    pub catchphrase: &'static str,
    pub motto: &'static str,
}

pub const PERSONALITIES: &[Personality] = &[
    Personality {
        key: "peppy",
        label: "元气",
        emoji: "🌟",
        catchphrase: "嘿嘿",
        motto: "今天也要元气满满！",
    },
    Personality {
        key: "lazy",
        label: "悠闲",
        emoji: "😴",
        catchphrase: "呼噜",
        motto: "能躺着，绝不坐着。",
    },
    Personality {
        key: "cranky",
        label: "傲娇",
        emoji: "😤",
        catchphrase: "哼",
        motto: "别惹我，除非你带了吃的。",
    },
    Personality {
        key: "sisterly",
        label: "贴心",
        emoji: "💁",
        catchphrase: "有我呢",
        motto: "有事找我，我罩着你。",
    },
    Personality {
        key: "snooty",
        label: "自恋",
        emoji: "💅",
        catchphrase: "啧啧",
        motto: "我是这片最可爱的猪。",
    },
    Personality {
        key: "normal",
        label: "温和",
        emoji: "🙂",
        catchphrase: "嗯嗯",
        motto: "平平淡淡才是真。",
    },
    Personality {
        key: "clingy",
        label: "黏人",
        emoji: "💕",
        catchphrase: "贴贴",
        motto: "位置挪近一点，喜欢也近一点。",
    },
    Personality {
        key: "shy",
        label: "害羞",
        emoji: "🌸",
        catchphrase: "那个",
        motto: "想靠近你，又怕你发现。",
    },
    Personality {
        key: "curious",
        label: "好奇",
        emoji: "🔎",
        catchphrase: "咦",
        motto: "今天会有什么新发现呢？",
    },
    Personality {
        key: "mischievous",
        label: "调皮",
        emoji: "🫧",
        catchphrase: "嘻嘻",
        motto: "一点点小捣蛋，很多很多喜欢。",
    },
    Personality {
        key: "goofy",
        label: "呆萌",
        emoji: "🍡",
        catchphrase: "唔",
        motto: "没想明白，也不耽误喜欢你。",
    },
    Personality {
        key: "earnest",
        label: "认真",
        emoji: "📚",
        catchphrase: "记好啦",
        motto: "答应你的事，我会认真记住。",
    },
];

pub fn personality_by_key(key: &str) -> Option<&'static Personality> {
    PERSONALITIES.iter().find(|entry| entry.key == key)
}

/// One zodiac sign's start date. The last matching entry for a month/day wins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Zodiac {
    pub month: u8,
    pub day: u8,
    pub label: &'static str,
    pub emoji: &'static str,
}

pub const ZODIAC: &[Zodiac] = &[
    Zodiac {
        month: 1,
        day: 20,
        label: "水瓶座",
        emoji: "♒",
    },
    Zodiac {
        month: 2,
        day: 19,
        label: "双鱼座",
        emoji: "♓",
    },
    Zodiac {
        month: 3,
        day: 21,
        label: "白羊座",
        emoji: "♈",
    },
    Zodiac {
        month: 4,
        day: 20,
        label: "金牛座",
        emoji: "♉",
    },
    Zodiac {
        month: 5,
        day: 21,
        label: "双子座",
        emoji: "♊",
    },
    Zodiac {
        month: 6,
        day: 22,
        label: "巨蟹座",
        emoji: "♋",
    },
    Zodiac {
        month: 7,
        day: 23,
        label: "狮子座",
        emoji: "♌",
    },
    Zodiac {
        month: 8,
        day: 23,
        label: "处女座",
        emoji: "♍",
    },
    Zodiac {
        month: 9,
        day: 23,
        label: "天秤座",
        emoji: "♎",
    },
    Zodiac {
        month: 10,
        day: 24,
        label: "天蝎座",
        emoji: "♏",
    },
    Zodiac {
        month: 11,
        day: 23,
        label: "射手座",
        emoji: "♐",
    },
    Zodiac {
        month: 12,
        day: 22,
        label: "摩羯座",
        emoji: "♑",
    },
];

pub fn zodiac_for(month: u8, day: u8) -> &'static Zodiac {
    let mut found = &ZODIAC[ZODIAC.len() - 1];
    for sign in ZODIAC {
        if month > sign.month || (month == sign.month && day >= sign.day) {
            found = sign;
        }
    }
    found
}

pub fn valid_birthday(month: u8, day: u8) -> bool {
    const DAYS: [u8; 12] = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    (1..=12).contains(&month) && day >= 1 && day <= DAYS[usize::from(month - 1)]
}

pub fn stage_label(key: &str) -> (&'static str, &'static str) {
    match key {
        "box" => ("纸盒", "📦"),
        "young" => ("青年猪", "🐖"),
        "middle" => ("成年猪", "🐖"),
        _ => ("幼年猪", "🐖"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn personality_table_is_complete() {
        assert_eq!(PERSONALITIES.len(), 12);
        assert_eq!(personality_by_key("peppy").unwrap().label, "元气");
        assert!(personality_by_key("unknown").is_none());
    }

    #[test]
    fn zodiac_boundaries_follow_the_old_table() {
        assert_eq!(zodiac_for(1, 19).label, "摩羯座");
        assert_eq!(zodiac_for(1, 20).label, "水瓶座");
        assert_eq!(zodiac_for(9, 23).label, "天秤座");
        assert_eq!(zodiac_for(12, 21).label, "射手座");
        assert_eq!(zodiac_for(12, 22).label, "摩羯座");
    }

    #[test]
    fn birthdays_are_validated() {
        assert!(valid_birthday(1, 31));
        assert!(valid_birthday(2, 29));
        assert!(!valid_birthday(2, 30));
        assert!(!valid_birthday(0, 1));
        assert!(!valid_birthday(13, 1));
    }

    #[test]
    fn stage_labels_match_old_names() {
        assert_eq!(stage_label("piglet"), ("幼年猪", "🐖"));
        assert_eq!(stage_label("young"), ("青年猪", "🐖"));
        assert_eq!(stage_label("middle"), ("成年猪", "🐖"));
        assert_eq!(stage_label("box"), ("纸盒", "📦"));
    }
}
