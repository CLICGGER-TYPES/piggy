//! Built-in extension registry, frozen from the old `data/extensions.js`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtensionInfo {
    pub key: &'static str,
    pub label: &'static str,
    pub emoji: &'static str,
    pub description: &'static str,
}

pub const EXTENSIONS: &[ExtensionInfo] = &[
    ExtensionInfo {
        key: "pomodoro",
        label: "番茄钟",
        emoji: "🍅",
        description: "专注 15 / 25 / 45 分钟，猪安静陪着你，每完成一个都有奖励。",
    },
    ExtensionInfo {
        key: "fishing",
        label: "钓鱼",
        emoji: "🎣",
        description: "抛竿、看准时机提竿，钓到的鱼进鱼篓，可以喂猪或卖钱。",
    },
];

pub fn extension_by_key(key: &str) -> Option<&'static ExtensionInfo> {
    EXTENSIONS.iter().find(|entry| entry.key == key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_extensions_match_the_old_two() {
        assert_eq!(EXTENSIONS.len(), 2);
        assert_eq!(EXTENSIONS[0].key, "pomodoro");
        assert_eq!(EXTENSIONS[1].key, "fishing");
        assert!(extension_by_key("missing").is_none());
    }
}
