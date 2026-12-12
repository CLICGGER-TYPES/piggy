//! Wire protocol v1 for the self-hosted room service.
//!
//! Frames are newline-delimited JSON objects over TCP. This module owns the
//! frame shapes, the stable error-code table and the typed payload parsers; it
//! performs no I/O so it can be unit tested directly.

use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Protocol identifier carried in `hello` and `welcome`.
pub const PROTOCOL: &str = "piggy-room/1";
/// Additive revision for the optional `player.pig` field. Old clients ignore
/// unknown fields; new clients only render pigs when this is present.
pub const PIG_POSE_VERSION: u8 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PigPose {
    pub name: String,
    pub skin: String,
    pub action: String,
    /// Normalized stage coordinates in 0..=1000.
    pub x: u16,
    pub y: u16,
    pub at_ms: i64,
    #[serde(default = "pose_version")]
    pub version: u8,
}

fn pose_version() -> u8 {
    PIG_POSE_VERSION
}

impl PigPose {
    pub fn valid(&self) -> bool {
        self.version == PIG_POSE_VERSION
            && self.x <= 1000
            && self.y <= 1000
            && !self.name.trim().is_empty()
            && self.name.chars().count() <= 24
            && self.skin.chars().count() <= 32
            && self.action.chars().count() <= 32
    }
}
/// Hard cap for a single client frame, including the newline.
pub const MAX_FRAME_BYTES: usize = 8192;

/// Maximum accepted operation name length.
const MAX_OP_LEN: usize = 32;

/// Stable, enumerable error codes. Never renumber an existing code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorCode {
    MalformedFrame,
    FrameTooLarge,
    UnsupportedProtocol,
    NotHello,
    AlreadyHello,
    UnknownCommand,
    BadRequest,
    RateLimited,
    UnknownRoom,
    RoomFull,
    BadRoomCode,
    Unauthorized,
    TokenRoomMismatch,
    TokenConsumed,
    TokenInUse,
    AlreadyInRoom,
    NotInRoom,
    NameTaken,
    Replay,
    RoomLimit,
    ConnectionLimit,
    RoomClosed,
    Internal,
    Kicked,
    Banned,
    WhitelistDenied,
    BadPassword,
    BadAccessKey,
}

impl ErrorCode {
    /// Every code, in stable id order. Used by tests and future docs generators.
    pub const ALL: [ErrorCode; 28] = [
        ErrorCode::MalformedFrame,
        ErrorCode::FrameTooLarge,
        ErrorCode::UnsupportedProtocol,
        ErrorCode::NotHello,
        ErrorCode::AlreadyHello,
        ErrorCode::UnknownCommand,
        ErrorCode::BadRequest,
        ErrorCode::RateLimited,
        ErrorCode::UnknownRoom,
        ErrorCode::RoomFull,
        ErrorCode::BadRoomCode,
        ErrorCode::Unauthorized,
        ErrorCode::TokenRoomMismatch,
        ErrorCode::TokenConsumed,
        ErrorCode::TokenInUse,
        ErrorCode::AlreadyInRoom,
        ErrorCode::NotInRoom,
        ErrorCode::NameTaken,
        ErrorCode::Replay,
        ErrorCode::RoomLimit,
        ErrorCode::ConnectionLimit,
        ErrorCode::RoomClosed,
        ErrorCode::Internal,
        ErrorCode::Kicked,
        ErrorCode::Banned,
        ErrorCode::WhitelistDenied,
        ErrorCode::BadPassword,
        ErrorCode::BadAccessKey,
    ];

    pub const fn id(self) -> u16 {
        match self {
            ErrorCode::MalformedFrame => 1,
            ErrorCode::FrameTooLarge => 2,
            ErrorCode::UnsupportedProtocol => 3,
            ErrorCode::NotHello => 4,
            ErrorCode::AlreadyHello => 5,
            ErrorCode::UnknownCommand => 6,
            ErrorCode::BadRequest => 7,
            ErrorCode::RateLimited => 8,
            ErrorCode::UnknownRoom => 9,
            ErrorCode::RoomFull => 10,
            ErrorCode::BadRoomCode => 11,
            ErrorCode::Unauthorized => 12,
            ErrorCode::TokenRoomMismatch => 13,
            ErrorCode::TokenConsumed => 14,
            ErrorCode::TokenInUse => 15,
            ErrorCode::AlreadyInRoom => 16,
            ErrorCode::NotInRoom => 17,
            ErrorCode::NameTaken => 18,
            ErrorCode::Replay => 19,
            ErrorCode::RoomLimit => 20,
            ErrorCode::ConnectionLimit => 21,
            ErrorCode::RoomClosed => 22,
            ErrorCode::Internal => 23,
            ErrorCode::Kicked => 24,
            ErrorCode::Banned => 25,
            ErrorCode::WhitelistDenied => 26,
            ErrorCode::BadPassword => 27,
            ErrorCode::BadAccessKey => 28,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            ErrorCode::MalformedFrame => "MALFORMED_FRAME",
            ErrorCode::FrameTooLarge => "FRAME_TOO_LARGE",
            ErrorCode::UnsupportedProtocol => "UNSUPPORTED_PROTOCOL",
            ErrorCode::NotHello => "NOT_HELLO",
            ErrorCode::AlreadyHello => "ALREADY_HELLO",
            ErrorCode::UnknownCommand => "UNKNOWN_COMMAND",
            ErrorCode::BadRequest => "BAD_REQUEST",
            ErrorCode::RateLimited => "RATE_LIMITED",
            ErrorCode::UnknownRoom => "UNKNOWN_ROOM",
            ErrorCode::RoomFull => "ROOM_FULL",
            ErrorCode::BadRoomCode => "BAD_ROOM_CODE",
            ErrorCode::Unauthorized => "UNAUTHORIZED",
            ErrorCode::TokenRoomMismatch => "TOKEN_ROOM_MISMATCH",
            ErrorCode::TokenConsumed => "TOKEN_CONSUMED",
            ErrorCode::TokenInUse => "TOKEN_IN_USE",
            ErrorCode::AlreadyInRoom => "ALREADY_IN_ROOM",
            ErrorCode::NotInRoom => "NOT_IN_ROOM",
            ErrorCode::NameTaken => "NAME_TAKEN",
            ErrorCode::Replay => "REPLAY",
            ErrorCode::RoomLimit => "ROOM_LIMIT",
            ErrorCode::ConnectionLimit => "CONNECTION_LIMIT",
            ErrorCode::RoomClosed => "ROOM_CLOSED",
            ErrorCode::Internal => "INTERNAL",
            ErrorCode::Kicked => "KICKED",
            ErrorCode::Banned => "BANNED",
            ErrorCode::WhitelistDenied => "WHITELIST_DENIED",
            ErrorCode::BadPassword => "BAD_PASSWORD",
            ErrorCode::BadAccessKey => "BAD_ACCESS_KEY",
        }
    }

    const fn default_status(self) -> Option<u16> {
        match self {
            ErrorCode::Kicked => Some(410),
            ErrorCode::Banned
            | ErrorCode::WhitelistDenied
            | ErrorCode::BadPassword
            | ErrorCode::BadAccessKey => Some(403),
            _ => None,
        }
    }

    const fn default_message(self) -> &'static str {
        match self {
            ErrorCode::MalformedFrame => "frame is not a valid JSON object",
            ErrorCode::FrameTooLarge => "frame exceeds the size limit",
            ErrorCode::UnsupportedProtocol => "protocol version is not supported",
            ErrorCode::NotHello => "hello is required before other operations",
            ErrorCode::AlreadyHello => "hello was already accepted",
            ErrorCode::UnknownCommand => "unknown operation",
            ErrorCode::BadRequest => "request payload is missing or invalid",
            ErrorCode::RateLimited => "too many requests on this connection",
            ErrorCode::UnknownRoom => "room does not exist",
            ErrorCode::RoomFull => "room is full",
            ErrorCode::BadRoomCode => "room code is malformed",
            ErrorCode::Unauthorized => "join credential is not valid",
            ErrorCode::TokenRoomMismatch => "join credential belongs to another room",
            ErrorCode::TokenConsumed => "join credential was already revoked",
            ErrorCode::TokenInUse => "seat is still attached to another connection",
            ErrorCode::AlreadyInRoom => "this connection already holds a seat",
            ErrorCode::NotInRoom => "join credential has no live seat",
            ErrorCode::NameTaken => "name is already used in this room",
            ErrorCode::Replay => "request id was already used on this connection",
            ErrorCode::RoomLimit => "room capacity on this server is exhausted",
            ErrorCode::ConnectionLimit => "connection capacity on this server is exhausted",
            ErrorCode::RoomClosed => "room was closed",
            ErrorCode::Internal => "internal server error",
            ErrorCode::Kicked => "you were removed from the room by the host",
            ErrorCode::Banned => "you are banned from this room",
            ErrorCode::WhitelistDenied => "this room only allows whitelisted players",
            ErrorCode::BadPassword => "room password is incorrect",
            ErrorCode::BadAccessKey => "server access key is incorrect",
        }
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A protocol error ready to be serialized into an `error` reply.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RoomError {
    pub id: u16,
    pub code: &'static str,
    pub message: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_after_ms: Option<u64>,
    /// Optional HTTP-style status used by admin actions (kick = 410 Gone).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<u16>,
}

impl RoomError {
    pub const fn new(code: ErrorCode) -> Self {
        Self {
            id: code.id(),
            code: code.as_str(),
            message: code.default_message(),
            retry_after_ms: None,
            status: code.default_status(),
        }
    }

    pub const fn with_message(mut self, message: &'static str) -> Self {
        self.message = message;
        self
    }

    pub const fn with_retry_after(mut self, retry_after_ms: u64) -> Self {
        self.retry_after_ms = Some(retry_after_ms);
        self
    }

    pub const fn with_status(mut self, status: u16) -> Self {
        self.status = Some(status);
        self
    }

    pub fn is(&self, code: ErrorCode) -> bool {
        self.id == code.id()
    }
}

impl fmt::Display for RoomError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for RoomError {}

impl From<ErrorCode> for RoomError {
    fn from(code: ErrorCode) -> Self {
        RoomError::new(code)
    }
}

/// Inbound request frame.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Request {
    pub id: Option<u64>,
    pub op: String,
    pub data: Value,
}

impl Request {
    pub fn new(id: Option<u64>, op: &str, data: Value) -> Self {
        Self {
            id,
            op: op.to_string(),
            data,
        }
    }

    /// Serialize as one NDJSON line (newline included).
    pub fn to_line(&self) -> Vec<u8> {
        let mut line = serde_json::to_vec(self).expect("request serializes");
        line.push(b'\n');
        line
    }
}

/// Server frame as seen by a client. `Reply` keeps `&'static str` for outbound
/// construction, so inbound parsing uses this owned-string mirror.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct InboundReply {
    pub op: String,
    #[serde(default)]
    pub re: Option<u64>,
    #[serde(default)]
    pub data: Option<Value>,
}

/// Outbound reply/event frame.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Reply {
    pub op: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub re: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

impl Reply {
    pub fn ok(re: Option<u64>, data: Value) -> Self {
        Self {
            op: "ok",
            re,
            data: Some(data),
        }
    }

    pub fn welcome(data: Value) -> Self {
        Self {
            op: "welcome",
            re: None,
            data: Some(data),
        }
    }

    pub fn event(data: Value) -> Self {
        Self {
            op: "event",
            re: None,
            data: Some(data),
        }
    }

    pub fn error(re: Option<u64>, err: RoomError) -> Self {
        Self {
            op: "error",
            re,
            data: Some(serde_json::to_value(err).expect("error serializes")),
        }
    }

    /// Serialize as one NDJSON line (newline included).
    pub fn to_line(&self) -> Vec<u8> {
        let mut line = serde_json::to_vec(self).expect("reply serializes");
        line.push(b'\n');
        line
    }
}

/// Parse one inbound line into a request. `max_frame` includes the (already
/// stripped) newline allowance; callers use the same limit as the reader.
pub fn parse_request(bytes: &[u8], max_frame: usize) -> Result<Request, RoomError> {
    if bytes.len() > max_frame {
        return Err(RoomError::new(ErrorCode::FrameTooLarge));
    }
    let text = std::str::from_utf8(bytes).map_err(|_| RoomError::new(ErrorCode::MalformedFrame))?;
    if text.trim().is_empty() {
        return Err(RoomError::new(ErrorCode::MalformedFrame));
    }
    let value: Value =
        serde_json::from_str(text).map_err(|_| RoomError::new(ErrorCode::MalformedFrame))?;
    let obj = value
        .as_object()
        .ok_or_else(|| RoomError::new(ErrorCode::MalformedFrame))?;

    let op = obj
        .get("op")
        .and_then(Value::as_str)
        .filter(|op| !op.is_empty() && op.len() <= MAX_OP_LEN)
        .ok_or_else(|| RoomError::new(ErrorCode::MalformedFrame))?;
    if !op
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b == b'_' || b.is_ascii_digit())
    {
        return Err(RoomError::new(ErrorCode::MalformedFrame));
    }

    let id = match obj.get("id") {
        None | Some(Value::Null) => None,
        Some(value) => Some(
            value
                .as_u64()
                .ok_or_else(|| RoomError::new(ErrorCode::MalformedFrame))?,
        ),
    };

    let data = match obj.get("data") {
        None | Some(Value::Null) => Value::Object(serde_json::Map::new()),
        Some(value @ Value::Object(_)) => value.clone(),
        Some(_) => return Err(RoomError::new(ErrorCode::MalformedFrame)),
    };

    Ok(Request {
        id,
        op: op.to_string(),
        data,
    })
}

#[derive(Debug, Clone, Deserialize)]
pub struct HelloData {
    pub proto: String,
    #[serde(default)]
    pub client: Option<ClientInfo>,
    pub access_key: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ClientInfo {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub instance: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PlayerName {
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateData {
    pub player: PlayerName,
    pub max_players: Option<u8>,
    pub password: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct JoinData {
    pub code: String,
    #[serde(default)]
    pub player: Option<PlayerName>,
    #[serde(default)]
    pub token: Option<String>,
    pub password: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct ChatData {
    #[serde(flatten)]
    pub seat: SeatData,
    pub text: Option<String>,
    pub emote: Option<String>,
}

#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum InteractionKind {
    Pet,
    Feed,
    Gift,
    Wave,
    Cheer,
}

#[derive(Deserialize)]
pub(crate) struct InteractData {
    #[serde(flatten)]
    pub seat: SeatData,
    pub target_player_id: String,
    pub kind: InteractionKind,
    pub item_id: Option<String>,
    pub item_name: Option<String>,
}

#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Gesture {
    Rock,
    Paper,
    Scissors,
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub(crate) enum GameAction {
    Start,
    Move { choice: Gesture },
    Cancel,
}

#[derive(Deserialize)]
pub(crate) struct GameData {
    #[serde(flatten)]
    pub seat: SeatData,
    #[serde(flatten)]
    pub action: GameAction,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SeatData {
    pub code: String,
    pub token: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PoseData {
    pub code: String,
    pub token: String,
    pub pig: PigPose,
}

pub fn parse_pose(req: &Request) -> Result<PoseData, RoomError> {
    let data: PoseData = parse_data(req)?;
    if !data.pig.valid() {
        return Err(bad_request("pig pose is invalid"));
    }
    Ok(data)
}

fn bad_request(message: &'static str) -> RoomError {
    RoomError::new(ErrorCode::BadRequest).with_message(message)
}

/// Parse a typed payload, mapping serde failures onto `BAD_REQUEST`.
pub fn parse_data<T: serde::de::DeserializeOwned>(req: &Request) -> Result<T, RoomError> {
    serde_json::from_value(req.data.clone()).map_err(|_| bad_request("invalid request payload"))
}

pub fn parse_hello(req: &Request) -> Result<HelloData, RoomError> {
    parse_data(req)
}

pub fn parse_create(req: &Request) -> Result<CreateData, RoomError> {
    parse_data(req)
}

pub fn parse_join(req: &Request) -> Result<JoinData, RoomError> {
    parse_data(req)
}

pub fn parse_seat(req: &Request) -> Result<SeatData, RoomError> {
    parse_data(req)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Result<Request, RoomError> {
        parse_request(text.as_bytes(), MAX_FRAME_BYTES)
    }

    #[test]
    fn error_table_is_stable_and_unique() {
        let mut ids: Vec<u16> = ErrorCode::ALL.iter().map(|c| c.id()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), ErrorCode::ALL.len());
        assert_eq!(ids.first(), Some(&1));
        assert_eq!(ids, (1..=28).collect::<Vec<_>>());
        assert_eq!(ErrorCode::WhitelistDenied.id(), 26);
        assert_eq!(ErrorCode::BadPassword.id(), 27);
        assert_eq!(ErrorCode::BadAccessKey.id(), 28);

        let mut names: Vec<&str> = ErrorCode::ALL.iter().map(|c| c.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), ErrorCode::ALL.len());
    }

    #[test]
    fn parses_minimal_request() {
        let req = parse(r#"{"op":"ping"}"#).unwrap();
        assert_eq!(req.op, "ping");
        assert_eq!(req.id, None);
        assert_eq!(req.data, Value::Object(serde_json::Map::new()));
    }

    #[test]
    fn parses_id_and_data() {
        let req = parse(r#"{"id":42,"op":"create","data":{"player":{"name":"甲"}}}"#).unwrap();
        assert_eq!(req.id, Some(42));
        assert_eq!(req.data["player"]["name"], "甲");
    }

    #[test]
    fn rejects_bad_frames() {
        for text in [
            "",
            "[]",
            "null",
            "{}",
            r#"{"op":1}"#,
            r#"{"op":""}"#,
            r#"{"op":"Create"}"#,
            r#"{"op":"create","id":"x"}"#,
            r#"{"op":"create","data":[]}"#,
            "not json",
        ] {
            let err = parse(text).expect_err(text);
            assert!(
                err.is(ErrorCode::MalformedFrame) || err.is(ErrorCode::BadRequest),
                "{text}: {err}"
            );
        }
    }

    #[test]
    fn rejects_oversize_frame() {
        let line = format!(r#"{{"op":"ping","data":{{"pad":"{}"}}}}"#, "x".repeat(9000));
        let err = parse(&line).unwrap_err();
        assert!(err.is(ErrorCode::FrameTooLarge));
    }

    #[test]
    fn parses_hello_payload() {
        let req = parse(
            r#"{"op":"hello","data":{"proto":"piggy-room/1","client":{"name":"piggy","version":"0.1.1"}}}"#,
        )
        .unwrap();
        let hello = parse_hello(&req).unwrap();
        assert_eq!(hello.proto, PROTOCOL);
        assert_eq!(hello.client.unwrap().name, "piggy");
    }

    #[test]
    fn missing_fields_map_to_bad_request() {
        let req = parse(r#"{"op":"create","data":{}}"#).unwrap();
        let err = parse_create(&req).unwrap_err();
        assert!(err.is(ErrorCode::BadRequest));

        let req = parse(r#"{"op":"state","data":{"code":"ABC234"}}"#).unwrap();
        assert!(parse_seat(&req).unwrap_err().is(ErrorCode::BadRequest));
    }

    #[test]
    fn request_to_line_is_ndjson() {
        let req = Request::new(Some(7), "ping", serde_json::json!({}));
        let line = req.to_line();
        assert!(line.ends_with(b"\n"));
        let value: Value = serde_json::from_slice(&line).unwrap();
        assert_eq!(value["id"], 7);
        assert_eq!(value["op"], "ping");
    }

    #[test]
    fn inbound_reply_parses_server_frames() {
        let line = Reply::error(Some(3), RoomError::new(ErrorCode::RoomFull)).to_line();
        let inbound: InboundReply = serde_json::from_slice(&line).unwrap();
        assert_eq!(inbound.op, "error");
        assert_eq!(inbound.re, Some(3));
        assert_eq!(inbound.data.unwrap()["code"], "ROOM_FULL");
    }

    #[test]
    fn error_reply_shape_and_retry() {
        let line = Reply::error(
            Some(7),
            RoomError::new(ErrorCode::RateLimited).with_retry_after(250),
        )
        .to_line();
        let value: Value = serde_json::from_slice(&line).unwrap();
        assert_eq!(value["op"], "error");
        assert_eq!(value["re"], 7);
        assert_eq!(value["data"]["code"], "RATE_LIMITED");
        assert_eq!(value["data"]["id"], 8);
        assert_eq!(value["data"]["retry_after_ms"], 250);

        let line = Reply::ok(Some(1), serde_json::json!({"pong": true})).to_line();
        assert!(line.ends_with(b"\n"));
        let value: Value = serde_json::from_slice(&line).unwrap();
        assert_eq!(value["op"], "ok");
        assert_eq!(value["re"], 1);
        assert_eq!(value["data"]["pong"], true);
    }

    #[test]
    fn default_messages_are_distinct() {
        let mut messages: Vec<&str> = ErrorCode::ALL
            .iter()
            .map(|c| RoomError::new(*c).message)
            .collect();
        messages.sort_unstable();
        messages.dedup();
        assert_eq!(messages.len(), ErrorCode::ALL.len());
    }
}
