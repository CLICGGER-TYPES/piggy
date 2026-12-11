//! B1 life-domain port from the old Electron client: memories, daily sign-in,
//! online gifts, birthday, illness/medicine/death/revive, egg/hatch/adopt, and
//! forms (crown). Pure JSON mutation; time and random rolls are injected.

use serde_json::{Map, Value, json};

use crate::items::item_by_key;
use crate::profile::personality_by_key;
use crate::save::NativeSave;

pub const MEMORY_LIMIT: usize = 8;
pub const OWNER_NAME_DEFAULT: &str = "主人";
pub const OWNER_NAME_MAX: usize = 12;
pub const PET_NAME_MAX: usize = 5;
pub const SIGN_IN_CYCLE: usize = 7;
pub const GIFT_UNCLAIMED_MAX: i64 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DailyReward {
    pub coins: i64,
    pub items: &'static [(&'static str, i64)],
}

pub const SIGN_IN_REWARDS: [DailyReward; SIGN_IN_CYCLE] = [
    DailyReward {
        coins: 0,
        items: &[("apple", 3), ("soap", 2)],
    },
    DailyReward {
        coins: 100,
        items: &[],
    },
    DailyReward {
        coins: 0,
        items: &[("rice", 2), ("plush", 1)],
    },
    DailyReward {
        coins: 0,
        items: &[
            ("banlangen", 1),
            ("xiaoshipian", 1),
            ("pipa-syrup", 1),
            ("bubble", 2),
        ],
    },
    DailyReward {
        coins: 200,
        items: &[("skewer", 2)],
    },
    DailyReward {
        coins: 0,
        items: &[("baicaodan", 1)],
    },
    DailyReward {
        coins: 0,
        items: &[("soul", 1), ("feast", 2)],
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IllnessStage {
    pub name: &'static str,
    pub cure_key: &'static str,
    pub cure_label: &'static str,
    pub cure_emoji: &'static str,
    pub tier: u8,
    pub price: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IllnessChain {
    pub key: &'static str,
    pub name: &'static str,
    pub emoji: &'static str,
    pub stages: [IllnessStage; 4],
}

const fn stage(
    name: &'static str,
    cure_key: &'static str,
    cure_label: &'static str,
    cure_emoji: &'static str,
    tier: u8,
) -> IllnessStage {
    IllnessStage {
        name,
        cure_key,
        cure_label,
        cure_emoji,
        tier,
        price: [30, 70, 140, 260][(tier - 1) as usize],
    }
}

pub const ILLNESS_CHAINS: [IllnessChain; 5] = [
    IllnessChain {
        key: "cold",
        name: "感冒",
        emoji: "🤧",
        stages: [
            stage("感冒", "banlangen", "板蓝根", "🌿", 1),
            stage("发烧", "tuishaoyao", "退烧药", "💊", 2),
            stage("重感冒", "yinqiaowan", "银翘丸", "🟤", 3),
            stage("肺炎", "jinse-xiaoyan", "金色消炎水", "🧪", 4),
        ],
    },
    IllnessChain {
        key: "cough",
        name: "咳嗽",
        emoji: "😷",
        stages: [
            stage("咳嗽", "pipa-syrup", "枇杷糖浆", "🍯", 1),
            stage("支气管炎", "gancaoji", "甘草剂", "🌾", 2),
            stage("哮喘", "dingchuanwan", "定喘丸", "⚪", 3),
            stage("肺结核", "tongfengsan", "通风散", "🫙", 4),
        ],
    },
    IllnessChain {
        key: "stomach",
        name: "肠胃",
        emoji: "🤢",
        stages: [
            stage("肚子胀", "xiaoshipian", "消食片", "💊", 1),
            stage("胃炎", "lanse-xiaoyan", "蓝色消炎水", "🧪", 2),
            stage("胃溃疡", "longdancao", "龙胆草", "🌱", 3),
            stage("胃癌", "xianrentang", "仙人汤", "🍵", 4),
        ],
    },
    IllnessChain {
        key: "dizzy",
        name: "头晕",
        emoji: "😵",
        stages: [
            stage("头晕", "qingliangyou", "清凉油", "🟢", 1),
            stage("偏头痛", "zhitongpian", "止痛片", "💊", 2),
            stage("神经衰弱", "pupu-shenshui", "噗噗神水", "🫧", 3),
            stage("心力衰竭", "heshouwu", "何首乌", "🥔", 4),
        ],
    },
    IllnessChain {
        key: "skin",
        name: "皮肤",
        emoji: "🩹",
        stages: [
            stage("瘙痒", "runfulu", "润肤露", "🧴", 1),
            stage("干裂", "bohe-you", "薄荷油", "🍃", 2),
            stage("溃疡", "shengjigao", "生肌膏", "🩹", 3),
            stage("感染", "chashu-you", "茶树油", "🌳", 4),
        ],
    },
];

const STAGE_MS: [i64; 4] = [86_400_000, 129_600_000, 172_800_000, 259_200_000];
const STAGE_HEALTH: [i64; 4] = [4, 3, 2, 1];
const SELF_HEAL: [f64; 4] = [0.25, 0.12, 0.05, 0.0];
const DOCTOR_MARKUP: f64 = 1.5;
pub const CRITICAL_DOCTOR_BASE: i64 = 390;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifeError {
    Absent,
    Dead,
    NotDead,
    Box,
    NotSick,
    WrongMedicine,
    Empty,
    TooLong,
    Unknown,
    Poor,
    BadDate,
    Signed,
    NoGift,
}

impl LifeError {
    pub fn zh(self) -> &'static str {
        match self {
            Self::Absent => "没有这只小猪",
            Self::Dead => "小猪已经不在了",
            Self::NotDead => "小猪还活着",
            Self::Box => "纸盒还没打开",
            Self::NotSick => "小猪没有生病",
            Self::WrongMedicine => "吃错药了，病情加重",
            Self::Empty => "背包里没有这个",
            Self::TooLong => "名字太长了",
            Self::Unknown => "不认识这个选项",
            Self::Poor => "金币不够",
            Self::BadDate => "日期不合法",
            Self::Signed => "今天已经签过了",
            Self::NoGift => "没有可领的礼包",
        }
    }
}

fn pig(save: &NativeSave) -> Result<&Map<String, Value>, LifeError> {
    save.pig.as_object().ok_or(LifeError::Absent)
}

fn pig_mut(save: &mut NativeSave) -> Result<&mut Map<String, Value>, LifeError> {
    save.pig.as_object_mut().ok_or(LifeError::Absent)
}

fn owner_mut(save: &mut NativeSave) -> Result<&mut Map<String, Value>, LifeError> {
    save.owner.as_object_mut().ok_or(LifeError::Absent)
}

fn num(map: &Map<String, Value>, key: &str) -> i64 {
    map.get(key).and_then(Value::as_i64).unwrap_or(0)
}

/// Ensure every B1 field exists without overwriting valid old data.
pub fn migrate(save: &mut NativeSave) {
    let pig = save.pig.as_object_mut().expect("pig object");
    pig.entry("hatched").or_insert(json!(true));
    // An explicit box stage from an old save must stay a box.
    if pig.get("stage").and_then(Value::as_str) == Some("box") {
        pig.insert("hatched".into(), json!(false));
    }
    pig.entry("dead").or_insert(json!(false));
    if pig.get("dead").and_then(Value::as_bool) == Some(true) {
        pig.insert("health".into(), json!(0));
    }
    pig.entry("form").or_insert(Value::Null);
    pig.entry("profileEdits").or_insert(json!(1));
    pig.entry("worn").or_insert(json!([]));
    pig.entry("cakeDay").or_insert(Value::Null);
    pig.entry("memories").or_insert(json!([]));
    let memories: Vec<String> = pig
        .get("memories")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .filter(|row| !row.trim().is_empty())
                .collect()
        })
        .unwrap_or_default();
    let keep = memories.len().saturating_sub(MEMORY_LIMIT);
    pig.insert("memories".into(), json!(memories[keep..].to_vec()));
    let dialogue = pig.entry("dialogue").or_insert_with(|| json!({}));
    if let Some(object) = dialogue.as_object_mut() {
        object
            .entry("ownerName")
            .or_insert(json!(OWNER_NAME_DEFAULT));
        object.entry("quiet").or_insert(json!(false));
    } else {
        *dialogue = json!({"ownerName": OWNER_NAME_DEFAULT, "quiet": false});
    }
    let owner = save.owner.as_object_mut().expect("owner object");
    let daily = owner.entry("daily").or_insert_with(|| json!({}));
    if !daily.is_object() {
        *daily = json!({});
    }
    if let Some(daily) = daily.as_object_mut() {
        let sign = daily.entry("signIn").or_insert_with(|| json!({}));
        if !sign.is_object() {
            *sign = json!({});
        }
        if let Some(sign) = sign.as_object_mut() {
            sign.entry("lastDay").or_insert(Value::Null);
            sign.entry("index").or_insert(json!(0));
            sign.entry("total").or_insert(json!(0));
            sign.entry("cycle7").or_insert(json!(true));
        }
        let online = daily.entry("online").or_insert_with(|| json!({}));
        if !online.is_object() {
            *online = json!({});
        }
        if let Some(online) = online.as_object_mut() {
            online.entry("day").or_insert(Value::Null);
            online.entry("onlineMs").or_insert(json!(0));
            online.entry("given").or_insert(json!(0));
            online.entry("unclaimed").or_insert(json!(0));
        }
        // A pre-cycle7 save at day 8..12 starts over at day 1.
        if let Some(sign) = daily.get_mut("signIn").and_then(Value::as_object_mut)
            && sign.get("cycle7").and_then(Value::as_bool) != Some(true)
        {
            let index = sign.get("index").and_then(Value::as_i64).unwrap_or(0);
            if index >= SIGN_IN_CYCLE as i64 {
                sign.insert("index".into(), json!(0));
            }
            sign.insert("cycle7".into(), json!(true));
        }
    }
    owner.entry("stats").or_insert_with(|| json!({}));
    crate::achievements::ensure(save);
    crate::achievements::settle_quiet(save, 0);
}

pub fn hatched(save: &NativeSave) -> bool {
    pig(save)
        .ok()
        .and_then(|p| p.get("hatched"))
        .and_then(Value::as_bool)
        .unwrap_or(true)
}

pub fn dead(save: &NativeSave) -> bool {
    pig(save)
        .ok()
        .and_then(|p| p.get("dead"))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

pub fn memories(save: &NativeSave) -> Vec<String> {
    pig(save)
        .ok()
        .and_then(|p| p.get("memories"))
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

fn clock_label(now_ms: i64) -> String {
    let minutes = (now_ms / 60_000).rem_euclid(24 * 60);
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

/// Record a dex acquisition, keeping the first timestamp and adding the count.
pub fn record_dex(save: &mut NativeSave, section: &str, key: &str, now_ms: i64) {
    let Some(owner) = save.owner.as_object_mut() else {
        return;
    };
    let dex = owner
        .entry("dex")
        .or_insert_with(|| json!({"forms":{},"skins":{},"fish":{},"items":{},"souvenirs":{}}));
    let Some(dex) = dex.as_object_mut() else {
        return;
    };
    let section = dex.entry(section).or_insert_with(|| json!({}));
    let Some(section) = section.as_object_mut() else {
        return;
    };
    let record = section
        .entry(key)
        .or_insert_with(|| json!({"firstAt":now_ms,"count":0}));
    let count = record.get("count").and_then(Value::as_i64).unwrap_or(0) + 1;
    let first_at = record
        .get("firstAt")
        .and_then(Value::as_i64)
        .unwrap_or(now_ms);
    *record = json!({"firstAt": first_at, "count": count});
}

/// Add to a pig generation counter used by achievements and forms.
pub fn bump_stat(save: &mut NativeSave, key: &str, amount: i64) {
    let Some(pig) = save.pig.as_object_mut() else {
        return;
    };
    let stats = pig.entry("stats").or_insert_with(|| json!({}));
    if let Some(stats) = stats.as_object_mut() {
        let current = stats.get(key).and_then(Value::as_i64).unwrap_or(0);
        stats.insert(key.to_string(), json!(current + amount));
    }
}

pub fn remember(save: &mut NativeSave, text: &str, now_ms: i64) -> Result<(), LifeError> {
    let pig = pig_mut(save)?;
    let mut rows: Vec<String> = pig
        .get("memories")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    rows.push(format!("[{}] {}", clock_label(now_ms), text));
    let keep = rows.len().saturating_sub(MEMORY_LIMIT);
    pig.insert("memories".into(), json!(rows[keep..].to_vec()));
    Ok(())
}

pub fn owner_name(save: &NativeSave) -> String {
    pig(save)
        .ok()
        .and_then(|p| p.get("dialogue"))
        .and_then(|d| d.get("ownerName"))
        .and_then(Value::as_str)
        .unwrap_or(OWNER_NAME_DEFAULT)
        .to_string()
}

pub fn set_owner_name(save: &mut NativeSave, raw: &str) -> Result<String, LifeError> {
    let name: String = raw.trim().chars().take(OWNER_NAME_MAX).collect();
    if name.is_empty() {
        return Err(LifeError::Empty);
    }
    let pig = pig_mut(save)?;
    let dialogue = pig.entry("dialogue").or_insert_with(|| json!({}));
    if !dialogue.is_object() {
        *dialogue = json!({});
    }
    dialogue
        .as_object_mut()
        .unwrap()
        .insert("ownerName".into(), json!(name));
    Ok(name)
}

pub fn set_pet_name(save: &mut NativeSave, raw: &str) -> Result<String, LifeError> {
    let name: String = raw.trim().chars().take(PET_NAME_MAX).collect();
    if name.is_empty() {
        return Err(LifeError::Empty);
    }
    pig_mut(save)?.insert("name".into(), json!(name));
    Ok(name)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProfileEdit {
    pub personality: Option<&'static str>,
    pub month: Option<u8>,
    pub day: Option<u8>,
}

pub fn edit_profile(save: &mut NativeSave, edit: ProfileEdit) -> Result<(), LifeError> {
    let next = match edit.personality {
        Some(key) => Some(personality_by_key(key).ok_or(LifeError::Unknown)?),
        None => None,
    };
    if let (Some(month), Some(day)) = (edit.month, edit.day)
        && !valid_birthday(month, day)
    {
        return Err(LifeError::BadDate);
    }
    if next.is_none() && (edit.month.is_none() || edit.day.is_none()) {
        return Err(LifeError::Empty);
    }
    let pig = pig_mut(save)?;
    if let Some(next) = next {
        let old = pig
            .get("personality")
            .and_then(Value::as_str)
            .and_then(personality_by_key);
        let catchphrase = pig
            .get("catchphrase")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let motto = pig
            .get("motto")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if old.is_none() || catchphrase == old.unwrap().catchphrase {
            pig.insert("catchphrase".into(), json!(next.catchphrase));
        }
        if old.is_none() || motto == old.unwrap().motto {
            pig.insert("motto".into(), json!(next.motto));
        }
        pig.insert("personality".into(), json!(next.key));
    }
    if let (Some(month), Some(day)) = (edit.month, edit.day) {
        pig.insert("birthday".into(), json!({"month": month, "day": day}));
    }
    Ok(())
}

fn valid_birthday(month: u8, day: u8) -> bool {
    let days = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    (1..=12).contains(&month) && day >= 1 && day <= days[(month - 1) as usize]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DailyView {
    pub can_sign_in: bool,
    pub day: u8,
    pub total: i64,
    pub unclaimed: i64,
    pub online_minutes: i64,
}

pub fn daily_view(save: &NativeSave, day_key: &str) -> DailyView {
    let daily = save.owner.get("daily");
    let sign = daily.and_then(|d| d.get("signIn"));
    let index = sign
        .and_then(|s| s.get("index"))
        .and_then(Value::as_i64)
        .unwrap_or(0);
    let last = sign.and_then(|s| s.get("lastDay")).and_then(Value::as_str);
    let online = daily.and_then(|d| d.get("online"));
    DailyView {
        can_sign_in: last != Some(day_key),
        day: (index.rem_euclid(SIGN_IN_CYCLE as i64) + 1) as u8,
        total: sign
            .and_then(|s| s.get("total"))
            .and_then(Value::as_i64)
            .unwrap_or(0),
        unclaimed: online
            .and_then(|o| o.get("unclaimed"))
            .and_then(Value::as_i64)
            .unwrap_or(0),
        online_minutes: online
            .and_then(|o| o.get("onlineMs"))
            .and_then(Value::as_i64)
            .unwrap_or(0)
            / 60_000,
    }
}

fn grant(save: &mut NativeSave, reward: DailyReward) {
    let owner = save.owner.as_object_mut().expect("owner");
    if reward.coins > 0 {
        let coins = owner.get("coins").and_then(Value::as_i64).unwrap_or(0);
        owner.insert("coins".into(), json!(coins + reward.coins));
    }
    let inv = owner.entry("inventory").or_insert_with(|| json!({}));
    if let Some(inv) = inv.as_object_mut() {
        for (key, count) in reward.items {
            let have = inv.get(*key).and_then(Value::as_i64).unwrap_or(0);
            inv.insert((*key).into(), json!(have + count));
        }
    }
}

pub fn sign_in(save: &mut NativeSave, day_key: &str) -> Result<String, LifeError> {
    let current = daily_view(save, day_key);
    if !current.can_sign_in {
        return Err(LifeError::Signed);
    }
    let index = (current.day as usize - 1) % SIGN_IN_CYCLE;
    let reward = SIGN_IN_REWARDS[index];
    grant(save, reward);
    let owner = owner_mut(save)?;
    let daily = owner.entry("daily").or_insert_with(|| json!({}));
    if !daily.is_object() {
        *daily = json!({});
    }
    let sign = daily
        .as_object_mut()
        .unwrap()
        .entry("signIn")
        .or_insert_with(|| json!({}));
    if !sign.is_object() {
        *sign = json!({});
    }
    let sign = sign.as_object_mut().unwrap();
    sign.insert("lastDay".into(), json!(day_key));
    sign.insert("index".into(), json!((index + 1) % SIGN_IN_CYCLE));
    let total = sign.get("total").and_then(Value::as_i64).unwrap_or(0) + 1;
    sign.insert("total".into(), json!(total));
    sign.insert("cycle7".into(), json!(true));
    let mut parts = Vec::new();
    if reward.coins > 0 {
        parts.push(format!("🪙 {}", reward.coins));
    }
    for (key, count) in reward.items {
        let label = item_by_key(key).map(|item| item.label).unwrap_or(key);
        parts.push(format!("{label} ×{count}"));
    }
    Ok(format!("签到第 {} 天：{}", index + 1, parts.join(" + ")))
}

pub fn record_online(save: &mut NativeSave, last_poll_ms: i64, now_ms: i64, day_key: &str) -> bool {
    let owner = save.owner.as_object_mut().expect("owner");
    let daily = owner.entry("daily").or_insert_with(|| json!({}));
    if !daily.is_object() {
        *daily = json!({});
    }
    let daily = daily.as_object_mut().unwrap();
    let online = daily.entry("online").or_insert_with(|| json!({}));
    if !online.is_object() {
        *online = json!({});
    }
    let online = online.as_object_mut().unwrap();
    let current_day = online.get("day").and_then(Value::as_str);
    if current_day != Some(day_key) {
        online.insert("day".into(), json!(day_key));
        online.insert("onlineMs".into(), json!(0));
        online.insert("given".into(), json!(0));
    }
    let gap = now_ms - last_poll_ms;
    if last_poll_ms > 0 && gap > 0 && gap <= 30_000 {
        let ms = online.get("onlineMs").and_then(Value::as_i64).unwrap_or(0) + gap;
        online.insert("onlineMs".into(), json!(ms));
    }
    let mut changed = false;
    let mut ms = online.get("onlineMs").and_then(Value::as_i64).unwrap_or(0);
    let mut unclaimed = online.get("unclaimed").and_then(Value::as_i64).unwrap_or(0);
    while ms >= 3_600_000 {
        ms -= 3_600_000;
        if unclaimed < GIFT_UNCLAIMED_MAX {
            unclaimed += 1;
            changed = true;
        }
    }
    online.insert("onlineMs".into(), json!(ms));
    online.insert("unclaimed".into(), json!(unclaimed));
    changed
}

pub fn open_gift(save: &mut NativeSave, roll: f64) -> Result<String, LifeError> {
    let owner = save.owner.as_object_mut().expect("owner");
    let unclaimed = owner
        .get("daily")
        .and_then(|d| d.get("online"))
        .and_then(|o| o.get("unclaimed"))
        .and_then(Value::as_i64)
        .unwrap_or(0);
    if unclaimed <= 0 {
        return Err(LifeError::NoGift);
    }
    owner
        .get_mut("daily")
        .and_then(|d| d.get_mut("online"))
        .and_then(Value::as_object_mut)
        .unwrap()
        .insert("unclaimed".into(), json!(unclaimed - 1));
    let reward = if roll < 0.40 {
        DailyReward {
            coins: 0,
            items: &[("apple", 1)],
        }
    } else if roll < 0.65 {
        DailyReward {
            coins: 0,
            items: &[("soap", 1)],
        }
    } else if roll < 0.85 {
        DailyReward {
            coins: if roll < 0.75 { 30 } else { 80 },
            items: &[],
        }
    } else if roll < 0.95 {
        DailyReward {
            coins: 0,
            items: &[("banlangen", 1)],
        }
    } else if roll < 0.99 {
        DailyReward {
            coins: 0,
            items: &[("feast", 1)],
        }
    } else {
        DailyReward {
            coins: 0,
            items: &[("baicaodan", 1)],
        }
    };
    grant(save, reward);
    let mut parts = Vec::new();
    if reward.coins > 0 {
        parts.push(format!("🪙 {}", reward.coins));
    }
    for (key, count) in reward.items {
        parts.push(format!(
            "{} ×{count}",
            item_by_key(key).map(|i| i.label).unwrap_or(key)
        ));
    }
    Ok(parts.join(" + "))
}

pub fn birthday_today(save: &NativeSave, month: u8, day: u8) -> bool {
    pig(save)
        .ok()
        .and_then(|p| p.get("birthday"))
        .and_then(|b| {
            Some((
                b.get("month")?.as_u64()? as u8,
                b.get("day")?.as_u64()? as u8,
            ))
        })
        == Some((month, day))
}

pub fn cake_taken(save: &NativeSave, day_key: &str) -> bool {
    pig(save)
        .ok()
        .and_then(|p| p.get("cakeDay"))
        .and_then(Value::as_str)
        == Some(day_key)
}

pub fn take_cake(save: &mut NativeSave, day_key: &str) -> Result<(), LifeError> {
    if cake_taken(save, day_key) {
        return Err(LifeError::Empty);
    }
    pig_mut(save)?.insert("cakeDay".into(), json!(day_key));
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IllnessView {
    pub chain: usize,
    pub stage: u8,
    pub name: &'static str,
    pub emoji: &'static str,
    pub cure_key: &'static str,
    pub cure_label: &'static str,
    pub cure_emoji: &'static str,
    pub cure_price: i64,
    pub stage_index: u8,
}

pub fn current_illness(save: &NativeSave) -> Option<IllnessView> {
    let illness = pig(save).ok()?.get("illness")?.as_object()?;
    let chain = illness.get("chain")?.as_i64()? as usize;
    let stage = illness.get("stage")?.as_i64()? as usize;
    let chain_data = ILLNESS_CHAINS.get(chain)?;
    let stage_data = chain_data.stages.get(stage.checked_sub(1)?)?;
    Some(IllnessView {
        chain,
        stage: stage as u8,
        name: stage_data.name,
        emoji: chain_data.emoji,
        cure_key: stage_data.cure_key,
        cure_label: stage_data.cure_label,
        cure_emoji: stage_data.cure_emoji,
        cure_price: stage_data.price,
        stage_index: stage as u8,
    })
}

pub fn catch_illness(save: &mut NativeSave, chain: usize, now_ms: i64) -> Result<(), LifeError> {
    if ILLNESS_CHAINS.get(chain).is_none() {
        return Err(LifeError::Unknown);
    }
    let pig = pig_mut(save)?;
    pig.insert(
        "illness".into(),
        json!({"chain": chain, "stage": 1, "since": now_ms, "progressMs": 0}),
    );
    let health = num(pig, "health");
    pig.insert("health".into(), json!(health.min(4)));
    let stats = pig.entry("stats").or_insert_with(|| json!({}));
    if let Some(stats) = stats.as_object_mut() {
        let illnesses = stats.get("illnesses").and_then(Value::as_i64).unwrap_or(0) + 1;
        stats.insert("illnesses".into(), json!(illnesses));
    }
    Ok(())
}

pub fn die(save: &mut NativeSave, reason: &str, now_ms: i64) {
    let Ok(pig) = pig_mut(save) else { return };
    if pig.get("dead").and_then(Value::as_bool) == Some(true) {
        return;
    }
    pig.insert("dead".into(), json!(true));
    pig.insert("health".into(), json!(0));
    pig.insert("illness".into(), Value::Null);
    pig.insert("activity".into(), Value::Null);
    pig.insert("diedAt".into(), json!(now_ms));
    let stats = pig.entry("stats").or_insert_with(|| json!({}));
    if let Some(stats) = stats.as_object_mut() {
        let deaths = stats.get("deaths").and_then(Value::as_i64).unwrap_or(0) + 1;
        stats.insert("deaths".into(), json!(deaths));
    }
    let message = format!("{} 🪦", reason);
    let _ = remember(save, &message, now_ms);
}

pub fn revive(save: &mut NativeSave, now_ms: i64) -> Result<(), LifeError> {
    if !dead(save) {
        return Err(LifeError::NotDead);
    }
    let pig = pig_mut(save)?;
    pig.insert("dead".into(), json!(false));
    pig.insert("diedAt".into(), Value::Null);
    pig.insert("health".into(), json!(5));
    let satiety = num(pig, "satiety").max(60);
    let cleanliness = num(pig, "cleanliness").max(60);
    let happiness = num(pig, "happiness").max(50);
    pig.insert("satiety".into(), json!(satiety));
    pig.insert("cleanliness".into(), json!(cleanliness));
    pig.insert("happiness".into(), json!(happiness));
    pig.insert("illness".into(), Value::Null);
    pig.insert("activity".into(), Value::Null);
    let stats = pig.entry("stats").or_insert_with(|| json!({}));
    if let Some(stats) = stats.as_object_mut() {
        let revives = stats.get("revives").and_then(Value::as_i64).unwrap_or(0) + 1;
        stats.insert("revives".into(), json!(revives));
    }
    let _ = remember(save, "被还魂丹救了回来 ✨", now_ms);
    Ok(())
}

/// Keep a resident card's theme stable for saves made before sex was stored.
pub fn resident_sex(save: &NativeSave) -> &'static str {
    let field = save
        .pig
        .get("sex")
        .or_else(|| save.pig.get("gender"))
        .or_else(|| save.legacy_opaque.get("sex"))
        .and_then(Value::as_str);
    match field {
        Some("male" | "boy" | "m" | "♂") => "male",
        Some("female" | "girl" | "f" | "♀") => "female",
        _ => sex_at_birth(save.pig.get("bornAt").and_then(Value::as_i64).unwrap_or(0)),
    }
}

fn sex_at_birth(at: i64) -> &'static str {
    if at.rem_euclid(2) == 1 {
        "male"
    } else {
        "female"
    }
}

pub fn hatch(save: &mut NativeSave, now_ms: i64) -> Result<(), LifeError> {
    if hatched(save) {
        return Err(LifeError::Empty);
    }
    let pig = pig_mut(save)?;
    pig.insert("hatched".into(), json!(true));
    pig.entry("sex")
        .or_insert_with(|| json!(sex_at_birth(now_ms)));
    pig.insert("onboardingDone".into(), json!(false));
    pig.insert("dead".into(), json!(false));
    pig.insert("diedAt".into(), Value::Null);
    pig.insert("stage".into(), json!("piglet"));
    pig.insert("xp".into(), json!(0));
    pig.insert("bornAt".into(), json!(now_ms));
    pig.insert("health".into(), json!(5));
    if pig.get("personality").and_then(Value::as_str).is_none() {
        let pick = crate::profile::PERSONALITIES[0];
        pig.insert("personality".into(), json!(pick.key));
        pig.insert("catchphrase".into(), json!(pick.catchphrase));
        pig.insert("motto".into(), json!(pick.motto));
    }
    let _ = remember(save, "纸盒打开了，一只小猪蹦了出来 🐷", now_ms);
    Ok(())
}

pub fn adopt(save: &mut NativeSave, now_ms: i64) -> Result<(), LifeError> {
    let old = pig(save)?;
    if !old.get("dead").and_then(Value::as_bool).unwrap_or(false) {
        return Err(LifeError::Empty);
    }
    adopt_new_resident(save, now_ms)
}

/// Start a new resident while retaining the owner's collections and memories.
pub fn adopt_new_resident(save: &mut NativeSave, now_ms: i64) -> Result<(), LifeError> {
    let old = pig(save)?;
    let traits = old
        .get("traits")
        .cloned()
        .unwrap_or_else(|| json!({"intel":0,"charm":0,"strong":0}));
    let lessons = old.get("lessons").cloned().unwrap_or_else(|| json!({}));
    let interests = old.get("interests").cloned().unwrap_or_else(|| json!({}));
    let memories = old.get("memories").cloned().unwrap_or_else(|| json!([]));
    let pet_hand_enabled = old
        .get("petHandEnabled")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let owner = save.owner.as_object_mut().expect("owner");
    let dex = owner.get("dex").cloned().unwrap_or_else(|| json!({}));
    let souvenirs = owner.get("souvenirs").cloned().unwrap_or_else(|| json!([]));
    let interests_owner = owner.get("interests").cloned().unwrap_or_else(|| json!({}));
    let kept_daily = owner.get("daily").cloned();
    save.pig = json!({
        "name": "猪猪",
        "bornAt": now_ms,
        "hatched": false,
        "onboardingDone": false,
        "dead": false,
        "diedAt": null,
        "stage": "box",
        "form": null,
        "skin": "default",
        "ageMs": 0,
        "timeScale": 1,
        "xp": 0,
        "weightG": 1200,
        "satiety": 70,
        "happiness": 70,
        "cleanliness": 90,
        "health": 5,
        "petHandEnabled": pet_hand_enabled,
        "traits": traits,
        "lessons": lessons,
        "interests": interests,
        "memories": memories,
        "illness": null,
        "activity": null,
        "dialogue": {"ownerName": owner_name(save), "quiet": false},
        "stats": {},
        "fishing": {"spot": "river", "rod": 1, "rods": [1], "spots": ["river"], "bag": []}
    });
    let owner = save.owner.as_object_mut().unwrap();
    owner.insert("coins".into(), json!(500));
    owner.insert("inventory".into(), json!({}));
    owner.insert("dex".into(), dex);
    owner.insert("souvenirs".into(), souvenirs);
    owner.insert("interests".into(), interests_owner);
    if let Some(daily) = kept_daily {
        owner.insert("daily".into(), daily);
    }
    let _ = remember(save, "又领养了一只，纸盒里传来窸窸窣窣的声音 📦", now_ms);
    Ok(())
}

pub fn medicate(
    save: &mut NativeSave,
    item_key: &str,
    now_ms: i64,
) -> Result<&'static str, LifeError> {
    let Some(ill) = current_illness(save) else {
        return Err(LifeError::NotSick);
    };
    let item = item_by_key(item_key).ok_or(LifeError::Unknown)?;
    let cure_all = item.key == "baicaodan";
    if cure_all || item.key == ill.cure_key {
        let pig = pig_mut(save)?;
        pig.insert("illness".into(), Value::Null);
        pig.insert("health".into(), json!(5));
        let stats = pig.entry("stats").or_insert_with(|| json!({}));
        if let Some(stats) = stats.as_object_mut() {
            let cures = stats.get("cures").and_then(Value::as_i64).unwrap_or(0) + 1;
            stats.insert("cures".into(), json!(cures));
        }
        let text = format!("吃了 {} {}，病好了", item.emoji, item.label);
        let _ = remember(save, &text, now_ms);
        Ok(item.label)
    } else {
        worsen(save, now_ms, "吃错了药");
        Err(LifeError::WrongMedicine)
    }
}

fn worsen(save: &mut NativeSave, now_ms: i64, reason: &str) {
    let Some(ill) = current_illness(save) else {
        return;
    };
    if ill.stage >= 4 {
        die(save, reason, now_ms);
        return;
    }
    let next_stage = ill.stage + 1;
    let name = ILLNESS_CHAINS[ill.chain].stages[(next_stage - 1) as usize].name;
    let pig = pig_mut(save).unwrap();
    pig.insert(
        "illness".into(),
        json!({"chain": ill.chain, "stage": next_stage, "since": now_ms, "progressMs": 0}),
    );
    let health = num(pig, "health").min(STAGE_HEALTH[(next_stage - 1) as usize]);
    pig.insert("health".into(), json!(health));
    let _ = remember(save, &format!("病情加重：{name}"), now_ms);
}

pub fn advance_illness(save: &mut NativeSave, elapsed_ms: i64, away: bool, roll: f64, now_ms: i64) {
    let Some(ill) = current_illness(save) else {
        return;
    };
    if elapsed_ms <= 0 {
        return;
    }
    let rate = if away { 2 } else { 1 };
    let mut progress = pig(save)
        .ok()
        .and_then(|p| p.get("illness"))
        .and_then(|i| i.get("progressMs"))
        .and_then(Value::as_i64)
        .unwrap_or(0)
        + elapsed_ms * rate;
    let mut stage = ill.stage as usize;
    let mut guard = 0;
    while stage <= 4 && guard < 16 {
        let stage_ms = STAGE_MS[stage - 1];
        if progress < stage_ms {
            break;
        }
        progress -= stage_ms;
        if roll < SELF_HEAL[stage - 1] {
            let pig = pig_mut(save).unwrap();
            pig.insert("illness".into(), Value::Null);
            pig.insert("health".into(), json!(5));
            let _ = remember(save, "自己好了，扛过去了 💚", now_ms);
            return;
        }
        if stage >= 4 {
            die(save, "没能撑过去", now_ms);
            return;
        }
        stage += 1;
        let pig = pig_mut(save).unwrap();
        pig.insert(
            "illness".into(),
            json!({"chain": ill.chain, "stage": stage, "since": now_ms, "progressMs": 0}),
        );
        let health = num(pig, "health").min(STAGE_HEALTH[stage - 1]);
        pig.insert("health".into(), json!(health));
        guard += 1;
    }
    if let Some(illness) = pig_mut(save)
        .ok()
        .and_then(|p| p.get_mut("illness"))
        .and_then(Value::as_object_mut)
    {
        illness.insert("progressMs".into(), json!(progress));
    }
}

pub fn doctor_fee(save: &NativeSave) -> Option<i64> {
    if dead(save) {
        return None;
    }
    if let Some(ill) = current_illness(save) {
        return Some((ill.cure_price as f64 * DOCTOR_MARKUP).ceil() as i64);
    }
    let health = pig(save).ok().map(|p| num(p, "health")).unwrap_or(5);
    if health <= 1 {
        let visits = pig(save)
            .ok()
            .map(|p| num(p, "criticalDoctorVisits"))
            .unwrap_or(0)
            .max(0);
        if visits == 0 {
            return Some(0);
        }
        let fee = (CRITICAL_DOCTOR_BASE as f64 * 1.5_f64.powi((visits - 1) as i32)).round() as i64;
        return Some(fee.min(CRITICAL_DOCTOR_BASE * 2));
    }
    None
}

pub fn see_doctor(save: &mut NativeSave, now_ms: i64) -> Result<i64, LifeError> {
    if dead(save) {
        return Err(LifeError::Dead);
    }
    let fee = doctor_fee(save).ok_or(LifeError::NotSick)?;
    let coins = save.owner.get("coins").and_then(Value::as_i64).unwrap_or(0);
    if coins < fee {
        return Err(LifeError::Poor);
    }
    save.owner
        .as_object_mut()
        .unwrap()
        .insert("coins".into(), json!(coins - fee));
    let sick = current_illness(save).is_some();
    let pig = pig_mut(save)?;
    pig.insert("illness".into(), Value::Null);
    pig.insert("health".into(), json!(5));
    if !sick {
        let visits = num(pig, "criticalDoctorVisits") + 1;
        pig.insert("criticalDoctorVisits".into(), json!(visits));
    }
    let stats = pig.entry("stats").or_insert_with(|| json!({}));
    if let Some(stats) = stats.as_object_mut() {
        let cures = stats.get("cures").and_then(Value::as_i64).unwrap_or(0) + 1;
        stats.insert("cures".into(), json!(cures));
    }
    let _ = remember(save, &format!("🏥 看了医生，花了 {fee} 金币"), now_ms);
    Ok(fee)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormInfo {
    pub key: &'static str,
    pub label: &'static str,
    pub emoji: &'static str,
    pub item: &'static str,
    pub stage: &'static str,
    pub intel: i64,
    pub charm: i64,
    pub strong: i64,
    pub jobs: i64,
    pub plays: i64,
}

pub const FORMS: [FormInfo; 2] = [
    FormInfo {
        key: "king",
        label: "猪猪王",
        emoji: "👑",
        item: "crown",
        stage: "middle",
        intel: 20,
        charm: 20,
        strong: 20,
        jobs: 10,
        plays: 0,
    },
    FormInfo {
        key: "devil",
        label: "恶魔猪",
        emoji: "😈",
        item: "contract",
        stage: "middle",
        intel: 0,
        charm: 20,
        strong: 20,
        jobs: 0,
        plays: 20,
    },
];

pub fn form_for_item(item_key: &str) -> Option<&'static FormInfo> {
    FORMS.iter().find(|form| form.item == item_key)
}

pub fn form_info(key: &str) -> Option<&'static FormInfo> {
    FORMS.iter().find(|form| form.key == key)
}

fn stage_rank(key: &str) -> u8 {
    match key {
        "middle" => 3,
        "young" => 2,
        "piglet" => 1,
        _ => 0,
    }
}

pub fn form_requirements_met(save: &NativeSave, form: &FormInfo) -> bool {
    let pig = match pig(save) {
        Ok(p) => p,
        Err(_) => return false,
    };
    let stage = pig.get("stage").and_then(Value::as_str).unwrap_or("box");
    if stage_rank(stage) < stage_rank(form.stage) {
        return false;
    }
    let trait_of = |key: &str| {
        pig.get("traits")
            .and_then(|t| t.get(key))
            .and_then(Value::as_i64)
            .unwrap_or(0)
    };
    let stats = pig.get("stats");
    let jobs = stats
        .and_then(|s| s.get("jobs"))
        .and_then(Value::as_i64)
        .unwrap_or(0);
    let plays = stats
        .and_then(|s| s.get("plays"))
        .and_then(Value::as_i64)
        .unwrap_or(0);
    trait_of("intel") >= form.intel
        && trait_of("charm") >= form.charm
        && trait_of("strong") >= form.strong
        && jobs >= form.jobs
        && plays >= form.plays
}

pub fn crown(save: &mut NativeSave, form_key: &str, now_ms: i64) -> Result<(), LifeError> {
    if dead(save) {
        return Err(LifeError::Dead);
    }
    let form = form_info(form_key).ok_or(LifeError::Unknown)?;
    if !form_requirements_met(save, form) {
        return Err(LifeError::Empty);
    }
    let owner = save.owner.as_object_mut().unwrap();
    let inventory = owner.entry("inventory").or_insert_with(|| json!({}));
    let have = inventory
        .get(form.item)
        .and_then(Value::as_i64)
        .unwrap_or(0);
    if have <= 0 {
        return Err(LifeError::Empty);
    }
    inventory
        .as_object_mut()
        .unwrap()
        .insert(form.item.into(), json!(have - 1));
    pig_mut(save)?.insert("form".into(), json!(form.key));
    record_dex(save, "forms", form.key, now_ms);
    let _ = remember(
        save,
        &format!("加冕成了{} {}", form.emoji, form.label),
        now_ms,
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn save() -> NativeSave {
        let mut save = NativeSave::empty();
        save.owner = json!({"coins": 1000, "inventory": {"apple": 1}, "daily": {}});
        save.pig = json!({
            "name": "团子", "hatched": true, "dead": false, "health": 5,
            "satiety": 80, "happiness": 80, "cleanliness": 80,
            "stage": "piglet", "personality": "peppy",
            "catchphrase": "嘿嘿", "motto": "今天也要元气满满！",
            "traits": {"intel": 20, "charm": 20, "strong": 20},
            "stats": {"jobs": 10}, "memories": []
        });
        save
    }

    #[test]
    fn migrate_keeps_old_values_and_adds_b1_fields() {
        let mut s = save();
        s.pig["memories"] = json!(["a", "b"]);
        migrate(&mut s);
        assert_eq!(s.pig["memories"], json!(["a", "b"]));
        assert_eq!(s.pig["dialogue"]["ownerName"], "主人");
        assert_eq!(s.owner["daily"]["signIn"]["cycle7"], true);
        assert_eq!(s.pig["profileEdits"], 1);

        let mut dead = save();
        dead.pig["dead"] = json!(true);
        dead.pig["stage"] = json!("young");
        migrate(&mut dead);
        assert_eq!(dead.pig["stage"], "young");
        assert_eq!(dead.pig["health"], 0);
    }

    #[test]
    fn owner_name_and_profile_edit_are_bounded() {
        let mut s = save();
        assert_eq!(set_owner_name(&mut s, "  大爹  ").unwrap(), "大爹");
        assert!(
            set_owner_name(&mut s, "123456789012345")
                .unwrap()
                .chars()
                .count()
                == 12
        );
        assert_eq!(
            edit_profile(
                &mut s,
                ProfileEdit {
                    personality: Some("lazy"),
                    month: Some(2),
                    day: Some(29)
                }
            )
            .unwrap(),
            ()
        );
        assert_eq!(s.pig["personality"], "lazy");
        assert_eq!(s.pig["birthday"], json!({"month": 2, "day": 29}));
        assert_eq!(
            edit_profile(
                &mut s,
                ProfileEdit {
                    personality: None,
                    month: Some(2),
                    day: Some(30)
                }
            ),
            Err(LifeError::BadDate)
        );
    }

    #[test]
    fn remember_caps_to_eight_entries() {
        let mut s = save();
        for i in 0..10 {
            remember(&mut s, &format!("m{i}"), 0).unwrap();
        }
        let memories = memories(&s);
        assert_eq!(memories.len(), MEMORY_LIMIT);
        assert!(memories[0].ends_with("m2"));
        assert!(memories[7].ends_with("m9"));
    }

    #[test]
    fn sign_in_advances_and_refuses_twice() {
        let mut s = save();
        let msg = sign_in(&mut s, "2026-12-08").unwrap();
        assert!(msg.contains("第 1 天"));
        assert_eq!(s.owner["coins"], 1000);
        assert_eq!(s.owner["inventory"]["apple"], 4);
        assert_eq!(s.owner["inventory"]["soap"], 2);
        assert_eq!(sign_in(&mut s, "2026-12-08"), Err(LifeError::Signed));
        sign_in(&mut s, "2026-12-09").unwrap();
        assert_eq!(s.owner["coins"], 1100);
        assert_eq!(daily_view(&s, "2026-12-09").day, 3);
    }

    #[test]
    fn online_gift_accrues_and_opens() {
        let mut s = save();
        let mut last = 1_000_000;
        for _ in 0..120 {
            record_online(&mut s, last, last + 30_000, "2026-12-08");
            last += 30_000;
        }
        assert_eq!(daily_view(&s, "2026-12-08").unclaimed, 1);
        assert!(open_gift(&mut s, 0.0).is_ok());
        assert_eq!(daily_view(&s, "2026-12-08").unclaimed, 0);
        assert_eq!(open_gift(&mut s, 0.0), Err(LifeError::NoGift));
    }

    #[test]
    fn hatch_and_adopt_round_trip() {
        let mut s = save();
        s.pig["hatched"] = json!(false);
        s.pig["stage"] = json!("box");
        hatch(&mut s, 10).unwrap();
        assert!(hatched(&s));
        s.pig["dead"] = json!(true);
        s.pig["stage"] = json!("grave");
        assert!(adopt(&mut s, 20).is_ok());
        assert!(!hatched(&s));
        assert_eq!(s.pig["stage"], "box");
        assert_eq!(s.pig["traits"]["intel"], 20);
    }

    #[test]
    fn illness_progresses_to_death_and_revive() {
        let mut s = save();
        s.pig["stage"] = json!("young");
        catch_illness(&mut s, 0, 100).unwrap();
        assert_eq!(s.pig["health"], 4);
        advance_illness(&mut s, STAGE_MS[0], false, 0.99, 200);
        assert_eq!(current_illness(&s).unwrap().stage, 2);
        advance_illness(&mut s, STAGE_MS[1], false, 0.99, 300);
        advance_illness(&mut s, STAGE_MS[2], false, 0.99, 400);
        advance_illness(&mut s, STAGE_MS[3], false, 0.99, 500);
        assert!(dead(&s));
        s.owner["inventory"]["soul"] = json!(1);
        revive(&mut s, 600).unwrap();
        assert!(!dead(&s));
        assert_eq!(s.pig["health"], 5);
        assert_eq!(s.pig["stage"], "young");
    }

    #[test]
    fn medicine_and_doctor_heal() {
        let mut s = save();
        catch_illness(&mut s, 0, 100).unwrap();
        assert_eq!(medicate(&mut s, "banlangen", 200).unwrap(), "板蓝根");
        assert!(current_illness(&s).is_none());
        catch_illness(&mut s, 1, 300).unwrap();
        let fee = doctor_fee(&s).unwrap();
        let before = s.owner["coins"].as_i64().unwrap();
        assert_eq!(see_doctor(&mut s, 400).unwrap(), fee);
        assert_eq!(s.owner["coins"], before - fee);
        assert!(current_illness(&s).is_none());
    }

    #[test]
    fn birthday_cake_is_visual_and_once_per_day() {
        let mut s = save();
        s.pig["birthday"] = json!({"month": 12, "day": 8});
        assert!(birthday_today(&s, 12, 8));
        assert!(!birthday_today(&s, 12, 9));
        assert!(!cake_taken(&s, "2026-12-08"));
        take_cake(&mut s, "2026-12-08").unwrap();
        assert!(cake_taken(&s, "2026-12-08"));
        assert_eq!(take_cake(&mut s, "2026-12-08"), Err(LifeError::Empty));
        assert_eq!(s.owner["coins"], 1000);
        take_cake(&mut s, "2026-12-09").unwrap();
    }

    #[test]
    fn crown_requires_item_and_requirements() {
        let mut s = save();
        s.owner["inventory"]["crown"] = json!(1);
        assert_eq!(crown(&mut s, "king", 5), Err(LifeError::Empty));
        s.pig["stage"] = json!("middle");
        assert!(crown(&mut s, "king", 10).is_ok());
        assert_eq!(s.pig["form"], "king");
        assert_eq!(s.owner["inventory"]["crown"], 0);
        s.pig["traits"]["intel"] = json!(0);
        assert_eq!(crown(&mut s, "king", 20), Err(LifeError::Empty));

        let mut d = save();
        d.pig["stage"] = json!("middle");
        d.pig["stats"]["plays"] = json!(20);
        d.owner["inventory"]["contract"] = json!(1);
        assert!(crown(&mut d, "devil", 30).is_ok());
        assert_eq!(d.pig["form"], "devil");
        assert_eq!(d.owner["inventory"]["contract"], 0);
    }
}
