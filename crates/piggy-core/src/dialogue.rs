//! A tiny dialogue table used by the home speech bubble. This is deliberately
//! a skeleton: the future dialogue system can swap the source without changing
//! the panel call site.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    Hungry,
    Sad,
    Sick,
    Happy,
    Idle,
}

pub fn mood_for(satiety: u8, happiness: u8, health: u8) -> Mood {
    if health <= 1 {
        Mood::Sick
    } else if satiety < 20 {
        Mood::Hungry
    } else if happiness < 30 {
        Mood::Sad
    } else if happiness >= 70 {
        Mood::Happy
    } else {
        Mood::Idle
    }
}

pub fn lines(mood: Mood) -> &'static [&'static str] {
    match mood {
        Mood::Hungry => &[
            "肚子在叫了，能吃点东西吗？",
            "闻到饭香了……真的不能再忍了。",
            "先喂我一口，再聊别的。",
        ],
        Mood::Sad => &[
            "今天有点没精神，陪我待一会儿吧。",
            "心情低低的，想听你说句话。",
            "摸摸我，也许就会好一点。",
        ],
        Mood::Sick => &[
            "我好像不太舒服……",
            "头有点晕，想躺一会儿。",
            "别担心，我会慢慢好起来的。",
        ],
        Mood::Happy => &[
            "今天心情超好！",
            "我们去钓鱼吧，我感觉能钓到大的。",
            "和你在一起真开心。",
        ],
        Mood::Idle => &[
            "今天想做点什么呢？",
            "我在这儿，随时可以出发。",
            "要不要看看今天有什么新鲜事？",
        ],
    }
}

pub fn line_for(mood: Mood, index: usize) -> &'static str {
    let lines = lines(mood);
    lines[index % lines.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mood_boundaries_and_lines() {
        assert_eq!(mood_for(10, 50, 4), Mood::Hungry);
        assert_eq!(mood_for(50, 20, 4), Mood::Sad);
        assert_eq!(mood_for(50, 50, 1), Mood::Sick);
        assert_eq!(mood_for(50, 80, 4), Mood::Happy);
        assert_eq!(mood_for(50, 50, 4), Mood::Idle);
        for mood in [Mood::Hungry, Mood::Sad, Mood::Sick, Mood::Happy, Mood::Idle] {
            assert!(!lines(mood).is_empty());
            assert_eq!(line_for(mood, 0), lines(mood)[0]);
            assert_eq!(line_for(mood, 7), lines(mood)[1]);
        }
    }
}
