//! Desktop dialogue. The compact [text, personality keys] rows retain all 1,008
//! lines and their original tags from dsh-piggy cee4545, data/lines.js. Empty
//! tags are shared. The desktop also has happy, visitor and in-progress scenes.
//! The older mood-only API below remains available to the standalone scene.
use crate::profile::Personality;
use std::collections::{HashMap, VecDeque};
use std::sync::LazyLock;

type Lines = HashMap<&'static str, Vec<(&'static str, Vec<&'static str>)>>;
static SCRIPT: LazyLock<Lines> = LazyLock::new(|| {
    serde_json::from_str(include_str!("dialogue.json")).expect("bundled dialogue")
});

/// Short-term memory uses the original wording, before owner substitution.
#[derive(Default)]
pub struct Dialogue {
    recent: VecDeque<&'static str>,
}

impl Dialogue {
    pub fn say(
        &mut self,
        scene: &str,
        personality: Option<&Personality>,
        owner: &str,
        roll: usize,
    ) -> String {
        let lines = SCRIPT.get(scene).unwrap_or(&SCRIPT["idle"]);
        let mut personal = Vec::new();
        let mut common = Vec::new();
        for (text, keys) in lines {
            if keys.is_empty() {
                common.push(*text);
            } else if personality.is_some_and(|p| keys.contains(&p.key)) {
                personal.push(*text);
            }
        }
        // Prefer a personal line, occasionally giving shared lines a turn.
        // Exhaust fresh lines before reusing even the preferred ones.
        let mut pools = [&personal, &common];
        if roll % 4 == 3 {
            pools.reverse();
        }
        let text = pools
            .iter()
            .find_map(|pool| {
                let fresh: Vec<_> = pool
                    .iter()
                    .copied()
                    .filter(|t| !self.recent.contains(t))
                    .collect();
                (!fresh.is_empty()).then(|| fresh[roll % fresh.len()])
            })
            .or_else(|| {
                self.recent
                    .iter()
                    .find(|t| personal.contains(t) || common.contains(t))
                    .copied()
            })
            .unwrap_or("我在这儿陪你。");
        self.recent.push_back(text);
        if self.recent.len() > 3 {
            self.recent.pop_front();
        }
        text.replace("[主人]", if owner.is_empty() { "主人" } else { owner })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activity {
    Work,
    Study,
    Travel,
    Rest,
}

pub struct Situation {
    pub satiety: u8,
    pub happiness: u8,
    pub cleanliness: u8,
    pub health: u8,
    pub activity: Option<Activity>,
    pub hour: u8,
}

impl Situation {
    pub fn scene(&self, turn: usize) -> &'static str {
        if self.health <= 1 {
            return "sick";
        }
        if self.satiety < 30 {
            return "hungry";
        }
        if self.cleanliness < 30 {
            return "dirty";
        }
        if self.happiness < 30 {
            return "lonely";
        }
        if let Some(activity) = self.activity {
            return match activity {
                Activity::Work => "working",
                Activity::Study => "studying",
                Activity::Travel => "traveling",
                Activity::Rest => "tired",
            };
        }
        // A greeting on the first turn, then mix in mood and idle chatter.
        match turn % 4 {
            0 => match self.hour {
                5..=10 => "morning",
                11..=13 => "noon",
                14..=17 => "afternoon",
                18..=21 => "evening",
                22..=23 => "lateNight",
                _ => "deepNight",
            },
            2 if self.happiness >= 70 => "happy",
            _ => "idle",
        }
    }
}

pub fn event_scene(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "fed" => "eat",
        "bathed" => "bathe",
        "played" => "play",
        "petted" => "pet",
        "fished" => "fishCatch",
        "traveled" => "tripBack",
        "focused" => "pomodoroDone",
        "dressed" => "skin",
        "levelup" => "levelup",
        "visitor" => "visitor",
        "signIn" => "signIn",
        "gift" => "gift",
        "pigBirthday" => "pigBirthday",
        "workStart" => "workStart",
        "studyStart" => "studyStart",
        "tripStart" => "tripStart",
        "workDone" => "workDone",
        "study" => "study",
        "enter" => "enter",
        "poke" => "wake",
        _ => return None,
    })
}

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

#[cfg(test)]
mod selection_tests {
    use super::*;
    use crate::profile::{PERSONALITIES, personality_by_key};

    #[test]
    fn original_personality_tags_and_shared_lines_are_respected() {
        assert_eq!(SCRIPT.values().map(Vec::len).sum::<usize>(), 1049);
        for (_, tags) in SCRIPT.values().flatten() {
            assert!(tags.iter().all(|k| personality_by_key(k).is_some()));
        }
        for p in PERSONALITIES {
            let mut dialogue = Dialogue::default();
            let first = dialogue.say("idle", Some(p), "小明", 0);
            assert!(
                SCRIPT["idle"]
                    .iter()
                    .any(|(t, keys)| keys.contains(&p.key) && t.replace("[主人]", "小明") == first),
                "{}",
                p.key
            );
            assert_ne!(first, dialogue.say("idle", Some(p), "小明", 0));
            for scene in [
                "hungry", "pet", "eat", "bathe", "play", "signIn", "levelup", "visitor", "morning",
                "dirty", "sick", "enter",
            ] {
                for roll in 0..10 {
                    let text = dialogue.say(scene, Some(p), "小明", roll);
                    assert!(
                        SCRIPT[scene]
                            .iter()
                            .any(|(t, keys)| (keys.is_empty() || keys.contains(&p.key))
                                && t.replace("[主人]", "小明") == text),
                        "{} {scene} {text}",
                        p.key
                    );
                }
            }
        }
    }

    #[test]
    fn care_precedes_activity_time_and_happy_chatter() {
        let mut s = Situation {
            satiety: 15,
            happiness: 90,
            cleanliness: 15,
            health: 1,
            activity: None,
            hour: 7,
        };
        assert_eq!(s.scene(0), "sick");
        s.health = 4;
        assert_eq!(s.scene(1), "hungry");
        s.satiety = 99;
        assert_eq!(s.scene(2), "dirty");
        s.cleanliness = 99;
        assert_eq!(s.scene(0), "morning");
        assert_eq!(s.scene(2), "happy");
        s.hour = 23;
        assert_eq!(s.scene(0), "lateNight");
        for (activity, scene) in [
            (Activity::Travel, "traveling"),
            (Activity::Study, "studying"),
            (Activity::Work, "working"),
            (Activity::Rest, "tired"),
        ] {
            s.activity = Some(activity);
            assert_eq!(s.scene(1), scene);
        }
        s.happiness = 10;
        assert_eq!(s.scene(0), "lonely");
    }
}
