use super::*;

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
    pig.insert("settledUpTo".into(), json!(now_ms));
    pig.insert("lastSeenAt".into(), json!(now_ms));
    pig.insert("decayRemainder".into(), json!([0, 0, 0]));
    pig.remove("xpRemainder");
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
    pig.insert("settledUpTo".into(), json!(now_ms));
    pig.insert("lastSeenAt".into(), json!(now_ms));
    pig.insert("decayRemainder".into(), json!([0, 0, 0]));
    pig.remove("xpRemainder");
    pig.insert("dead".into(), json!(false));
    pig.insert("diedAt".into(), Value::Null);
    pig.insert("stage".into(), json!("piglet"));
    pig.insert("xp".into(), json!(0));
    pig.insert("bornAt".into(), json!(now_ms));
    pig.insert("ageMs".into(), json!(0));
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
        "middle" | "adult" | "elder" => 3,
        "young" => 2,
        "piglet" => 1,
        _ => 0,
    }
}

pub fn form_requirements_met(save: &NativeSave, form: &FormInfo) -> bool {
    form_missing_requirements(save, form).is_empty()
}

pub fn form_missing_requirements(save: &NativeSave, form: &FormInfo) -> Vec<String> {
    let pig = match pig(save) {
        Ok(p) => p,
        Err(_) => return vec!["成年猪".into()],
    };
    let stage = pig.get("stage").and_then(Value::as_str).unwrap_or("box");
    let mut missing = Vec::new();
    let level = crate::growth::level_for(
        pig.get("xp")
            .and_then(Value::as_f64)
            .map(|xp| xp.floor().clamp(0.0, i64::MAX as f64) as i64)
            .unwrap_or(0),
    );
    if stage_rank(stage) < stage_rank(form.stage) && level < 40 {
        missing.push("成年猪".to_string());
    }
    let trait_of = |key: &str| super::trait_count(save, key);
    let jobs = super::stat_count(save, "jobs");
    let plays = super::stat_count(save, "plays");
    for (label, required, current, unit) in [
        ("智力", form.intel, trait_of("intel"), "点"),
        ("魅力", form.charm, trait_of("charm"), "点"),
        ("武力", form.strong, trait_of("strong"), "点"),
        ("打工", form.jobs, jobs, "次"),
        ("玩耍", form.plays, plays, "次"),
    ] {
        if required > current {
            missing.push(format!("{label}还差 {}{unit}", required - current));
        }
    }
    missing
}

pub fn crown(save: &mut NativeSave, form_key: &str, now_ms: i64) -> Result<(), LifeError> {
    if dead(save) {
        return Err(LifeError::Dead);
    }
    let form = form_info(form_key).ok_or(LifeError::Unknown)?;
    let have = save
        .owner
        .get("inventory")
        .and_then(|inventory| inventory.get(form.item))
        .and_then(Value::as_f64)
        .map(|n| n.floor() as i64)
        .unwrap_or(0);
    if have <= 0 {
        return Err(LifeError::Empty);
    }
    if pig(save)?
        .get("form")
        .and_then(Value::as_str)
        .and_then(form_info)
        .is_some_and(|current| current.key == form.key)
    {
        return Err(LifeError::AlreadyForm);
    }
    if !form_requirements_met(save, form) {
        return Err(LifeError::RequirementsNotMet);
    }
    let owner = save.owner.as_object_mut().unwrap();
    let inventory = owner.entry("inventory").or_insert_with(|| json!({}));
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
