use crate::*;
use chrono::{Local, TimeZone};

#[derive(Debug, Clone)]
pub(crate) struct PanelView {
    pub(crate) name: String,
    pub(crate) coins: i64,
    pub(crate) xp: i64,
    pub(crate) satiety: u8,
    pub(crate) happiness: u8,
    pub(crate) cleanliness: u8,
    pub(crate) health: u8,
    pub(crate) max_health: u8,
    pub(crate) intel: i32,
    pub(crate) charm: i32,
    pub(crate) strong: i32,
    pub(crate) weight_g: i32,
    pub(crate) sign_in_day: u8,
    pub(crate) sign_in_cycle: u8,
    pub(crate) personality: Option<&'static Personality>,
    pub(crate) birthday: Option<(u8, u8)>,
    pub(crate) zodiac: Option<&'static Zodiac>,
    pub(crate) catchphrase: String,
    pub(crate) motto: String,
    pub(crate) stage_label: &'static str,
    pub(crate) stage_emoji: &'static str,
    pub(crate) age_days: i64,
    pub(crate) certificates: i64,
    pub(crate) souvenirs: i64,
    pub(crate) graduations: i64,
    pub(crate) inventory: Vec<(String, i64)>,
    pub(crate) time_scale: u8,
    pub(crate) offline_feed: bool,
    pub(crate) sound_on: bool,
    pub(crate) voice_on: bool,
    pub(crate) work_events_on: bool,
    pub(crate) panel_scale: u8,
    pub(crate) onboarding_done: bool,
    pub(crate) bubble_scale: u8,
    pub(crate) scene_scale: u8,
    pub(crate) window_x: i32,
    pub(crate) window_y: i32,
    pub(crate) quiet: bool,
    pub(crate) notify_enabled: bool,
    pub(crate) notify_quiet: String,
    pub(crate) notify_interval_secs: u64,
    pub(crate) notify_warning: Option<String>,
    pub(crate) avatar_kind: String,
    pub(crate) avatar_value: String,
    pub(crate) dex: Value,
    pub(crate) lessons: Value,
    pub(crate) current_skin: String,
    pub(crate) custom_skins: Vec<CustomSkin>,
    pub(crate) fishing_spot: String,
    pub(crate) owned_spots: Vec<String>,
    pub(crate) fishing_rod: u8,
    pub(crate) fishing_bait: String,
    pub(crate) owned_rods: Vec<u8>,
    pub(crate) extensions: Value,
    pub(crate) extensions_removed: Vec<String>,
    pub(crate) interests: Value,
    pub(crate) souvenir_list: Value,
    pub(crate) activity: Option<TripActivity>,
    pub(crate) study_activity: Option<StudyActivity>,
    pub(crate) work_activity: Option<WorkActivity>,
    pub(crate) interest_activity: Option<InterestActivity>,
    pub(crate) pig_interests: Value,
    pub(crate) auto_fish: bool,
    pub(crate) auto_fish_at: i64,
    pub(crate) auto_fish_every: i64,
    pub(crate) fish_list: Value,
    pub(crate) fish_bag: i64,
    pub(crate) fish_bag_cap: usize,
    pub(crate) hatched: bool,
    pub(crate) dead: bool,
    pub(crate) illness: Option<piggy_core::life::IllnessView>,
    pub(crate) memories: Vec<String>,
    pub(crate) owner_name: String,
    pub(crate) daily: piggy_core::life::DailyView,
    pub(crate) form: String,
    pub(crate) birthday_today: bool,
    pub(crate) cake_taken: bool,
    pub(crate) achievements: Vec<piggy_core::achievements::AchievementView>,
    pub(crate) needed_cure: Option<String>,
    pub(crate) body_class: String,
    pub(crate) body_locked: bool,
    pub(crate) worn: Vec<String>,
    pub(crate) ext_catalog: Vec<piggy_core::extensions::ExtStatus>,
    pub(crate) ext_shelves: Vec<piggy_core::extensions::ExtShelfView>,
    pub(crate) volume: u8,
    pub(crate) anim_intensity: u8,
    pub(crate) emoji_style: String,
    pub(crate) click_outside: bool,
    pub(crate) always_on_top: bool,
    pub(crate) desktop_walk: bool,
    pub(crate) pet_hand_enabled: bool,
    pub(crate) fullscreen: bool,
    pub(crate) proxy: String,
    pub(crate) cloud_save: bool,
    pub(crate) cloud_dir: String,
    pub(crate) cloud_last_sync: i64,
}

impl PanelView {
    pub(crate) fn body_weight(save: &NativeSave, xp: i64, weight_g: i32) -> (&str, bool) {
        let body = &save.pig["bodyWeight"];
        let valid = |class: &&str| matches!(*class, "normal" | "round" | "fat");
        let locked = body["lockedClass"].as_str().filter(valid);
        let class = locked
            .or_else(|| body["class"].as_str().filter(valid))
            .unwrap_or_else(|| {
                let ratio = f64::from(weight_g) / f64::from(piggy_core::growth::ideal_weight_g(xp));
                if ratio >= 1.6 {
                    "fat"
                } else if ratio >= 1.3 {
                    "round"
                } else {
                    "normal"
                }
            });
        (
            class,
            locked.is_some() || body["locked"].as_bool() == Some(true),
        )
    }

    /// Read the native save once at startup; fall back to demo data when the
    /// file is absent or unreadable. M1 never writes to the save.
    pub(crate) fn from_native(save: &NativeSave) -> Self {
        let pig = &save.pig;
        let owner = &save.owner;
        let number = |value: &Value, key: &str| value.get(key).and_then(Value::as_i64).unwrap_or(0);
        let trait_value = |key: &str| {
            pig.get("traits")
                .and_then(|traits| traits.get(key))
                .and_then(Value::as_i64)
                .unwrap_or(0) as i32
        };
        let clamp_u8 = |value: i64| value.clamp(0, 255) as u8;
        // Old `daily.signIn.index` is zero-based; the panel shows 1..=7.
        let sign_in_index = owner
            .get("daily")
            .and_then(|daily| daily.get("signIn"))
            .and_then(|sign_in| sign_in.get("index"))
            .and_then(Value::as_i64)
            .unwrap_or(0)
            .max(0);
        let personality = pig
            .get("personality")
            .and_then(Value::as_str)
            .and_then(personality_by_key);
        let birthday = pig
            .get("birthday")
            .and_then(|birthday| {
                let month = u8::try_from(birthday.get("month")?.as_u64()?).ok()?;
                let day = u8::try_from(birthday.get("day")?.as_u64()?).ok()?;
                valid_birthday(month, day).then_some((month, day))
            })
            .or_else(|| birthday_from_born_at(number(pig, "bornAt")));
        let zodiac = birthday.map(|(month, day)| zodiac_for(month, day));
        let catchphrase = pig
            .get("catchphrase")
            .and_then(Value::as_str)
            .filter(|text| !text.trim().is_empty())
            .map(str::to_string)
            .or_else(|| personality.map(|personality| personality.catchphrase.to_string()))
            .unwrap_or_default();
        let motto = pig
            .get("motto")
            .and_then(Value::as_str)
            .filter(|text| !text.trim().is_empty())
            .map(str::to_string)
            .or_else(|| personality.map(|personality| personality.motto.to_string()))
            .unwrap_or_default();
        let (stage_label, stage_emoji) =
            stage_label(pig.get("stage").and_then(Value::as_str).unwrap_or("piglet"));
        let age_ms = pig.get("ageMs").and_then(Value::as_i64);
        let age_days = match age_ms {
            Some(age_ms) => (age_ms / 86_400_000).max(0),
            None => born_at_age_days(number(pig, "bornAt")),
        };
        let certificates = owner
            .get("interests")
            .and_then(Value::as_object)
            .map(|interests| {
                interests
                    .values()
                    .filter(|value| value.as_i64().unwrap_or(0) >= 5)
                    .count() as i64
            })
            .unwrap_or(0);
        let souvenirs = owner
            .get("souvenirs")
            .and_then(Value::as_array)
            .map(|souvenirs| souvenirs.len() as i64)
            .unwrap_or(0);
        let inventory = owner
            .get("inventory")
            .and_then(Value::as_object)
            .map(|inventory| {
                inventory
                    .iter()
                    .filter_map(|(key, value)| {
                        let count = value.as_i64().unwrap_or(0);
                        (count > 0).then(|| (key.clone(), count))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let time_scale = pig
            .get("timeScale")
            .and_then(Value::as_f64)
            .unwrap_or(1.)
            .clamp(1., 60.) as u8;
        let sound_on = pig.get("soundOn").and_then(Value::as_bool).unwrap_or(false);
        let panel_scale = pig
            .get("panelScale")
            .and_then(Value::as_u64)
            .and_then(|scale| u8::try_from(scale).ok())
            .unwrap_or(100);
        let bubble_scale = pig
            .get("bubbleScale")
            .and_then(Value::as_u64)
            .and_then(|scale| u8::try_from(scale).ok())
            .unwrap_or(100);
        let scene_scale = pig
            .get("sceneScale")
            .and_then(Value::as_u64)
            .and_then(|scale| u8::try_from(scale).ok())
            .unwrap_or(100);
        let window_x = pig.get("windowX").and_then(Value::as_i64).unwrap_or(0) as i32;
        let window_y = pig.get("windowY").and_then(Value::as_i64).unwrap_or(0) as i32;
        let quiet = pig
            .get("quiet")
            .or_else(|| pig.get("dialogue")?.get("quiet"))
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let raw_notify_enabled = pig
            .get("notifyEnabled")
            .and_then(Value::as_bool)
            .unwrap_or(true);
        let raw_notify_quiet = pig
            .get("notifyQuiet")
            .and_then(Value::as_str)
            .unwrap_or("22-8")
            .to_string();
        let raw_notify_interval_secs = pig
            .get("notifyIntervalSecs")
            .and_then(Value::as_u64)
            .unwrap_or(300);
        let (notify_enabled, notify_quiet, notify_interval_secs, notify_warning) =
            match crate::notify::validate_settings(
                raw_notify_enabled,
                &raw_notify_quiet,
                raw_notify_interval_secs,
            ) {
                Ok((enabled, _, interval)) => (enabled, raw_notify_quiet, interval, None),
                Err(error) => (true, "22-8".to_string(), 300, Some(error)),
            };
        let avatar_kind = pig
            .get("avatarKind")
            .and_then(Value::as_str)
            .unwrap_or("default")
            .to_string();
        let avatar_value = pig
            .get("avatarValue")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let offline_feed = pig
            .get("isOfflineFeedEnabled")
            .and_then(Value::as_bool)
            .unwrap_or(true);
        let dex = owner
            .get("dex")
            .cloned()
            .unwrap_or_else(|| Value::Object(Default::default()));
        let lessons = pig
            .get("lessons")
            .cloned()
            .unwrap_or_else(|| Value::Object(Default::default()));
        let souvenir_list = owner
            .get("souvenirs")
            .cloned()
            .unwrap_or_else(|| Value::Array(Vec::new()));
        let activity = pig.get("activity").and_then(TripActivity::from_value);
        let study_activity = pig.get("activity").and_then(StudyActivity::from_value);
        let work_activity = pig.get("activity").and_then(WorkActivity::from_value);
        let interest_activity = pig.get("activity").and_then(InterestActivity::from_value);
        let pig_interests = pig
            .get("interests")
            .cloned()
            .unwrap_or_else(|| Value::Object(Default::default()));
        let auto_fish = pig
            .get("autoFish")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let auto_fish_at = pig.get("autoFishAt").and_then(Value::as_i64).unwrap_or(0);
        let auto_fish_every = pig
            .get("autoFishEvery")
            .and_then(Value::as_i64)
            .unwrap_or(0);
        let fish_list = pig
            .get("fishing")
            .and_then(|fishing| fishing.get("bag"))
            .cloned()
            .unwrap_or_else(|| Value::Array(Vec::new()));
        let fish_bag = fish_list
            .as_array()
            .map(|bag| bag.len() as i64)
            .unwrap_or(0);
        let fish_bag_cap = pig
            .get("fishBagCap")
            .and_then(Value::as_u64)
            .map(|cap| (cap as usize).clamp(20, 500))
            .unwrap_or(FISH_BAG_CAP);
        let interests = owner
            .get("interests")
            .cloned()
            .unwrap_or_else(|| Value::Object(Default::default()));
        let extensions = owner
            .get("extensions")
            .cloned()
            .unwrap_or_else(|| Value::Object(Default::default()));
        let extensions_removed = owner
            .get("extensionsRemoved")
            .and_then(Value::as_array)
            .map(|entries| {
                entries
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        let fishing = pig.get("fishing");
        let fishing_spot = fishing
            .and_then(|fishing| fishing.get("spot"))
            .and_then(Value::as_str)
            .unwrap_or("river")
            .to_string();
        let fishing_rod = fishing
            .and_then(|fishing| fishing.get("rod"))
            .and_then(Value::as_u64)
            .unwrap_or(1)
            .clamp(1, 4) as u8;
        let fishing_bait = fishing
            .and_then(|fishing| fishing.get("bait"))
            .and_then(Value::as_str)
            .unwrap_or("bait_worm")
            .to_string();
        let owned_rods = owned_rods(save);
        let owned_spots = owned_spots(save);
        let current_skin = pig
            .get("skin")
            .and_then(Value::as_str)
            .unwrap_or("default")
            .to_string();
        let custom_skins = pig
            .get("customSkins")
            .and_then(Value::as_array)
            .map(|entries| {
                entries
                    .iter()
                    .filter_map(|entry| {
                        let key = entry.get("key").and_then(Value::as_str)?;
                        Some(CustomSkin {
                            key: key.to_string(),
                            label: entry
                                .get("label")
                                .and_then(Value::as_str)
                                .unwrap_or(key)
                                .to_string(),
                            emoji: entry
                                .get("emoji")
                                .and_then(Value::as_str)
                                .unwrap_or("🎨")
                                .to_string(),
                            description: entry
                                .get("description")
                                .and_then(Value::as_str)
                                .unwrap_or("")
                                .to_string(),
                            author: entry
                                .get("author")
                                .and_then(Value::as_str)
                                .unwrap_or("玩家")
                                .to_string(),
                            scenes: entry
                                .get("scenes")
                                .and_then(Value::as_array)
                                .map(|scenes| {
                                    scenes
                                        .iter()
                                        .filter_map(Value::as_str)
                                        .map(str::to_string)
                                        .collect()
                                })
                                .unwrap_or_else(|| vec!["idle".to_string()]),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let graduations = pig
            .get("lessons")
            .and_then(Value::as_object)
            .map(|lessons| {
                lessons
                    .values()
                    .map(|value| {
                        let count = value.as_i64().unwrap_or(0);
                        [9, 20, 40, 95]
                            .iter()
                            .filter(|threshold| count >= **threshold)
                            .count() as i64
                    })
                    .sum()
            })
            .unwrap_or(0);

        let hatched = piggy_core::life::hatched(save);
        let onboarding_done = hatched
            && pig
                .get("onboardingDone")
                .and_then(Value::as_bool)
                .unwrap_or(true);
        let dead = piggy_core::life::dead(save);
        let illness = piggy_core::life::current_illness(save);
        let memories = piggy_core::life::memories(save);
        let owner_name = piggy_core::life::owner_name(save);
        let day_key = local_day_key(crate::now_ms());
        let daily = piggy_core::life::daily_view(save, &day_key);
        let form = pig
            .get("form")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let today = Local
            .timestamp_millis_opt(crate::now_ms())
            .single()
            .map(|value| {
                (
                    value.format("%m").to_string().parse::<u8>().unwrap_or(0),
                    value.format("%d").to_string().parse::<u8>().unwrap_or(0),
                )
            })
            .unwrap_or((0, 0));
        let birthday_today = birthday == Some(today);
        let cake_taken = piggy_core::life::cake_taken(save, &day_key);

        let xp = number(pig, "xp");
        let ideal_weight_g = piggy_core::growth::ideal_weight_g(xp);
        let raw_weight_g = number(pig, "weightG").clamp(0, i64::from(i32::MAX)) as i32;
        let weight_g = if raw_weight_g > 0 {
            raw_weight_g
        } else {
            ideal_weight_g
        };
        let (body_class, body_locked) = Self::body_weight(save, xp, weight_g);
        let body_class = body_class.to_string();

        Self {
            name: pig
                .get("name")
                .and_then(Value::as_str)
                .filter(|name| !name.trim().is_empty())
                .unwrap_or("猪猪")
                .to_string(),
            coins: number(owner, "coins"),
            xp,
            satiety: clamp_u8(number(pig, "satiety")),
            happiness: clamp_u8(number(pig, "happiness")),
            cleanliness: clamp_u8(number(pig, "cleanliness")),
            health: clamp_u8(number(pig, "health")),
            max_health: 5,
            intel: trait_value("intel"),
            charm: trait_value("charm"),
            strong: trait_value("strong"),
            weight_g,
            sign_in_day: (sign_in_index % 7 + 1) as u8,
            sign_in_cycle: 7,
            personality,
            birthday,
            zodiac,
            catchphrase,
            motto,
            stage_label,
            stage_emoji,
            age_days,
            certificates,
            souvenirs,
            graduations,
            inventory,
            time_scale,
            offline_feed,
            sound_on,
            voice_on: save.voice_on,
            work_events_on: save.work_events_on,
            panel_scale,
            onboarding_done,
            bubble_scale,
            scene_scale,
            window_x,
            window_y,
            quiet,
            notify_enabled,
            notify_quiet,
            notify_interval_secs,
            notify_warning,
            avatar_kind,
            avatar_value,
            dex,
            lessons,
            current_skin,
            custom_skins,
            fishing_spot,
            owned_spots,
            fishing_rod,
            fishing_bait,
            owned_rods,
            extensions,
            extensions_removed,
            interests,
            souvenir_list,
            activity,
            study_activity,
            work_activity,
            interest_activity,
            pig_interests,
            auto_fish,
            auto_fish_at,
            auto_fish_every,
            fish_list,
            fish_bag,
            fish_bag_cap,
            hatched,
            dead,
            illness,
            memories,
            owner_name,
            daily,
            form,
            birthday_today,
            cake_taken,
            achievements: piggy_core::achievements::view(save),
            needed_cure: piggy_core::life::current_illness(save)
                .map(|illness| illness.cure_key.to_string()),
            body_class,
            body_locked,
            worn: pig
                .get("worn")
                .and_then(Value::as_array)
                .map(|entries| {
                    entries
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default(),
            ext_catalog: pages::extensions::released_catalog(save),
            ext_shelves: piggy_core::extensions::shelves(save)
                .into_iter()
                .filter(|s| pages::extensions::released(s.extension))
                .collect(),
            volume: pig
                .get("volume")
                .and_then(Value::as_u64)
                .unwrap_or(70)
                .min(100) as u8,
            anim_intensity: pig
                .get("animIntensity")
                .and_then(Value::as_u64)
                .unwrap_or(100)
                .min(150) as u8,
            emoji_style: pig
                .get("emojiStyle")
                .and_then(Value::as_str)
                .unwrap_or("color")
                .to_string(),
            click_outside: pig
                .get("clickOutsideCollapse")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            always_on_top: save.always_on_top,
            desktop_walk: pig
                .get("desktopWalk")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            pet_hand_enabled: pig
                .get("petHandEnabled")
                .and_then(Value::as_bool)
                .unwrap_or(true),
            fullscreen: pig
                .get("fullscreen")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            proxy: pig
                .get("proxy")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            cloud_save: pig
                .get("cloudSave")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            cloud_dir: pig
                .get("cloudDir")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            cloud_last_sync: pig
                .get("cloudLastSync")
                .and_then(Value::as_i64)
                .unwrap_or(0),
        }
    }

    #[allow(dead_code)]
    pub(crate) fn skin_emoji(&self) -> String {
        if self.current_skin == "default" {
            return self.stage_emoji.to_string();
        }
        if let Some(skin) = SKINS.iter().find(|skin| skin.key == self.current_skin) {
            return skin.emoji.to_string();
        }
        if let Some(skin) = self
            .custom_skins
            .iter()
            .find(|skin| skin.key == self.current_skin)
        {
            return skin.emoji.clone();
        }
        self.stage_emoji.to_string()
    }

    /// Temporary demo values when no native save exists yet.
    pub(crate) fn demo() -> Self {
        Self {
            name: "猪猪".to_string(),
            coins: 500,
            xp: 180,
            satiety: 70,
            happiness: 70,
            cleanliness: 90,
            health: 5,
            max_health: 5,
            intel: 0,
            charm: 0,
            strong: 0,
            weight_g: 1200,
            sign_in_day: 1,
            sign_in_cycle: 7,
            personality: personality_by_key("peppy"),
            birthday: Some((9, 30)),
            zodiac: Some(zodiac_for(9, 30)),
            catchphrase: "嘿嘿".to_string(),
            motto: "今天也要元气满满！".to_string(),
            stage_label: "幼年猪",
            stage_emoji: "🐖",
            age_days: 0,
            certificates: 0,
            souvenirs: 0,
            graduations: 0,
            inventory: vec![
                ("apple".to_string(), 3),
                ("bread".to_string(), 1),
                ("soap".to_string(), 2),
                ("ball".to_string(), 1),
                ("bait_worm".to_string(), 5),
            ],
            time_scale: 1,
            offline_feed: true,
            sound_on: false,
            voice_on: true,
            work_events_on: true,
            panel_scale: 100,
            onboarding_done: true,
            bubble_scale: 100,
            scene_scale: 100,
            window_x: 0,
            window_y: 0,
            quiet: false,
            notify_enabled: true,
            notify_quiet: "22-8".to_string(),
            notify_interval_secs: 300,
            notify_warning: None,
            avatar_kind: "default".to_string(),
            avatar_value: String::new(),
            dex: Value::Object(Default::default()),
            lessons: Value::Object(Default::default()),
            current_skin: "default".to_string(),
            custom_skins: Vec::new(),
            fishing_spot: "river".to_string(),
            owned_spots: vec!["river".to_string()],
            fishing_rod: 1,
            fishing_bait: "bait_worm".to_string(),
            owned_rods: vec![1],
            extensions: Value::Object(Default::default()),
            extensions_removed: Vec::new(),
            interests: Value::Object(Default::default()),
            souvenir_list: Value::Array(Vec::new()),
            activity: None,
            study_activity: None,
            work_activity: None,
            interest_activity: None,
            pig_interests: Value::Object(Default::default()),
            auto_fish: false,
            auto_fish_at: 0,
            auto_fish_every: 0,
            fish_list: Value::Array(Vec::new()),
            fish_bag: 0,
            fish_bag_cap: FISH_BAG_CAP,
            hatched: true,
            dead: false,
            illness: None,
            memories: Vec::new(),
            owner_name: "主人".to_string(),
            daily: piggy_core::life::DailyView {
                can_sign_in: true,
                day: 1,
                total: 0,
                unclaimed: 0,
                online_minutes: 0,
            },
            form: String::new(),
            birthday_today: false,
            cake_taken: false,
            achievements: piggy_core::achievements::view(&NativeSave::empty()),
            needed_cure: None,
            body_class: "normal".to_string(),
            body_locked: false,
            worn: Vec::new(),
            ext_catalog: pages::extensions::released_catalog(&NativeSave::empty()),
            ext_shelves: Vec::new(),
            volume: 70,
            anim_intensity: 100,
            emoji_style: "color".to_string(),
            click_outside: false,
            always_on_top: true,
            desktop_walk: false,
            pet_hand_enabled: true,
            fullscreen: false,
            proxy: String::new(),
            cloud_save: false,
            cloud_dir: String::new(),
            cloud_last_sync: 0,
        }
    }
}

#[derive(Serialize, Deserialize)]
pub(crate) struct FishSaleUndo {
    pub(crate) snapshot: NativeSave,
    pub(crate) at: i64,
    pub(crate) count: usize,
    pub(crate) coins: i64,
}

#[derive(Clone)]
pub(crate) struct FishingPreview {
    pub(crate) key: String,
    pub(crate) label: String,
    pub(crate) emoji: &'static str,
    pub(crate) rarity: &'static str,
    pub(crate) fight: piggy_core::fishing::fight::FightMode,
}

#[derive(Clone)]
pub(crate) enum FishingPhase {
    Idle,
    Waiting(FishingPreview),
    Bite(FishingPreview),
    Fight {
        fish: FishingPreview,
        mode: piggy_core::fishing::fight::FightMode,
        misses: u8,
        progress: u8,
        gain: u8,
        decay: u8,
        pulls: u32,
        ends_at: Instant,
    },
    Caught(FishingPreview),
}

pub(crate) struct PiggyPanel {
    pub(crate) route: Route,
    pub(crate) dev: crate::dev::DevMode,
    pub(crate) home_page: usize,
    pub(crate) pager: Pager,
    pub(crate) device: pages::skins::DevicePreferences,
    pub(crate) ext_selected: Option<&'static str>,
    pub(crate) ext_remove: Option<&'static str>,
    pub(crate) extensions_from_settings: bool,
    pub(crate) view: PanelView,
    pub(crate) notice: Option<String>,
    pub(crate) toast: Option<(String, Instant)>,
    pub(crate) toast_generation: u64,
    pub(crate) measured_height: Option<f32>,
    pub(crate) panel_scroll: gpui::ScrollHandle,
    pub(crate) back_to_top: crate::app::BackToTop,
    pub(crate) settings_section: Option<SettingsSection>,
    pub(crate) panel_location: Option<(Route, usize, u8)>,
    pub(crate) panel_transition: (u64, piggy_ui::components::EntryMotion),
    pub(crate) bag_shelf: BagShelf,
    pub(crate) bag_diary_index: Option<usize>,
    pub(crate) diary_care: std::collections::HashSet<String>,
    pub(crate) bag_back: Route,
    pub(crate) card_edit: Option<CardEdit>,
    pub(crate) owner_edit: Option<Entity<TextField>>,
    pub(crate) personality_picker: bool,
    pub(crate) avatar_edit: bool,
    pub(crate) birthday_edit: Option<(Entity<TextField>, Entity<TextField>)>,
    pub(crate) last_online_poll: i64,
    pub(crate) save: Option<NativeSave>,
    pub(crate) store: Option<SaveStore>,
    pub(crate) retry_save: Option<PendingSave>,
    pub(crate) shop_shelf: Option<ShopShelf>,
    pub(crate) shop_ext: Option<String>,
    pub(crate) shop_pick: Option<ShopPick>,
    pub(crate) dex_section: Option<DexSection>,
    pub(crate) dex_detail: Option<DexDetail>,
    pub(crate) dex_browser: crate::pages::DexBrowser,
    pub(crate) work_trait: Option<&'static str>,
    pub(crate) work_pick: Option<&'static str>,
    pub(crate) study_stage: Option<&'static str>,
    pub(crate) switch_ask: Option<SwitchTarget>,
    pub(crate) pomodoro: PomodoroState,
    pub(crate) pomodoro_custom: Option<Entity<TextField>>,
    pub(crate) pomodoro_ticker_generation: Option<u64>,
    pub(crate) frame_bench: Option<FrameBench>,
    pub(crate) startup_logged: bool,
    pub(crate) platform: crate::platform::Platform,
    pub(crate) autostart_enabled: bool,
    pub(crate) quiet_start_min: u32,
    pub(crate) quiet_end_min: u32,
    pub(crate) quiet_start_input: Option<Entity<TextField>>,
    pub(crate) quiet_end_input: Option<Entity<TextField>>,
    pub(crate) cloud_dir_input: Option<Entity<TextField>>,
    pub(crate) proxy_input: Option<Entity<TextField>>,
    pub(crate) notifier: notify::Notifier,
    pub(crate) status_notify_prev: Option<(u8, u8)>,
    pub(crate) travel_generation: u64,
    pub(crate) study_generation: u64,
    pub(crate) work_generation: u64,
    pub(crate) interest_generation: u64,
    pub(crate) auto_fish_generation: u64,
    pub(crate) fishing_phase: FishingPhase,
    pub(crate) fishing_gear: Option<pages::fishing::Gear>,
    pub(crate) fishing_fight_generation: u64,
    pub(crate) fishing_seed: u64,
    pub(crate) fishing_basket_back: Option<Route>,
    pub(crate) selected_fish: Option<usize>,
    pub(crate) update_sources: update_helpers::Sources,
    pub(crate) update_check_id: u64,
    pub(crate) source_editor: Option<(Entity<TextField>, Entity<TextField>)>,
    pub(crate) update_status: Option<String>,
    pub(crate) update_manifest: Option<piggy_core::update::UpdateManifest>,
    pub(crate) update_installed: Option<piggy_core::update::InstalledUpdate>,
    pub(crate) update_error: Option<String>,
    pub(crate) update_failures: u32,
    pub(crate) update_progress: Option<(u64, u64)>,
    pub(crate) update_fallback: Option<String>,
    pub(crate) update_cancel: Option<Arc<AtomicBool>>,
    pub(crate) update_rollback: Option<piggy_core::update::UpdateRollback>,
    pub(crate) retry_state: Option<UpdateRetryState>,
    pub(crate) retry_running: bool,
    pub(crate) retry_watch_started: bool,
    pub(crate) scene_ping_seq: i64,
    pub(crate) talk: crate::desktop_pet::Talk,
    pub(crate) desktop_feedback: Option<crate::desktop_pet::PetFeedback>,
    pub(crate) desktop_celebration: Option<Instant>,
    pub(crate) work_events: crate::work_events_server::WorkService,
    pub(crate) runtime_3d: crate::runtime_3d::Runtime3d,
    pub(crate) desktop_action_at: i64,
    pub(crate) voice_sink: Option<Box<dyn piggy_core::voice::VoiceSink>>,
    pub(crate) panel_lock: piggy_core::panel_lock::PanelLock,
    pub(crate) event_signer: Option<piggy_core::event_auth::ProcessSigner>,
    pub(crate) _window_bounds_subscription: Option<gpui::Subscription>,
    pub(crate) focus_lost_subscription: Option<gpui::Subscription>,
    pub(crate) focus_lost_hooked: bool,
    pub(crate) window_watch_since: Option<Instant>,
    pub(crate) window_save_pending: Option<(i32, i32)>,
    pub(crate) window_save_generation: u64,
    pub(crate) stats_range: StatsRange,
    pub(crate) offline_report: Option<OfflineReport>,
    pub(crate) bag_confirm: Option<String>,
    pub(crate) bag_confirm_qty: i64,
    pub(crate) bag_souvenir: Option<usize>,
    pub(crate) bag_hold_direction: i64,
    pub(crate) bag_hold_generation: u64,
    pub(crate) fish_sell_confirm: Option<Vec<usize>>,
    pub(crate) fish_selected: Vec<usize>,
    pub(crate) fish_sale_undo: Vec<FishSaleUndo>,
    pub(crate) undo_tick_running: bool,
    pub(crate) box_pokes: u8,
    pub(crate) onboarding_input: Option<Entity<TextField>>,
    pub(crate) recall_confirm: bool,
    pub(crate) startup_settled: bool,
    pub(crate) online: OnlineUiState,
}

/// Local day key with the old client's 06:00 boundary.
pub(crate) fn local_day_key(now: i64) -> String {
    Local
        .timestamp_millis_opt(now - 6 * 3_600_000)
        .single()
        .map(|value| value.format("%Y-%m-%d").to_string())
        .unwrap_or_default()
}
