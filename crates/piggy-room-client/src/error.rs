//! Central error-code → user-message mapping.
//!
//! Everything user-facing lives here; UI code should call [`ClientError::zh`] /
//! [`ClientError::en`] instead of matching wire codes again.

use serde::Serialize;

/// Stable client-facing error categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ClientErrorCode {
    RoomNotFound,
    RoomFull,
    TokenInvalid,
    ProtocolMismatch,
    Kicked,
    SeatInUse,
    RateLimited,
    AlreadyInRoom,
    NameTaken,
    RoomClosed,
    Network,
    Timeout,
    Server,
    Busy,
    InviteInvalid,
    Banned,
    WhitelistDenied,
    BadPassword,
    BadAccessKey,
    Unknown,
}

impl ClientErrorCode {
    pub const ALL: [ClientErrorCode; 20] = [
        ClientErrorCode::RoomNotFound,
        ClientErrorCode::RoomFull,
        ClientErrorCode::TokenInvalid,
        ClientErrorCode::ProtocolMismatch,
        ClientErrorCode::Kicked,
        ClientErrorCode::SeatInUse,
        ClientErrorCode::RateLimited,
        ClientErrorCode::AlreadyInRoom,
        ClientErrorCode::NameTaken,
        ClientErrorCode::RoomClosed,
        ClientErrorCode::Network,
        ClientErrorCode::Timeout,
        ClientErrorCode::Server,
        ClientErrorCode::Busy,
        ClientErrorCode::InviteInvalid,
        ClientErrorCode::Banned,
        ClientErrorCode::WhitelistDenied,
        ClientErrorCode::BadPassword,
        ClientErrorCode::BadAccessKey,
        ClientErrorCode::Unknown,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            ClientErrorCode::RoomNotFound => "room_not_found",
            ClientErrorCode::RoomFull => "room_full",
            ClientErrorCode::TokenInvalid => "token_invalid",
            ClientErrorCode::ProtocolMismatch => "protocol_mismatch",
            ClientErrorCode::Kicked => "kicked",
            ClientErrorCode::SeatInUse => "seat_in_use",
            ClientErrorCode::RateLimited => "rate_limited",
            ClientErrorCode::AlreadyInRoom => "already_in_room",
            ClientErrorCode::NameTaken => "name_taken",
            ClientErrorCode::RoomClosed => "room_closed",
            ClientErrorCode::Network => "network",
            ClientErrorCode::Timeout => "timeout",
            ClientErrorCode::Server => "server",
            ClientErrorCode::Busy => "busy",
            ClientErrorCode::InviteInvalid => "invite_invalid",
            ClientErrorCode::Banned => "banned",
            ClientErrorCode::WhitelistDenied => "whitelist_denied",
            ClientErrorCode::BadPassword => "bad_password",
            ClientErrorCode::BadAccessKey => "bad_access_key",
            ClientErrorCode::Unknown => "unknown",
        }
    }

    /// Simplified Chinese copy. One line per code, kept beside the English copy.
    pub const fn zh(self) -> &'static str {
        match self {
            ClientErrorCode::RoomNotFound => "房间不存在或已关闭",
            ClientErrorCode::RoomFull => "房间已满",
            ClientErrorCode::TokenInvalid => "加入凭证无效或已过期",
            ClientErrorCode::ProtocolMismatch => "客户端与服务端版本不匹配",
            ClientErrorCode::Kicked => "你已被移出房间",
            ClientErrorCode::SeatInUse => "座位仍被旧连接占用",
            ClientErrorCode::RateLimited => "操作太频繁，请稍后再试",
            ClientErrorCode::AlreadyInRoom => "已在其他房间中",
            ClientErrorCode::NameTaken => "昵称已被占用",
            ClientErrorCode::RoomClosed => "房间已关闭",
            ClientErrorCode::Network => "网络连接中断",
            ClientErrorCode::Timeout => "连接超时",
            ClientErrorCode::Server => "服务器暂时不可用",
            ClientErrorCode::Busy => "请等待上一个操作完成",
            ClientErrorCode::InviteInvalid => "邀请串格式不正确",
            ClientErrorCode::Banned => "你已被禁止进入该房间",
            ClientErrorCode::WhitelistDenied => "该房间仅允许白名单玩家",
            ClientErrorCode::BadPassword => "房间密码不正确",
            ClientErrorCode::BadAccessKey => "服务器访问密钥不正确",
            ClientErrorCode::Unknown => "未知错误",
        }
    }

    pub const fn en(self) -> &'static str {
        match self {
            ClientErrorCode::RoomNotFound => "Room not found or already closed",
            ClientErrorCode::RoomFull => "Room is full",
            ClientErrorCode::TokenInvalid => "Join credential is invalid or expired",
            ClientErrorCode::ProtocolMismatch => "Client and server protocol versions do not match",
            ClientErrorCode::Kicked => "You were removed from the room",
            ClientErrorCode::SeatInUse => "Seat is still attached to another connection",
            ClientErrorCode::RateLimited => "Too many requests, please retry shortly",
            ClientErrorCode::AlreadyInRoom => "Already in another room",
            ClientErrorCode::NameTaken => "Name is already taken",
            ClientErrorCode::RoomClosed => "Room has been closed",
            ClientErrorCode::Network => "Network connection lost",
            ClientErrorCode::Timeout => "Connection timed out",
            ClientErrorCode::Server => "Server is temporarily unavailable",
            ClientErrorCode::Busy => "Please wait for the previous operation",
            ClientErrorCode::InviteInvalid => "Invite link is invalid",
            ClientErrorCode::Banned => "You are banned from this room",
            ClientErrorCode::WhitelistDenied => "This room only allows whitelisted players",
            ClientErrorCode::BadPassword => "Room password is incorrect",
            ClientErrorCode::BadAccessKey => "Server access key is incorrect",
            ClientErrorCode::Unknown => "Unknown error",
        }
    }

    /// Whether [`crate::RoomClient`] may retry automatically.
    pub const fn retryable(self) -> bool {
        matches!(
            self,
            ClientErrorCode::Network
                | ClientErrorCode::Timeout
                | ClientErrorCode::RateLimited
                | ClientErrorCode::SeatInUse
                | ClientErrorCode::Server
        )
    }

    /// Map a protocol wire code to a client category. Unknown strings stay
    /// distinguishable through [`ClientError::detail`].
    pub fn from_wire(code: &str) -> Self {
        match code {
            "UNKNOWN_ROOM" => Self::RoomNotFound,
            "ROOM_FULL" => Self::RoomFull,
            "UNAUTHORIZED" | "TOKEN_CONSUMED" | "TOKEN_ROOM_MISMATCH" => Self::TokenInvalid,
            "TOKEN_IN_USE" => Self::SeatInUse,
            "UNSUPPORTED_PROTOCOL" => Self::ProtocolMismatch,
            "KICKED" | "KICK" => Self::Kicked,
            "RATE_LIMITED" => Self::RateLimited,
            "ALREADY_IN_ROOM" => Self::AlreadyInRoom,
            "NAME_TAKEN" => Self::NameTaken,
            "ROOM_CLOSED" => Self::RoomClosed,
            "BANNED" => Self::Banned,
            "WHITELIST_DENIED" => Self::WhitelistDenied,
            "BAD_PASSWORD" => Self::BadPassword,
            "BAD_ACCESS_KEY" => Self::BadAccessKey,
            "ROOM_LIMIT" | "CONNECTION_LIMIT" | "INTERNAL" => Self::Server,
            _ => Self::Unknown,
        }
    }
}

/// A client-facing error with its centralized copy and optional diagnostic text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ClientError {
    pub code: ClientErrorCode,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

impl ClientError {
    pub const fn new(code: ClientErrorCode) -> Self {
        Self { code, detail: None }
    }

    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn from_wire(code: &str, detail: Option<String>) -> Self {
        let mut error = Self::new(ClientErrorCode::from_wire(code));
        if error.code == ClientErrorCode::Unknown {
            error.detail = Some(match detail {
                Some(detail) => format!("{code}: {detail}"),
                None => code.to_string(),
            });
        } else {
            error.detail = detail;
        }
        error
    }

    pub fn zh(&self) -> &'static str {
        self.code.zh()
    }

    pub fn en(&self) -> &'static str {
        self.code.en()
    }

    pub fn retryable(&self) -> bool {
        self.code.retryable()
    }
}

impl std::fmt::Display for ClientError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.detail {
            Some(detail) => write!(f, "{} ({}): {detail}", self.code.as_str(), self.en()),
            None => write!(f, "{}: {}", self.code.as_str(), self.en()),
        }
    }
}

impl std::error::Error for ClientError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_code_has_chinese_and_english_copy() {
        let mut zh = std::collections::HashSet::new();
        let mut en = std::collections::HashSet::new();
        for code in ClientErrorCode::ALL {
            assert!(!code.zh().is_empty(), "{code:?}");
            assert!(!code.en().is_empty(), "{code:?}");
            assert!(code.zh().chars().any(|c| c >= '\u{4e00}'), "{code:?}");
            assert!(code.en().is_ascii(), "{code:?}");
            assert!(zh.insert(code.zh()), "duplicate zh copy for {code:?}");
            assert!(en.insert(code.en()), "duplicate en copy for {code:?}");
        }
        assert_eq!(zh.len(), ClientErrorCode::ALL.len());
        assert_eq!(en.len(), ClientErrorCode::ALL.len());
    }

    #[test]
    fn required_wire_mappings_are_stable() {
        assert_eq!(
            ClientErrorCode::from_wire("UNKNOWN_ROOM"),
            ClientErrorCode::RoomNotFound
        );
        assert_eq!(
            ClientErrorCode::from_wire("ROOM_FULL"),
            ClientErrorCode::RoomFull
        );
        assert_eq!(
            ClientErrorCode::from_wire("TOKEN_CONSUMED"),
            ClientErrorCode::TokenInvalid
        );
        assert_eq!(
            ClientErrorCode::from_wire("UNSUPPORTED_PROTOCOL"),
            ClientErrorCode::ProtocolMismatch
        );
        assert_eq!(
            ClientErrorCode::from_wire("KICKED"),
            ClientErrorCode::Kicked
        );
        assert_eq!(
            ClientErrorCode::from_wire("TOKEN_IN_USE"),
            ClientErrorCode::SeatInUse
        );
        assert_eq!(
            ClientErrorCode::from_wire("BANNED"),
            ClientErrorCode::Banned
        );
        assert_eq!(
            ClientErrorCode::from_wire("WHITELIST_DENIED"),
            ClientErrorCode::WhitelistDenied
        );
    }

    #[test]
    fn all_protocol_codes_map_to_copy() {
        for code in piggy_room::protocol::ErrorCode::ALL {
            let mapped = ClientErrorCode::from_wire(code.as_str());
            assert!(!mapped.zh().is_empty(), "{}", code.as_str());
            assert!(!mapped.en().is_empty(), "{}", code.as_str());
        }
    }

    #[test]
    fn unknown_keeps_raw_wire_code() {
        let error = ClientError::from_wire("SOMETHING_NEW", Some("detail".to_string()));
        assert_eq!(error.code, ClientErrorCode::Unknown);
        assert!(error.detail.unwrap().contains("SOMETHING_NEW"));
    }

    #[test]
    fn retryable_set_is_explicit() {
        for code in ClientErrorCode::ALL {
            let expected = matches!(
                code,
                ClientErrorCode::Network
                    | ClientErrorCode::Timeout
                    | ClientErrorCode::RateLimited
                    | ClientErrorCode::SeatInUse
                    | ClientErrorCode::Server
            );
            assert_eq!(code.retryable(), expected, "{code:?}");
        }
        assert!(!ClientErrorCode::Kicked.retryable());
    }
}
