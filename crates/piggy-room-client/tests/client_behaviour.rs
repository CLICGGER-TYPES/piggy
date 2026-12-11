//! Unit-level behaviour tests with fake clock + fake transport (no real sockets).

use std::collections::VecDeque;
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Value, json};

use piggy_room::protocol::PROTOCOL;
use piggy_room_client::client::{ClientConfig, RoomClient};
use piggy_room_client::clock::Clock;
use piggy_room_client::error::ClientErrorCode;
use piggy_room_client::event::ClientEvent;
use piggy_room_client::transport::{Connection, RecvOutcome, Transport};

#[derive(Clone)]
struct FakeClock {
    now: Arc<Mutex<i64>>,
}

impl FakeClock {
    fn new(now: i64) -> Self {
        Self {
            now: Arc::new(Mutex::new(now)),
        }
    }

    fn advance(&self, ms: i64) {
        *self.now.lock().unwrap() += ms;
    }
}

impl piggy_room_client::clock::Clock for FakeClock {
    fn now_ms(&self) -> i64 {
        *self.now.lock().unwrap()
    }
}

#[derive(Default)]
struct FakeState {
    incoming: VecDeque<Vec<u8>>,
    sent: Vec<Value>,
    closed: bool,
}

type Shared = Arc<Mutex<FakeState>>;

struct FakeConnection {
    state: Shared,
}

impl Connection for FakeConnection {
    fn send_line(&mut self, line: &[u8]) -> io::Result<()> {
        let mut state = self.state.lock().unwrap();
        if state.closed {
            return Err(io::Error::new(io::ErrorKind::BrokenPipe, "closed"));
        }
        let value: Value = serde_json::from_slice(line)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
        state.sent.push(value);
        Ok(())
    }

    fn recv_line(&mut self) -> io::Result<RecvOutcome> {
        let mut state = self.state.lock().unwrap();
        if state.closed {
            return Ok(RecvOutcome::Closed);
        }
        match state.incoming.pop_front() {
            Some(line) => Ok(RecvOutcome::Frame(line)),
            None => Ok(RecvOutcome::WouldBlock),
        }
    }

    fn close(&mut self) {
        self.state.lock().unwrap().closed = true;
    }
}

#[derive(Clone, Copy)]
enum Plan {
    Ok,
    Fail,
}

#[derive(Clone)]
struct TransportHandle {
    plans: Arc<Mutex<VecDeque<Plan>>>,
    registry: Arc<Mutex<Vec<Shared>>>,
    attempts: Arc<AtomicUsize>,
}

struct FakeTransport {
    plans: Arc<Mutex<VecDeque<Plan>>>,
    registry: Arc<Mutex<Vec<Shared>>>,
    attempts: Arc<AtomicUsize>,
}

impl FakeTransport {
    fn new(plan: Plan) -> (Self, TransportHandle) {
        let handle = TransportHandle {
            plans: Arc::new(Mutex::new(VecDeque::from(vec![plan; 64]))),
            registry: Arc::new(Mutex::new(Vec::new())),
            attempts: Arc::new(AtomicUsize::new(0)),
        };
        (
            Self {
                plans: Arc::clone(&handle.plans),
                registry: Arc::clone(&handle.registry),
                attempts: Arc::clone(&handle.attempts),
            },
            handle,
        )
    }
}

impl Transport for FakeTransport {
    fn connect(&mut self, _addr: &str, _timeout: Duration) -> io::Result<Box<dyn Connection>> {
        self.attempts.fetch_add(1, Ordering::SeqCst);
        let plan = self.plans.lock().unwrap().pop_front().unwrap_or(Plan::Ok);
        match plan {
            Plan::Fail => Err(io::Error::new(
                io::ErrorKind::ConnectionRefused,
                "fake connect failure",
            )),
            Plan::Ok => {
                let state: Shared = Arc::new(Mutex::new(FakeState::default()));
                self.registry.lock().unwrap().push(Arc::clone(&state));
                Ok(Box::new(FakeConnection { state }))
            }
        }
    }
}

fn make(cfg: ClientConfig, plan: Plan) -> (RoomClient, TransportHandle, FakeClock) {
    let (transport, handle) = FakeTransport::new(plan);
    let clock = FakeClock::new(1_000);
    let client = RoomClient::new(cfg, Box::new(transport), Arc::new(clock.clone()));
    (client, handle, clock)
}

fn config() -> ClientConfig {
    ClientConfig {
        handshake_timeout_ms: 5_000,
        connect_timeout_ms: 100,
        reconnect_base_ms: 100,
        reconnect_max_ms: 500,
        ping_interval_ms: 30_000,
        idle_timeout_ms: 90_000,
        access_key: None,
    }
}

fn conn_state(handle: &TransportHandle, index: usize) -> Shared {
    handle.registry.lock().unwrap()[index].clone()
}

fn push(handle: &TransportHandle, index: usize, value: Value) {
    let line = serde_json::to_vec(&value).unwrap();
    conn_state(handle, index)
        .lock()
        .unwrap()
        .incoming
        .push_back(line);
}

fn sent(handle: &TransportHandle, index: usize) -> Vec<Value> {
    conn_state(handle, index).lock().unwrap().sent.clone()
}

fn last_sent_id(handle: &TransportHandle, index: usize) -> u64 {
    sent(handle, index)
        .last()
        .and_then(|value| value["id"].as_u64())
        .expect("request id")
}

fn close_conn(handle: &TransportHandle, index: usize) {
    conn_state(handle, index).lock().unwrap().closed = true;
}

fn welcome() -> Value {
    json!({
        "op": "welcome",
        "data": {
            "proto": PROTOCOL,
            "server": {"name": "piggy-room", "version": "test"},
            "session": "00000001",
            "limits": {}
        }
    })
}

fn player(id: &str, name: &str, seat: u8, role: &str) -> Value {
    json!({
        "player_id": id,
        "name": name,
        "seat": seat,
        "role": role,
        "connected": true,
        "joined_at_ms": 1
    })
}

fn room(code: &str, players: Vec<Value>, seq: u64) -> Value {
    json!({
        "code": code,
        "created_at_ms": 1,
        "seq": seq,
        "status": "open",
        "host": players[0]["player_id"].clone(),
        "players": players
    })
}

fn you(id: &str, seat: u8, role: &str, token: Option<&str>) -> Value {
    let mut value = json!({
        "player_id": id,
        "seat": seat,
        "role": role,
    });
    if let Some(token) = token {
        value["token"] = json!(token);
    }
    value
}

fn ok_reply(handle: &TransportHandle, index: usize, data: Value) -> Value {
    json!({
        "op": "ok",
        "re": last_sent_id(handle, index),
        "data": data
    })
}

fn error_reply(handle: &TransportHandle, index: usize, code: &str) -> Value {
    json!({
        "op": "error",
        "re": last_sent_id(handle, index),
        "data": {"id": 1, "code": code, "message": code}
    })
}

fn created_data(code: &str, players: Vec<Value>, seat: u8, token: &str, seq: u64) -> Value {
    json!({
        "room": room(code, players, seq),
        "you": you("00000001", seat, "host", Some(token))
    })
}

fn establish_create(client: &mut RoomClient, handle: &TransportHandle, clock: &FakeClock) -> Value {
    client.connect_create("127.0.0.1:1", "甲").unwrap();
    client.poll();
    assert_eq!(sent(handle, 0)[0]["op"], "hello");
    push(handle, 0, welcome());
    client.poll();
    assert_eq!(sent(handle, 0)[1]["op"], "create");
    let players = vec![player("00000001", "甲", 0, "host")];
    let data = created_data("ABC234", players, 0, &"a".repeat(64), 1);
    push(handle, 0, ok_reply(handle, 0, data.clone()));
    let events = client.poll();
    assert!(client.is_joined(), "{events:?}");
    let _ = clock;
    data
}

#[test]
fn handshake_timeout_moves_to_reconnecting() {
    let (mut client, handle, clock) = make(config(), Plan::Ok);
    client.connect_create("127.0.0.1:1", "甲").unwrap();
    client.poll();
    assert_eq!(
        client.state(),
        piggy_room_client::client::ConnectionState::Connecting
    );

    clock.advance(5_001);
    let events = client.poll();
    assert_eq!(
        client.state(),
        piggy_room_client::client::ConnectionState::Reconnecting
    );
    assert!(events.iter().any(|event| matches!(
        event,
        ClientEvent::Escalation { error } if error.code == ClientErrorCode::Timeout
    )));
    assert!(client.room().is_none());
    assert!(handle.attempts.load(Ordering::SeqCst) >= 1);
}

#[test]
fn server_disconnect_reconnects_with_token_and_state() {
    let (mut client, handle, clock) = make(config(), Plan::Ok);
    establish_create(&mut client, &handle, &clock);
    let token = "a".repeat(64);
    let before = client.room().unwrap().clone();

    close_conn(&handle, 0);
    let events = client.poll();
    assert_eq!(
        client.state(),
        piggy_room_client::client::ConnectionState::Reconnecting
    );
    assert!(events.iter().any(|event| matches!(
        event,
        ClientEvent::Escalation { error } if error.code == ClientErrorCode::Network
    )));
    assert_eq!(client.room(), Some(&before), "state survives disconnect");

    clock.advance(100);
    client.poll();
    assert_eq!(handle.attempts.load(Ordering::SeqCst), 2);
    push(&handle, 1, welcome());
    client.poll();
    let join = sent(&handle, 1).pop().unwrap();
    assert_eq!(join["op"], "join");
    assert_eq!(join["data"]["code"], "ABC234");
    assert_eq!(join["data"]["token"], token);

    push(
        &handle,
        1,
        ok_reply(
            &handle,
            1,
            json!({
                "room": room("ABC234", vec![player("00000001", "甲", 0, "host")], 5),
                "you": you("00000001", 0, "host", None)
            }),
        ),
    );
    let events = client.poll();
    assert!(client.is_joined());
    assert!(
        events
            .iter()
            .any(|event| matches!(event, ClientEvent::RoomState { .. }))
    );
    let after = client.room().unwrap();
    assert_eq!(after.code, before.code);
    assert_eq!(after.players, before.players);
}

#[test]
fn seat_change_is_observable_after_reconnect() {
    let (mut client, handle, clock) = make(config(), Plan::Ok);
    establish_create(&mut client, &handle, &clock);
    let old = client.room().unwrap().clone();

    close_conn(&handle, 0);
    client.poll();
    clock.advance(100);
    client.poll();
    push(&handle, 1, welcome());
    client.poll();
    push(
        &handle,
        1,
        ok_reply(
            &handle,
            1,
            json!({
                "room": room("ABC234", vec![player("00000001", "甲", 2, "host")], 6),
                "you": you("00000001", 2, "host", None)
            }),
        ),
    );
    let events = client.poll();
    assert!(events.iter().any(|event| matches!(
        event,
        ClientEvent::SeatChanged { player_id, from: 0, to: 2 } if player_id == "00000001"
    )));
    assert_ne!(old.seq, client.room().unwrap().seq);
    assert_eq!(client.session_info().unwrap().seat, 2);
}

#[test]
fn kicked_is_fatal_and_never_reconnects() {
    let (mut client, handle, clock) = make(config(), Plan::Ok);
    establish_create(&mut client, &handle, &clock);
    client.request_state().unwrap();
    client.poll();
    push(&handle, 0, error_reply(&handle, 0, "KICKED"));
    let events = client.poll();

    assert_eq!(
        client.state(),
        piggy_room_client::client::ConnectionState::Fatal
    );
    assert_eq!(
        client.last_error().map(|error| error.code),
        Some(ClientErrorCode::Kicked)
    );
    assert!(events.iter().any(|event| matches!(
        event,
        ClientEvent::Escalation { error } if error.code == ClientErrorCode::Kicked
    )));
    assert_eq!(client.room(), None);

    let attempts = handle.attempts.load(Ordering::SeqCst);
    clock.advance(3_600_000);
    client.poll();
    assert_eq!(handle.attempts.load(Ordering::SeqCst), attempts);
}

#[test]
fn backoff_is_exponential_and_capped() {
    let (mut client, handle, clock) = make(config(), Plan::Fail);
    client.connect_create("127.0.0.1:1", "甲").unwrap();

    let mut delays = Vec::new();
    for _ in 0..6 {
        client.poll();
        let now = clock.now_ms();
        delays.push(client.next_retry_at_ms() - now);
        let wait = client.next_retry_at_ms() - now;
        clock.advance(wait);
    }
    assert_eq!(delays, vec![100, 200, 400, 500, 500, 500]);
    assert_eq!(handle.attempts.load(Ordering::SeqCst), 6);
    assert_eq!(
        client.state(),
        piggy_room_client::client::ConnectionState::Reconnecting
    );
    assert_eq!(client.retry_attempt(), 6);
}

#[test]
fn room_full_is_fatal_with_mapped_copy() {
    let (mut client, handle, clock) = make(config(), Plan::Ok);
    client.connect_join("127.0.0.1:1", "ABC234", "乙").unwrap();
    client.poll();
    push(&handle, 0, welcome());
    client.poll();
    push(&handle, 0, error_reply(&handle, 0, "ROOM_FULL"));
    let events = client.poll();

    assert_eq!(
        client.state(),
        piggy_room_client::client::ConnectionState::Fatal
    );
    assert_eq!(client.last_error().unwrap().code, ClientErrorCode::RoomFull);
    assert_eq!(client.last_error().unwrap().zh(), "房间已满");
    assert!(events.iter().any(|event| matches!(
        event,
        ClientEvent::Escalation { error } if error.en() == "Room is full"
    )));

    let attempts = handle.attempts.load(Ordering::SeqCst);
    clock.advance(10_000);
    client.poll();
    assert_eq!(handle.attempts.load(Ordering::SeqCst), attempts);
}

#[test]
fn protocol_mismatch_is_fatal() {
    let (mut client, handle, _clock) = make(config(), Plan::Ok);
    client.connect_create("127.0.0.1:1", "甲").unwrap();
    client.poll();
    push(
        &handle,
        0,
        json!({"op": "welcome", "data": {"proto": "piggy-room/99"}}),
    );
    client.poll();
    assert_eq!(
        client.state(),
        piggy_room_client::client::ConnectionState::Fatal
    );
    assert_eq!(
        client.last_error().unwrap().code,
        ClientErrorCode::ProtocolMismatch
    );
}

#[test]
fn leave_returns_to_disconnected() {
    let (mut client, handle, clock) = make(config(), Plan::Ok);
    establish_create(&mut client, &handle, &clock);
    client.leave().unwrap();
    client.poll();
    let leave = sent(&handle, 0).pop().unwrap();
    assert_eq!(leave["op"], "leave");
    push(
        &handle,
        0,
        ok_reply(
            &handle,
            0,
            json!({"code": "ABC234", "left": true, "room_closed": true}),
        ),
    );
    let events = client.poll();
    assert_eq!(
        client.state(),
        piggy_room_client::client::ConnectionState::Disconnected
    );
    assert!(events.iter().any(|event| matches!(
        event,
        ClientEvent::Left { room_code } if room_code == "ABC234"
    )));
    assert!(client.room().is_none());
}

#[test]
fn live_member_events_update_room() {
    let (mut client, handle, clock) = make(config(), Plan::Ok);
    establish_create(&mut client, &handle, &clock);

    let room_two = room(
        "ABC234",
        vec![
            player("00000001", "甲", 0, "host"),
            player("00000002", "乙", 1, "guest"),
        ],
        2,
    );
    push(
        &handle,
        0,
        json!({
            "op": "event",
            "data": {
                "type": "player_joined",
                "room": room_two,
                "player": player("00000002", "乙", 1, "guest")
            }
        }),
    );
    let events = client.poll();
    assert!(events.iter().any(|event| matches!(
        event,
        ClientEvent::PlayerJoined { player } if player.player_id == "00000002"
    )));
    assert_eq!(client.room().unwrap().players.len(), 2);

    let room_one = room("ABC234", vec![player("00000001", "甲", 0, "host")], 3);
    push(
        &handle,
        0,
        json!({
            "op": "event",
            "data": {
                "type": "player_left",
                "room": room_one,
                "player": player("00000002", "乙", 1, "guest")
            }
        }),
    );
    let events = client.poll();
    assert!(events.iter().any(|event| matches!(
        event,
        ClientEvent::PlayerLeft { player } if player.player_id == "00000002"
    )));
    assert_eq!(client.room().unwrap().players.len(), 1);
}

#[test]
fn room_closed_event_is_fatal() {
    let (mut client, handle, clock) = make(config(), Plan::Ok);
    establish_create(&mut client, &handle, &clock);
    push(
        &handle,
        0,
        json!({"op": "event", "data": {"type": "room_closed", "code": "ABC234", "reason": "host_left"}}),
    );
    let events = client.poll();
    assert_eq!(
        client.state(),
        piggy_room_client::client::ConnectionState::Fatal
    );
    assert_eq!(
        client.last_error().unwrap().code,
        ClientErrorCode::RoomClosed
    );
    assert!(events.iter().any(|event| matches!(
        event,
        ClientEvent::Escalation { error } if error.code == ClientErrorCode::RoomClosed
    )));
}

#[test]
fn transport_connect_failure_is_network_retryable() {
    let (mut client, handle, clock) = make(config(), Plan::Fail);
    client.connect_create("127.0.0.1:1", "甲").unwrap();
    let events = client.poll();
    assert_eq!(
        client.state(),
        piggy_room_client::client::ConnectionState::Reconnecting
    );
    assert!(events.iter().any(|event| matches!(
        event,
        ClientEvent::Escalation { error } if error.code == ClientErrorCode::Network
    )));
    assert_eq!(handle.attempts.load(Ordering::SeqCst), 1);
    assert_eq!(client.next_retry_at_ms() - clock.now_ms(), 100);

    clock.advance(100);
    client.poll();
    assert_eq!(handle.attempts.load(Ordering::SeqCst), 2);
}

#[test]
fn request_state_applies_fresh_snapshot() {
    let (mut client, handle, clock) = make(config(), Plan::Ok);
    establish_create(&mut client, &handle, &clock);
    client.request_state().unwrap();
    client.poll();
    push(
        &handle,
        0,
        ok_reply(
            &handle,
            0,
            json!({
                "room": room(
                    "ABC234",
                    vec![
                        player("00000001", "甲", 0, "host"),
                        player("00000002", "乙", 1, "guest")
                    ],
                    7
                ),
                "you": you("00000001", 0, "host", None)
            }),
        ),
    );
    let events = client.poll();
    assert_eq!(client.room().unwrap().seq, 7);
    assert_eq!(client.room().unwrap().players.len(), 2);
    assert!(events.iter().any(|event| matches!(
        event,
        ClientEvent::RoomState { room } if room.seq == 7
    )));
    assert!(events.iter().any(|event| matches!(
        event,
        ClientEvent::PlayerJoined { player } if player.player_id == "00000002"
    )));
}

#[test]
fn unsolicited_kick_is_fatal() {
    let (mut client, handle, clock) = make(config(), Plan::Ok);
    establish_create(&mut client, &handle, &clock);
    push(
        &handle,
        0,
        json!({
            "op": "error",
            "data": {"id": 24, "code": "KICKED", "message": "removed by admin", "status": 410}
        }),
    );
    let events = client.poll();
    assert_eq!(
        client.state(),
        piggy_room_client::client::ConnectionState::Fatal
    );
    assert_eq!(
        client.last_error().map(|error| error.code),
        Some(ClientErrorCode::Kicked)
    );
    assert!(events.iter().any(|event| matches!(
        event,
        ClientEvent::Escalation { error } if error.code == ClientErrorCode::Kicked
    )));
    assert_eq!(client.room(), None);

    let attempts = handle.attempts.load(Ordering::SeqCst);
    clock.advance(3_600_000);
    client.poll();
    assert_eq!(handle.attempts.load(Ordering::SeqCst), attempts);
}
