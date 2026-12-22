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
    AlreadyForm,
    RequirementsNotMet,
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
            Self::AlreadyForm => "已经是这种形态了",
            Self::RequirementsNotMet => "还没有满足形态条件",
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

/// Record ownership of a unique collection entry. Unlike stackable dex
/// records, acquiring the same unique entry again keeps its count at one.
/// Existing metadata and unknown fields remain intact for forward
/// compatibility; only a missing first acquisition time is filled in.
pub fn record_dex_once(save: &mut NativeSave, section: &str, key: &str, now_ms: i64) {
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
    let record = section.entry(key).or_insert_with(|| json!({}));
    if !record.is_object() {
        *record = json!({});
    }
    let Some(record) = record.as_object_mut() else {
        return;
    };
    if !record.contains_key("firstAt") {
        record.insert("firstAt".into(), json!(now_ms));
    }
    record.insert("count".into(), json!(1));
}

/// Add to a pig generation counter used by achievements and forms.
pub fn bump_stat(save: &mut NativeSave, key: &str, amount: i64) {
    let current = stat_count(save, key);
    let next = current.saturating_add(amount).max(0);
    if let Some(pig) = save.pig.as_object_mut() {
        let stats = pig.entry("stats").or_insert_with(|| json!({}));
        if let Some(stats) = stats.as_object_mut() {
            stats.insert(key.to_string(), json!(next));
        }
    }
    if matches!(key, "jobs" | "plays")
        && let Some(owner) = save.owner.as_object_mut()
    {
        let stats = owner.entry("stats").or_insert_with(|| json!({}));
        if let Some(stats) = stats.as_object_mut() {
            stats.insert(key.to_string(), json!(next));
        }
    }
}

pub fn stat_count(save: &NativeSave, key: &str) -> i64 {
    let pig = save
        .pig
        .get("stats")
        .and_then(|stats| stats.get(key))
        .and_then(Value::as_f64)
        .map(|n| n.floor() as i64)
        .unwrap_or(0);
    let owner = save
        .owner
        .get("stats")
        .and_then(|stats| stats.get(key))
        .and_then(Value::as_f64)
        .map(|n| n.floor() as i64)
        .unwrap_or(0);
    pig.max(owner).max(0)
}

pub fn bump_trait(save: &mut NativeSave, key: &str, amount: i64) {
    let next = trait_count(save, key).saturating_add(amount).max(0);
    for body in [&mut save.pig, &mut save.owner] {
        if let Some(object) = body.as_object_mut() {
            let traits = object.entry("traits").or_insert_with(|| json!({}));
            if let Some(traits) = traits.as_object_mut() {
                traits.insert(key.to_string(), json!(next));
            }
        }
    }
}

pub fn trait_count(save: &NativeSave, key: &str) -> i64 {
    let pig = save
        .pig
        .get("traits")
        .and_then(|traits| traits.get(key))
        .and_then(Value::as_f64)
        .map(|n| n.floor() as i64)
        .unwrap_or(0);
    let owner = save
        .owner
        .get("traits")
        .and_then(|traits| traits.get(key))
        .and_then(Value::as_f64)
        .map(|n| n.floor() as i64)
        .unwrap_or(0);
    pig.max(owner).max(0)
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

/// Claim with a fixed roll for each gift (deterministic callers).
pub fn open_gift(save: &mut NativeSave, roll: f64) -> Result<String, LifeError> {
    open_gifts(save, || roll)
}

fn gift_reward(roll: f64) -> DailyReward {
    let items: &'static [(&str, i64)] = if roll < 0.40 {
        &[("apple", 1)]
    } else if roll < 0.65 {
        &[("soap", 1)]
    } else if roll < 0.85 {
        return DailyReward {
            coins: if roll < 0.75 { 30 } else { 80 },
            items: &[],
        };
    } else if roll < 0.95 {
        &[("banlangen", 1)]
    } else if roll < 0.99 {
        &[("feast", 1)]
    } else {
        &[("baicaodan", 1)]
    };
    DailyReward { coins: 0, items }
}

/// Roll once per accumulated gift and return a single receipt for the history.
pub fn open_gifts(
    save: &mut NativeSave,
    mut roll: impl FnMut() -> f64,
) -> Result<String, LifeError> {
    let online = owner_mut(save)?
        .get_mut("daily")
        .and_then(|d| d.get_mut("online"))
        .and_then(Value::as_object_mut)
        .ok_or(LifeError::NoGift)?;
    let count = online
        .get("unclaimed")
        .and_then(Value::as_i64)
        .unwrap_or(0)
        .clamp(0, GIFT_UNCLAIMED_MAX);
    if count == 0 {
        return Err(LifeError::NoGift);
    }
    let claimed = online.get("claimed").and_then(Value::as_i64).unwrap_or(0);
    online.insert("claimed".into(), json!(claimed.saturating_add(count)));
    online.insert("unclaimed".into(), json!(0));

    let mut coins = 0;
    let mut items = std::collections::BTreeMap::new();
    for _ in 0..count {
        let reward = gift_reward(roll());
        grant(save, reward);
        coins += reward.coins;
        for &(key, amount) in reward.items {
            *items.entry(key).or_insert(0) += amount;
        }
    }
    let mut parts = Vec::new();
    if coins > 0 {
        parts.push(format!("🪙 {coins}"));
    }
    for (key, amount) in items {
        let label = item_by_key(key).map(|item| item.label).unwrap_or(key);
        parts.push(format!("{label} ×{amount}"));
    }
    let summary = parts.join(" + ");
    Ok(if count == 1 {
        format!("在线礼包：{summary}")
    } else {
        format!("一次性领取了 {count} 份在线礼包：{summary}")
    })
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

mod resident;
pub use resident::*;

#[cfg(test)]
mod tests;
