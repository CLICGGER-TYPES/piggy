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

/// Reaction shown by the desktop scene after a successful panel action.
pub fn event_line(kind: &str) -> Option<&'static str> {
    match kind {
        "fed" => Some("吃饱啦，谢谢你！"),
        "bathed" => Some("香喷喷的，舒服～"),
        "played" => Some("再玩一次嘛！"),
        "petted" => Some("摸摸头，最喜欢你了。"),
        "fished" => Some("这条鱼真不错，今晚加餐？"),
        "traveled" => Some("外面的世界好有趣！"),
        "sold" => Some("又攒了一笔，离目标更近啦。"),
        "focused" => Some("专注辛苦了，休息一下？"),
        "dressed" => Some("新衣服好看吗？"),
        _ => None,
    }
}

/// Local reply engine used when no external LLM adapter is configured.
/// Keep this deterministic and testable; the panel can swap it for a remote
/// engine later without changing the input UI.
pub fn reply_to(input: &str, mood: Mood) -> String {
    let text = input.to_lowercase();
    if text.contains("吃") || text.contains("饿") || text.contains("喂") || text.contains("hungry")
    {
        "听见啦，给我留一口就好。".to_string()
    } else if text.contains("喜欢")
        || text.contains("爱")
        || text.contains("想你")
        || text.contains("like")
    {
        "嘿嘿，我也喜欢你。".to_string()
    } else if text.contains("钓") || text.contains("鱼") || text.contains("fish") {
        "走吧，去河边试试手气。".to_string()
    } else if text.contains("累")
        || text.contains("睡")
        || text.contains("休息")
        || text.contains("tired")
    {
        "那我陪你安静待一会儿。".to_string()
    } else if text.contains("你好") || text.contains("嗨") {
        "你好呀，今天想做什么？".to_string()
    } else {
        match mood {
            Mood::Hungry => "先喂我一口，再慢慢说。".to_string(),
            Mood::Sad => "我在听，你继续说。".to_string(),
            Mood::Sick => "我有点没力气，但还是想听你说。".to_string(),
            Mood::Happy => "今天和你聊天真开心。".to_string(),
            Mood::Idle => "嗯嗯，我听着呢。".to_string(),
        }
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
        assert!(reply_to("你饿了吗", Mood::Idle).contains("留一口"));
        assert!(reply_to("我喜欢你", Mood::Idle).contains("喜欢"));
        assert!(reply_to("去钓鱼", Mood::Idle).contains("河边"));
        assert!(reply_to("fish", Mood::Idle).contains("河边"));
        assert_eq!(event_line("petted"), Some("摸摸头，最喜欢你了。"));
        assert_eq!(event_line("fished"), Some("这条鱼真不错，今晚加餐？"));
        assert_eq!(event_line("unknown"), None);
        assert!(!reply_to("随便说说", Mood::Sad).is_empty());
        for mood in [Mood::Hungry, Mood::Sad, Mood::Sick, Mood::Happy, Mood::Idle] {
            assert!(!lines(mood).is_empty());
            assert_eq!(line_for(mood, 0), lines(mood)[0]);
            assert_eq!(line_for(mood, 7), lines(mood)[1]);
        }
    }
}
