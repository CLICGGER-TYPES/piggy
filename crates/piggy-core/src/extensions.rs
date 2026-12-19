//! Local extension catalog, install state and extension shelves.
//!
//! No network: the catalog is bundled in the binary. Installed state lives in
//! the native save (`extVersions`, `extData`, `extensionsRemoved`), so the
//! existing `extensions` bool map stays compatible.

use serde_json::{Value, json};

use crate::save::NativeSave;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtItem {
    pub key: &'static str,
    pub label: &'static str,
    pub emoji: &'static str,
    pub price: i64,
    pub blurb: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtShelf {
    pub emoji: &'static str,
    pub label: &'static str,
    pub currency_label: &'static str,
    pub currency_emoji: &'static str,
    pub items: &'static [ExtItem],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtensionInfo {
    pub key: &'static str,
    pub label: &'static str,
    pub emoji: &'static str,
    pub description: &'static str,
    pub latest: &'static str,
    pub builtin: bool,
    pub shelf: Option<ExtShelf>,
}

const PIGGYBANK_ITEMS: &[ExtItem] = &[
    ExtItem {
        key: "coin",
        label: "纪念币",
        emoji: "🪙",
        price: 10,
        blurb: "存钱罐自己铸的小硬币。",
    },
    ExtItem {
        key: "vault",
        label: "小保险箱",
        emoji: "🔐",
        price: 50,
        blurb: "把零钱锁起来，假装自己很会理财。",
    },
];

pub const EXTENSIONS: &[ExtensionInfo] = &[
    ExtensionInfo {
        key: "pomodoro",
        label: "番茄钟",
        emoji: "🍅",
        description: "专注 15 / 25 / 45 分钟，猪安静陪着你，每完成一个都有奖励。",
        latest: "1.1.0",
        builtin: true,
        shelf: None,
    },
    ExtensionInfo {
        key: "fishing",
        label: "钓鱼",
        emoji: "🎣",
        description: "抛竿、看准时机提竿，钓到的鱼进鱼篓，可以喂猪或卖钱。",
        latest: "1.1.0",
        builtin: true,
        shelf: None,
    },
    ExtensionInfo {
        key: "piggybank",
        label: "存钱罐",
        emoji: "🐷",
        description: "本地示例扩展：安装送 100 存钱币，货架可用存钱币换纪念币。",
        latest: "1.0.0",
        builtin: false,
        shelf: Some(ExtShelf {
            emoji: "🐷",
            label: "存钱罐",
            currency_label: "存钱币",
            currency_emoji: "🪙",
            items: PIGGYBANK_ITEMS,
        }),
    },
    ExtensionInfo {
        key: "farm",
        label: "小农场",
        emoji: "🌾",
        description: "开垦农田，照料多季作物，在仓库出售收成赚金币。",
        latest: "1.0.0",
        builtin: true,
        shelf: None,
    },
    ExtensionInfo {
        key: "mine",
        label: "矿洞挖矿",
        emoji: "⛏️",
        description: "循着矿脉向下挖掘，收集宝石，出售矿石升级装备。",
        latest: "1.0.0",
        builtin: true,
        shelf: None,
    },
];

pub fn extension_by_key(key: &str) -> Option<&'static ExtensionInfo> {
    EXTENSIONS.iter().find(|entry| entry.key == key)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtStatus {
    pub key: &'static str,
    pub label: &'static str,
    pub emoji: &'static str,
    pub description: &'static str,
    pub version: String,
    pub latest: &'static str,
    pub installed: bool,
    pub enabled: bool,
    pub builtin: bool,
    pub update_available: bool,
    pub balance: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtShelfView {
    pub extension: &'static str,
    pub emoji: &'static str,
    pub label: &'static str,
    pub currency_label: &'static str,
    pub currency_emoji: &'static str,
    pub balance: i64,
    pub items: &'static [ExtItem],
}

fn removed(save: &NativeSave) -> Vec<String> {
    save.owner
        .get("extensionsRemoved")
        .and_then(Value::as_array)
        .map(|entries| {
            entries
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

fn versions(save: &NativeSave) -> serde_json::Map<String, Value> {
    save.owner
        .get("extVersions")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default()
}

pub fn installed_version(save: &NativeSave, key: &str) -> Option<String> {
    if removed(save).iter().any(|removed| removed == key) {
        return None;
    }
    if let Some(version) = versions(save).get(key).and_then(Value::as_str) {
        return Some(version.to_string());
    }
    extension_by_key(key)
        .filter(|entry| entry.builtin)
        .map(|_| "1.0.0".to_string())
}

pub fn installed(save: &NativeSave, key: &str) -> bool {
    installed_version(save, key).is_some()
}

pub fn enabled(save: &NativeSave, key: &str) -> bool {
    installed(save, key)
        && save
            .owner
            .get("extensions")
            .and_then(|map| map.get(key))
            .and_then(Value::as_bool)
            .unwrap_or(true)
}

pub fn balance(save: &NativeSave, key: &str) -> i64 {
    save.owner
        .get("extData")
        .and_then(|data| data.get(key))
        .and_then(|data| data.get("balance"))
        .and_then(Value::as_i64)
        .unwrap_or(0)
}

fn set_balance(save: &mut NativeSave, key: &str, value: i64) {
    if let Some(owner) = save.owner.as_object_mut() {
        let data = owner.entry("extData").or_insert_with(|| json!({}));
        if let Some(data) = data.as_object_mut() {
            let entry = data
                .entry(key)
                .or_insert_with(|| json!({"balance":0,"inventory":{}}));
            if let Some(entry) = entry.as_object_mut() {
                entry.insert("balance".to_string(), json!(value));
            }
        }
    }
}

fn set_version(save: &mut NativeSave, key: &str, version: &str) {
    if let Some(owner) = save.owner.as_object_mut() {
        let versions = owner.entry("extVersions").or_insert_with(|| json!({}));
        if let Some(versions) = versions.as_object_mut() {
            versions.insert(key.to_string(), json!(version));
        }
        let enabled = owner.entry("extensions").or_insert_with(|| json!({}));
        if let Some(enabled) = enabled.as_object_mut() {
            enabled.insert(key.to_string(), json!(true));
        }
    }
}

pub fn install(save: &mut NativeSave, key: &str) -> Result<String, String> {
    let entry = extension_by_key(key).ok_or_else(|| "扩展不存在".to_string())?;
    if installed(save, key) {
        return Err("已经安装".to_string());
    }
    if let Some(owner) = save.owner.as_object_mut()
        && let Some(removed) = owner
            .get_mut("extensionsRemoved")
            .and_then(Value::as_array_mut)
    {
        removed.retain(|value| value.as_str() != Some(key));
    }
    set_version(save, key, entry.latest);
    if key == "piggybank" && balance(save, key) == 0 {
        set_balance(save, key, 100);
    }
    Ok(entry.latest.to_string())
}

pub fn upgrade(save: &mut NativeSave, key: &str) -> Result<String, String> {
    let entry = extension_by_key(key).ok_or_else(|| "扩展不存在".to_string())?;
    let current = installed_version(save, key).ok_or_else(|| "还没安装".to_string())?;
    if current == entry.latest {
        return Err("已经是最新版本".to_string());
    }
    set_version(save, key, entry.latest);
    Ok(entry.latest.to_string())
}

pub fn remove(save: &mut NativeSave, key: &str) -> Result<(), String> {
    if !installed(save, key) {
        return Err("还没安装".to_string());
    }
    match key {
        "farm" => save.farm = Default::default(),
        "mine" => save.mine = Default::default(),
        _ => {}
    }
    if let Some(owner) = save.owner.as_object_mut() {
        let removed = owner
            .entry("extensionsRemoved")
            .or_insert_with(|| json!([]));
        if let Some(removed) = removed.as_array_mut()
            && !removed.iter().any(|value| value.as_str() == Some(key))
        {
            removed.push(json!(key));
        }
        for field in ["extVersions", "extData"] {
            if let Some(map) = owner.get_mut(field).and_then(Value::as_object_mut) {
                map.remove(key);
            }
        }
    }
    Ok(())
}

pub fn set_enabled(save: &mut NativeSave, key: &str, on: bool) {
    if let Some(owner) = save.owner.as_object_mut() {
        let enabled = owner.entry("extensions").or_insert_with(|| json!({}));
        if let Some(enabled) = enabled.as_object_mut() {
            enabled.insert(key.to_string(), json!(on));
        }
    }
}

pub fn statuses(save: &NativeSave) -> Vec<ExtStatus> {
    EXTENSIONS
        .iter()
        .map(|entry| {
            let version = installed_version(save, entry.key);
            ExtStatus {
                key: entry.key,
                label: entry.label,
                emoji: entry.emoji,
                description: entry.description,
                version: version.clone().unwrap_or_default(),
                latest: entry.latest,
                installed: version.is_some(),
                enabled: enabled(save, entry.key),
                builtin: entry.builtin,
                update_available: version
                    .as_deref()
                    .is_some_and(|value| value != entry.latest),
                balance: balance(save, entry.key),
            }
        })
        .collect()
}

pub fn shelves(save: &NativeSave) -> Vec<ExtShelfView> {
    EXTENSIONS
        .iter()
        .filter(|entry| enabled(save, entry.key))
        .filter_map(|entry| {
            entry.shelf.map(|shelf| ExtShelfView {
                extension: entry.key,
                emoji: shelf.emoji,
                label: shelf.label,
                currency_label: shelf.currency_label,
                currency_emoji: shelf.currency_emoji,
                balance: balance(save, entry.key),
                items: shelf.items,
            })
        })
        .collect()
}

pub fn buy_item(save: &mut NativeSave, extension: &str, item_key: &str) -> Result<i64, String> {
    if !enabled(save, extension) {
        return Err("扩展未启用".to_string());
    }
    let entry = extension_by_key(extension).ok_or_else(|| "扩展不存在".to_string())?;
    let shelf = entry.shelf.ok_or_else(|| "这个扩展没有货架".to_string())?;
    let item = shelf
        .items
        .iter()
        .find(|item| item.key == item_key)
        .ok_or_else(|| "商品不存在".to_string())?;
    let current = balance(save, extension);
    if current < item.price {
        return Err(format!("{} 不够", shelf.currency_label));
    }
    let left = current - item.price;
    set_balance(save, extension, left);
    if let Some(owner) = save.owner.as_object_mut() {
        let data = owner.entry("extData").or_insert_with(|| json!({}));
        if let Some(data) = data.as_object_mut() {
            let entry = data
                .entry(extension)
                .or_insert_with(|| json!({"balance":0,"inventory":{}}));
            if let Some(entry) = entry.as_object_mut() {
                let inventory = entry.entry("inventory").or_insert_with(|| json!({}));
                if let Some(inventory) = inventory.as_object_mut() {
                    let count = inventory.get(item_key).and_then(Value::as_i64).unwrap_or(0) + 1;
                    inventory.insert(item_key.to_string(), json!(count));
                }
            }
        }
    }
    Ok(left)
}

pub fn ensure_defaults(save: &mut NativeSave) {
    if let Some(owner) = save.owner.as_object_mut() {
        let versions = owner.entry("extVersions").or_insert_with(|| json!({}));
        if let Some(versions) = versions.as_object_mut() {
            for entry in EXTENSIONS.iter().filter(|entry| entry.builtin) {
                versions.entry(entry.key).or_insert_with(|| json!("1.0.0"));
            }
        }
        owner.entry("extData").or_insert_with(|| json!({}));
        owner
            .entry("extensionsRemoved")
            .or_insert_with(|| json!([]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn save() -> NativeSave {
        let mut save = NativeSave::empty();
        save.owner = json!({"coins": 1000, "extensions": {}, "extensionsRemoved": []});
        ensure_defaults(&mut save);
        save
    }

    #[test]
    fn catalog_has_builtins_and_local_examples() {
        assert_eq!(EXTENSIONS.len(), 5);
        assert!(extension_by_key("piggybank").unwrap().shelf.is_some());
        assert!(extension_by_key("missing").is_none());
        assert_eq!(
            installed_version(&save(), "fishing"),
            Some("1.0.0".to_string())
        );
    }

    #[test]
    fn install_upgrade_remove_and_enable() {
        let mut save = save();
        assert!(!installed(&save, "piggybank"));
        assert_eq!(install(&mut save, "piggybank").unwrap(), "1.0.0");
        assert!(installed(&save, "piggybank"));
        assert_eq!(balance(&save, "piggybank"), 100);
        assert_eq!(upgrade(&mut save, "fishing").unwrap(), "1.1.0");
        assert_eq!(
            installed_version(&save, "fishing"),
            Some("1.1.0".to_string())
        );
        set_enabled(&mut save, "piggybank", false);
        assert!(!enabled(&save, "piggybank"));
        assert!(shelves(&save).is_empty());
        set_enabled(&mut save, "piggybank", true);
        assert_eq!(shelves(&save).len(), 1);
        remove(&mut save, "piggybank").unwrap();
        assert!(!installed(&save, "piggybank"));
        assert_eq!(install(&mut save, "piggybank").unwrap(), "1.0.0");
    }

    #[test]
    fn buy_checks_balance_and_records_inventory() {
        let mut save = save();
        install(&mut save, "piggybank").unwrap();
        assert_eq!(buy_item(&mut save, "piggybank", "coin").unwrap(), 90);
        assert_eq!(balance(&save, "piggybank"), 90);
        assert_eq!(save.owner["extData"]["piggybank"]["inventory"]["coin"], 1);
        assert_eq!(buy_item(&mut save, "piggybank", "vault"), Ok(40));
        assert!(buy_item(&mut save, "piggybank", "vault").is_err());
    }

    #[test]
    fn statuses_mark_updates_and_installed_state() {
        let mut save = save();
        let catalog = statuses(&save);
        let fishing = catalog.iter().find(|entry| entry.key == "fishing").unwrap();
        assert!(fishing.installed);
        assert!(fishing.update_available);
        for key in ["farm", "mine"] {
            let game = catalog.iter().find(|entry| entry.key == key).unwrap();
            assert!(game.builtin && game.installed && game.enabled && !game.update_available);
            set_enabled(&mut save, key, false);
            assert!(!enabled(&save, key));
            remove(&mut save, key).unwrap();
            assert!(!installed(&save, key));
            install(&mut save, key).unwrap();
            assert!(enabled(&save, key));
        }
    }
}
