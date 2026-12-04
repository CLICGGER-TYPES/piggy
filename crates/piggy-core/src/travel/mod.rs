//! Travel destinations and souvenir catalogs, frozen from the old `data/travel.js`.

use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Souvenir {
    pub key: &'static str,
    pub emoji: &'static str,
    pub label: &'static str,
    pub rarity: &'static str,
    pub story: &'static str,
    pub price: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trip {
    pub key: &'static str,
    pub label: &'static str,
    pub emoji: &'static str,
    pub minutes: u32,
    pub cost: i64,
    pub happiness: i64,
    pub satiety: i64,
    pub souvenirs: &'static [Souvenir],
    pub requires: &'static str,
}

pub const TRIPS: &[Trip] = &[
    Trip {
        key: "park",
        label: "公园",
        emoji: "🌳",
        minutes: 15,
        cost: 15,
        happiness: 5,
        satiety: -3,
        souvenirs: &[
            Souvenir {
                key: "ginkgo",
                emoji: "🍃",
                label: "银杏叶",
                rarity: "common",
                story: "捡了一片扇子形状的银杏叶，回家夹进书里压平了。",
                price: 30,
            },
            Souvenir {
                key: "balloonstring",
                emoji: "🎈",
                label: "气球绳",
                rarity: "common",
                story: "气球飞走了，手里只剩一截绳子，舍不得扔。",
                price: 30,
            },
            Souvenir {
                key: "breadcrumbs",
                emoji: "🦆",
                label: "鸭子面包屑",
                rarity: "common",
                story: "口袋里还剩半包喂鸭子的面包屑，鸭子们追了一路。",
                price: 30,
            },
        ],
        requires: "",
    },
    Trip {
        key: "funfair",
        label: "游乐场",
        emoji: "🎡",
        minutes: 30,
        cost: 40,
        happiness: 8,
        satiety: -5,
        souvenirs: &[
            Souvenir {
                key: "carouselticket",
                emoji: "🎠",
                label: "木马票根",
                rarity: "common",
                story: "旋转木马的票根，转了三圈还想再坐一次。",
                price: 40,
            },
            Souvenir {
                key: "cottoncandy",
                emoji: "🍭",
                label: "棉花糖棍",
                rarity: "common",
                story: "棉花糖吃完了，小棍上还黏着一点甜。",
                price: 40,
            },
            Souvenir {
                key: "coasterphoto",
                emoji: "📸",
                label: "过山车照片",
                rarity: "rare",
                story: "冲下坡那一刻被拍了下来，嘴张得比脸还大。",
                price: 120,
            },
        ],
        requires: "",
    },
    Trip {
        key: "zoo",
        label: "动物园",
        emoji: "🦁",
        minutes: 45,
        cost: 50,
        happiness: 9,
        satiety: -6,
        souvenirs: &[
            Souvenir {
                key: "giraffesticker",
                emoji: "🦒",
                label: "长颈鹿贴纸",
                rarity: "common",
                story: "门口送的贴纸，长颈鹿的脖子一直印到了纸边外面。",
                price: 45,
            },
            Souvenir {
                key: "monkeypeanut",
                emoji: "🥜",
                label: "猴子分的花生",
                rarity: "common",
                story: "一只小猴子隔着栏杆递来一颗花生，好像在请客。",
                price: 45,
            },
            Souvenir {
                key: "pandacard",
                emoji: "🐼",
                label: "熊猫明信片",
                rarity: "rare",
                story: "等了一上午，熊猫只翻了个身。明信片上那只倒是一直醒着。",
                price: 150,
            },
        ],
        requires: "",
    },
    Trip {
        key: "suburb",
        label: "郊游",
        emoji: "🧺",
        minutes: 60,
        cost: 60,
        happiness: 10,
        satiety: -8,
        souvenirs: &[
            Souvenir {
                key: "clover",
                emoji: "🍀",
                label: "四叶草",
                rarity: "common",
                story: "在草堆里翻到一片四叶草，据说会带来好运。",
                price: 60,
            },
            Souvenir {
                key: "pinecone",
                emoji: "🌰",
                label: "松果",
                rarity: "common",
                story: "捡了一颗松果，捏起来有点扎手。",
                price: 60,
            },
            Souvenir {
                key: "wildflower",
                emoji: "🌼",
                label: "野花",
                rarity: "rare",
                story: "摘了一朵小野花，一路上都小心护着。",
                price: 320,
            },
        ],
        requires: "",
    },
    Trip {
        key: "aquarium",
        label: "海洋馆",
        emoji: "🐬",
        minutes: 90,
        cost: 150,
        happiness: 13,
        satiety: -12,
        souvenirs: &[
            Souvenir {
                key: "fishkeychain",
                emoji: "🐠",
                label: "鱼形钥匙扣",
                rarity: "common",
                story: "一按肚子就会亮的小鱼钥匙扣。",
                price: 60,
            },
            Souvenir {
                key: "coralmodel",
                emoji: "🪸",
                label: "珊瑚模型",
                rarity: "common",
                story: "玻璃柜里那片珊瑚的缩小版，颜色比真的还艳。",
                price: 60,
            },
            Souvenir {
                key: "dolphinsplash",
                emoji: "💦",
                label: "海豚的水花",
                rarity: "rare",
                story: "坐在第一排被海豚溅了一身水，衣服晾干了，笑还没停。",
                price: 320,
            },
        ],
        requires: "",
    },
    Trip {
        key: "bambooforest",
        label: "竹林",
        emoji: "🎋",
        minutes: 120,
        cost: 160,
        happiness: 14,
        satiety: -14,
        souvenirs: &[
            Souvenir {
                key: "bambooleaf",
                emoji: "🎋",
                label: "竹叶书签",
                rarity: "common",
                story: "风一吹整片竹林沙沙响，捡了片竹叶做书签。",
                price: 60,
            },
            Souvenir {
                key: "bambooshoot",
                emoji: "🌱",
                label: "竹笋",
                rarity: "common",
                story: "雨后冒出来的竹笋，好像比早上又高了一截。",
                price: 60,
            },
            Souvenir {
                key: "bambootea",
                emoji: "🍵",
                label: "竹筒茶",
                rarity: "rare",
                story: "用竹筒煮的茶，喝起来有股清清的竹子味。",
                price: 320,
            },
        ],
        requires: "",
    },
    Trip {
        key: "mountain",
        label: "名山大川",
        emoji: "🏔",
        minutes: 180,
        cost: 200,
        happiness: 16,
        satiety: -20,
        souvenirs: &[
            Souvenir {
                key: "cloudsea",
                emoji: "☁️",
                label: "云海照片",
                rarity: "common",
                story: "爬到半山腰回头看，云在脚底下走。",
                price: 60,
            },
            Souvenir {
                key: "stone",
                emoji: "🪨",
                label: "山石",
                rarity: "common",
                story: "从山涧里捡了块石头，摸起来凉凉的。",
                price: 60,
            },
            Souvenir {
                key: "bamboo",
                emoji: "🎍",
                label: "竹杖",
                rarity: "rare",
                story: "在竹林里挑了根直溜的竹子当拐杖，拄着它上了山顶。",
                price: 320,
            },
            Souvenir {
                key: "echo",
                emoji: "🏔",
                label: "山谷回声",
                rarity: "legend",
                story: "在山顶冲着对面喊了一嗓子，山谷把你的名字还了回来。",
                price: 1600,
            },
        ],
        requires: "",
    },
    Trip {
        key: "hotspring",
        label: "泡温泉",
        emoji: "♨️",
        minutes: 360,
        cost: 380,
        happiness: 20,
        satiety: -28,
        souvenirs: &[
            Souvenir {
                key: "towelmint",
                emoji: "🧺",
                label: "温泉毛巾",
                rarity: "common",
                story: "印着当地小图案的毛巾，闻起来有硫磺味。",
                price: 60,
            },
            Souvenir {
                key: "springegg",
                emoji: "🥚",
                label: "温泉蛋",
                rarity: "common",
                story: "在池边煮的蛋，蛋黄是半凝固的。",
                price: 60,
            },
            Souvenir {
                key: "omamori",
                emoji: "🧿",
                label: "平安符",
                rarity: "rare",
                story: "泡完汤求了个平安符，据说能防着点倒霉事。",
                price: 320,
            },
        ],
        requires: "",
    },
    Trip {
        key: "snowpeak",
        label: "雪山",
        emoji: "🏔",
        minutes: 300,
        cost: 500,
        happiness: 22,
        satiety: -34,
        souvenirs: &[
            Souvenir {
                key: "sled",
                emoji: "🛷",
                label: "小雪橇",
                rarity: "common",
                story: "山脚小店买的木头小雪橇，巴掌大，能摆在桌上。",
                price: 60,
            },
            Souvenir {
                key: "mittens",
                emoji: "🧤",
                label: "毛线手套",
                rarity: "common",
                story: "一副厚厚的手套，上面织着歪歪扭扭的雪人。",
                price: 60,
            },
            Souvenir {
                key: "skibadge",
                emoji: "⛷",
                label: "滑雪徽章",
                rarity: "rare",
                story: "摔了十几跤，终于一口气滑到了坡底，教练给了一枚徽章。",
                price: 320,
            },
            Souvenir {
                key: "snowsunrise",
                emoji: "🌄",
                label: "雪山日出",
                rarity: "legend",
                story: "天没亮就往上爬，到山顶时太阳刚好把雪照成了金色。",
                price: 1600,
            },
        ],
        requires: "",
    },
    Trip {
        key: "sea",
        label: "看海",
        emoji: "🌊",
        minutes: 480,
        cost: 620,
        happiness: 24,
        satiety: -42,
        souvenirs: &[
            Souvenir {
                key: "seasalt",
                emoji: "🧂",
                label: "海盐",
                rarity: "common",
                story: "在礁石坑里刮了点海盐，咸得发苦。",
                price: 60,
            },
            Souvenir {
                key: "starfish",
                emoji: "⭐",
                label: "海星",
                rarity: "common",
                story: "退潮时捡到一只海星，看完就放回水里了。",
                price: 60,
            },
            Souvenir {
                key: "shell",
                emoji: "🐚",
                label: "一枚海螺",
                rarity: "rare",
                story: "在海边捡到一枚海螺，贴在耳朵上能听见浪声。",
                price: 320,
            },
            Souvenir {
                key: "driftbottle",
                emoji: "🍾",
                label: "漂流瓶",
                rarity: "legend",
                story: "瓶子里有张潮湿的纸条，写着「你好，陌生人」。",
                price: 1600,
            },
        ],
        requires: "",
    },
    Trip {
        key: "desert",
        label: "沙漠",
        emoji: "🏜",
        minutes: 480,
        cost: 800,
        happiness: 26,
        satiety: -45,
        souvenirs: &[
            Souvenir {
                key: "sandbottle",
                emoji: "🫙",
                label: "一瓶沙子",
                rarity: "common",
                story: "装了一小瓶沙子，倒过来能听见细细的沙沙声。",
                price: 60,
            },
            Souvenir {
                key: "cactusflower",
                emoji: "🌵",
                label: "仙人掌花",
                rarity: "common",
                story: "仙人掌一年只开几天花，刚好被碰上了。",
                price: 60,
            },
            Souvenir {
                key: "camelbell",
                emoji: "🐫",
                label: "骆驼铃铛",
                rarity: "rare",
                story: "驼队的老铃铛，走起来叮当、叮当，听着路就不觉得远。",
                price: 320,
            },
            Souvenir {
                key: "desertstars",
                emoji: "🌠",
                label: "沙漠星空",
                rarity: "legend",
                story: "夜里一点灯都没有，星星多得像撒了一地的盐。",
                price: 1600,
            },
        ],
        requires: "",
    },
    Trip {
        key: "oldtown",
        label: "古镇",
        emoji: "🏮",
        minutes: 720,
        cost: 1100,
        happiness: 30,
        satiety: -50,
        souvenirs: &[
            Souvenir {
                key: "woodcut",
                emoji: "🪵",
                label: "木刻",
                rarity: "common",
                story: "巷口老师傅刻的小木牌，背面还有刀痕。",
                price: 60,
            },
            Souvenir {
                key: "lantern",
                emoji: "🏮",
                label: "小灯笼",
                rarity: "rare",
                story: "买了一盏纸灯笼，晚上提着一路走回客栈。",
                price: 320,
            },
            Souvenir {
                key: "teapot",
                emoji: "🫖",
                label: "紫砂壶",
                rarity: "legend",
                story: "在旧货摊上淘到的紫砂壶，壶底刻着一个看不清的年份。",
                price: 1600,
            },
        ],
        requires: "",
    },
    Trip {
        key: "abroad",
        label: "出国",
        emoji: "🌍",
        minutes: 1440,
        cost: 2000,
        happiness: 38,
        satiety: -80,
        souvenirs: &[
            Souvenir {
                key: "foreigncoin",
                emoji: "🪙",
                label: "外国硬币",
                rarity: "common",
                story: "找零收到一枚硬币，上面的字一个都不认识。",
                price: 60,
            },
            Souvenir {
                key: "stamp",
                emoji: "📮",
                label: "异国邮票",
                rarity: "rare",
                story: "在旧书摊上买了张盖过戳的邮票。",
                price: 320,
            },
            Souvenir {
                key: "postcard",
                emoji: "💌",
                label: "手写明信片",
                rarity: "rare",
                story: "给自己寄了一张明信片，上面写着「我很好，就是有点想你」。",
                price: 320,
            },
            Souvenir {
                key: "snowglobe",
                emoji: "🔮",
                label: "水晶球",
                rarity: "legend",
                story: "晃一晃，陌生的城市就会下雪。",
                price: 1600,
            },
        ],
        requires: "",
    },
    Trip {
        key: "aurora",
        label: "看极光",
        emoji: "🌌",
        minutes: 1440,
        cost: 3600,
        happiness: 44,
        satiety: -90,
        souvenirs: &[
            Souvenir {
                key: "polestone",
                emoji: "⛰",
                label: "极地石",
                rarity: "common",
                story: "从冻土上抠下来一块石头，冰得刺手。",
                price: 60,
            },
            Souvenir {
                key: "compass",
                emoji: "🧭",
                label: "老罗盘",
                rarity: "rare",
                story: "指针一直抖，最后还是能指回住的地方。",
                price: 320,
            },
            Souvenir {
                key: "icecrystal",
                emoji: "❄️",
                label: "冰晶",
                rarity: "rare",
                story: "接住了一片雪花，在掌心化成一小滴水。",
                price: 320,
            },
            Souvenir {
                key: "auroraphoto",
                emoji: "🌌",
                label: "极光照片",
                rarity: "legend",
                story: "守了三个晚上才等到的那一片绿光，快门按下去的时候手在抖。",
                price: 1600,
            },
        ],
        requires: "",
    },
    Trip {
        key: "spacestation",
        label: "太空站",
        emoji: "🚀",
        minutes: 1440,
        cost: 6000,
        happiness: 50,
        satiety: -95,
        souvenirs: &[
            Souvenir {
                key: "spacepen",
                emoji: "🖊",
                label: "太空笔",
                rarity: "common",
                story: "倒过来也能写字的笔，在失重的舱里试了好几遍。",
                price: 60,
            },
            Souvenir {
                key: "spaceicecream",
                emoji: "🍦",
                label: "太空冰淇淋",
                rarity: "common",
                story: "冻干的冰淇淋，咬起来咔嚓咔嚓的，永远不会化。",
                price: 60,
            },
            Souvenir {
                key: "earthphoto",
                emoji: "🌍",
                label: "地球照片",
                rarity: "rare",
                story: "从舷窗拍的地球，蓝得不像真的。找了半天，也没找到家在哪儿。",
                price: 320,
            },
            Souvenir {
                key: "meteorite",
                emoji: "☄️",
                label: "一小块陨石",
                rarity: "legend",
                story: "机械臂从舱外捡回来的一小块石头，比地球上所有的石头都老。",
                price: 1600,
            },
        ],
        requires: "当过宇航员",
    },
];

pub fn souvenir_by_key(key: &str) -> Option<(&'static Trip, &'static Souvenir)> {
    for trip in TRIPS {
        if let Some(entry) = trip.souvenirs.iter().find(|entry| entry.key == key) {
            return Some((trip, entry));
        }
    }
    None
}

pub fn best_rarity(trip: &Trip) -> &'static str {
    if trip.souvenirs.iter().any(|entry| entry.rarity == "legend") {
        "legend"
    } else if trip.souvenirs.iter().any(|entry| entry.rarity == "rare") {
        "rare"
    } else {
        "common"
    }
}

/// Pick one souvenir from this trip, weighted common 70 / rare 25 / legend 5.
pub fn pick_souvenir(trip: &Trip, seed: u64) -> &'static Souvenir {
    let mut x = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51afd7ed558ccd);
    x ^= x >> 33;
    let roll = (x % 100) as u8;
    let target = if roll < 70 {
        "common"
    } else if roll < 95 {
        "rare"
    } else {
        "legend"
    };
    let mut candidates: Vec<&'static Souvenir> = trip
        .souvenirs
        .iter()
        .filter(|entry| entry.rarity == target)
        .collect();
    if candidates.is_empty() {
        candidates = trip.souvenirs.iter().collect();
    }
    candidates[((x >> 8) as usize) % candidates.len()]
}

pub fn trip_by_key(key: &str) -> Option<&'static Trip> {
    TRIPS.iter().find(|trip| trip.key == key)
}

/// Amounts returned when a trip is recalled early. `happiness` is removed
/// from the pig (the trip had added it), `satiety` is restored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TripRefund {
    pub coins: i64,
    pub happiness: i64,
    pub satiety: i64,
}

fn proportional(amount: i64, remaining: i64, total: i64) -> i64 {
    if amount == 0 || remaining <= 0 {
        return 0;
    }
    let sign = amount.signum();
    let abs = amount.abs();
    sign * ((abs.saturating_mul(remaining) + total / 2) / total)
}

/// The trip currently in progress, as stored in `pig.activity`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TripActivity {
    pub key: String,
    pub label: String,
    pub emoji: String,
    pub minutes: u32,
    pub cost: i64,
    pub happiness: i64,
    pub satiety: i64,
    pub started_at: i64,
    pub ends_at: i64,
}

impl TripActivity {
    pub fn start(trip: &'static Trip, started_at: i64, duration_seconds: u64) -> Self {
        let duration_seconds = duration_seconds.max(1);
        let ends_at = started_at + (duration_seconds as i64) * 1000;
        Self {
            key: trip.key.to_string(),
            label: trip.label.to_string(),
            emoji: trip.emoji.to_string(),
            minutes: trip.minutes,
            cost: trip.cost,
            happiness: trip.happiness,
            satiety: trip.satiety,
            started_at,
            ends_at,
        }
    }

    /// Read an old or new `pig.activity`. Returns `None` for idle or non-trip
    /// activities, and tolerates saves that predate `endsAt`.
    pub fn from_value(value: &Value) -> Option<Self> {
        if value.get("kind").and_then(Value::as_str) != Some("trip") {
            return None;
        }
        let key = value.get("key").and_then(Value::as_str)?;
        let trip = trip_by_key(key)?;
        let started_at = value.get("startedAt").and_then(Value::as_i64).unwrap_or(0);
        let ends_at = value
            .get("endsAt")
            .and_then(Value::as_i64)
            .unwrap_or_else(|| started_at + i64::from(trip.minutes) * 60_000);
        if ends_at <= 0 {
            return None;
        }
        Some(Self {
            key: trip.key.to_string(),
            label: value
                .get("label")
                .and_then(Value::as_str)
                .unwrap_or(trip.label)
                .to_string(),
            emoji: value
                .get("emoji")
                .and_then(Value::as_str)
                .unwrap_or(trip.emoji)
                .to_string(),
            minutes: value
                .get("minutes")
                .and_then(Value::as_u64)
                .and_then(|minutes| u32::try_from(minutes).ok())
                .unwrap_or(trip.minutes),
            cost: value
                .get("cost")
                .and_then(Value::as_i64)
                .unwrap_or(trip.cost),
            happiness: value
                .get("happiness")
                .and_then(Value::as_i64)
                .unwrap_or(trip.happiness),
            satiety: value
                .get("satiety")
                .and_then(Value::as_i64)
                .unwrap_or(trip.satiety),
            started_at,
            ends_at,
        })
    }

    pub fn to_value(&self) -> Value {
        json!({
            "kind": "trip",
            "key": self.key,
            "label": self.label,
            "emoji": self.emoji,
            "minutes": self.minutes,
            "cost": self.cost,
            "happiness": self.happiness,
            "satiety": self.satiety,
            "startedAt": self.started_at,
            "endsAt": self.ends_at,
        })
    }

    /// Refund the unused share of the trip (full at departure, zero at
    /// arrival). The return values are deltas to apply to the current stats.
    pub fn recall_refund(&self, now_ms: i64) -> TripRefund {
        let total = (self.ends_at - self.started_at).max(1);
        let remaining = (self.ends_at - now_ms).clamp(0, total);
        TripRefund {
            coins: proportional(self.cost, remaining, total),
            happiness: proportional(self.happiness, remaining, total),
            satiety: proportional(-self.satiety, remaining, total),
        }
    }

    pub fn seconds_left(&self, now_ms: i64) -> u64 {
        let remaining = (self.ends_at - now_ms).max(0) as u64;
        remaining.div_ceil(1000)
    }

    pub fn is_due(&self, now_ms: i64) -> bool {
        now_ms >= self.ends_at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trip_and_souvenir_tables_match_the_old_data() {
        assert_eq!(TRIPS.len(), 15);
        assert_eq!(
            TRIPS.iter().map(|trip| trip.souvenirs.len()).sum::<usize>(),
            52
        );
        assert_eq!(TRIPS[0].souvenirs[0].key, "ginkgo");
        assert_eq!(TRIPS[0].souvenirs[0].price, 30);
        assert!(souvenir_by_key("shell").is_some());
    }

    #[test]
    fn picks_are_from_the_trip_catalog() {
        for seed in 0..20 {
            let pick = pick_souvenir(&TRIPS[0], seed);
            assert!(TRIPS[0].souvenirs.iter().any(|entry| entry.key == pick.key));
        }
    }

    #[test]
    fn recall_refund_is_proportional_to_unused_time() {
        let activity = TripActivity::start(&TRIPS[0], 0, 100);
        assert_eq!(
            activity.recall_refund(0),
            TripRefund {
                coins: 15,
                happiness: 5,
                satiety: 3
            }
        );
        assert_eq!(
            activity.recall_refund(50_000),
            TripRefund {
                coins: 8,
                happiness: 3,
                satiety: 2
            }
        );
        assert_eq!(activity.recall_refund(99_000), TripRefund::default());
        assert_eq!(activity.recall_refund(100_000), TripRefund::default());
        assert_eq!(activity.recall_refund(120_000), TripRefund::default());
    }

    #[test]
    fn trip_activity_round_trips_and_accepts_old_saves() {
        let activity = TripActivity::start(&TRIPS[0], 1_000, 4);
        assert_eq!(activity.ends_at, 5_000);
        assert_eq!(activity.seconds_left(3_000), 2);
        assert!(!activity.is_due(4_999));
        assert!(activity.is_due(5_000));
        assert_eq!(
            TripActivity::from_value(&activity.to_value()),
            Some(activity)
        );

        let legacy = json!({"kind": "trip", "key": "park", "startedAt": 0});
        let parsed = TripActivity::from_value(&legacy).unwrap();
        assert_eq!(parsed.label, "公园");
        assert_eq!(parsed.ends_at, 15 * 60_000);
        assert!(TripActivity::from_value(&json!({"kind": "work"})).is_none());
        assert!(TripActivity::from_value(&json!({})).is_none());
        assert!(
            TripActivity::from_value(&json!({"kind": "trip", "key": "unknown", "endsAt": 1}))
                .is_none()
        );
    }
}
