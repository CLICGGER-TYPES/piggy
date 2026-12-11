mod support;

use std::fs;
use std::net::{SocketAddr, TcpStream};
use std::thread;
use std::time::Duration;

use piggy_room::server::RunningServer;
use serde_json::{Value, json};
use support::{Peer, TestDir, config};

struct Member {
    peer: Peer<TcpStream>,
    token: Value,
    id: Value,
}

impl Member {
    fn from_peer(peer: Peer<TcpStream>, joined: &Value) -> Self {
        Self {
            peer,
            token: joined["you"]["token"].clone(),
            id: joined["you"]["player_id"].clone(),
        }
    }

    fn state(&mut self, code: &Value) -> Value {
        self.peer
            .ok("state", json!({"code": code, "token": self.token}))
    }

    fn game(&mut self, code: &Value, action: &str, choice: Option<&str>) -> Value {
        self.peer.ok(
            "game",
            json!({"code": code, "token": self.token, "action": action, "choice": choice}),
        );
        self.peer.event("room_game")
    }
}

fn peer(addr: SocketAddr) -> Peer<TcpStream> {
    let mut peer = Peer::new(support::tcp(addr));
    peer.welcome(None);
    peer
}

fn create(addr: SocketAddr, capacity: u8) -> (Member, Value) {
    let mut host = peer(addr);
    let created = host.ok(
        "create",
        json!({"player": {"name": "Host"}, "max_players": capacity}),
    );
    (
        Member::from_peer(host, &created),
        created["room"]["code"].clone(),
    )
}

fn join(addr: SocketAddr, code: &Value, name: &str) -> Member {
    let mut guest = peer(addr);
    let joined = guest.ok("join", json!({"code": code, "player": {"name": name}}));
    Member::from_peer(guest, &joined)
}

fn assert_code(reply: Value, code: &str) {
    assert_eq!(reply["op"], "error", "{reply}");
    assert_eq!(reply["data"]["code"], code, "{reply}");
}

#[test]
fn room_capacity_can_be_three_or_four_and_omission_uses_the_configured_default() {
    let mut cfg = config();
    cfg.hub.max_players = 3;
    let server = RunningServer::start(cfg).unwrap();
    for (limit, capacity) in [(None, 3), (Some(3), 3), (Some(4), 4)] {
        let mut host = peer(server.addr);
        let created = host.ok(
            "create",
            json!({"player": {"name": "Host"}, "max_players": limit}),
        );
        let code = &created["room"]["code"];
        assert_eq!(created["room"]["max_players"], capacity);
        assert_eq!(created["room"]["has_password"], false);
        let mut guests = Vec::new();
        for seat in 1..capacity {
            guests.push(join(server.addr, code, &format!("Guest {seat}")));
            let event = host.event("player_joined");
            assert_eq!(event["player"]["seat"], seat);
            assert_eq!(event["room"]["players"].as_array().unwrap().len(), seat + 1);
        }
        let mut extra = peer(server.addr);
        assert_code(
            extra.request("join", json!({"code": code, "player": {"name": "Extra"}})),
            "ROOM_FULL",
        );
        host.ok(
            "leave",
            json!({"code": code, "token": created["you"]["token"]}),
        );
    }
    let mut host = peer(server.addr);
    for bad in [0, 1, 5, 255, 256] {
        assert_code(
            host.request(
                "create",
                json!({"player": {"name": "Host"}, "max_players": bad}),
            ),
            "BAD_REQUEST",
        );
    }
}

#[test]
fn access_key_is_required_and_rejection_closes_the_connection() {
    let mut cfg = config();
    cfg.access_key = Some("access-key-123".to_string());
    let server = RunningServer::start(cfg).unwrap();
    for wrong in [None, Some("access-key-124"), Some("access-key-123 ")] {
        let mut rejected = Peer::new(support::tcp(server.addr));
        let reply = rejected.hello(wrong);
        assert_eq!(reply["data"]["id"], 28);
        assert_eq!(reply["data"]["status"], 403);
        assert_code(reply, "BAD_ACCESS_KEY");
        rejected.assert_closed();
    }
    let mut allowed = Peer::new(support::tcp(server.addr));
    allowed.welcome(Some("access-key-123"));
    assert_eq!(allowed.ok("ping", json!({}))["pong"], true);
}

#[test]
fn passwords_are_trimmed_salted_and_restored_and_resume_skips_password() {
    let dir = TestDir::new("passwords");
    let mut cfg = config();
    let state_path = dir.path().join("state.json");
    cfg.state_file = Some(state_path.clone());
    let secret = "独特口令";
    let server = RunningServer::start(cfg.clone()).unwrap();
    let mut host = peer(server.addr);
    assert_code(
        host.request(
            "create",
            json!({"player": {"name": "Host"}, "password": "猪".repeat(33)}),
        ),
        "BAD_REQUEST",
    );
    let created = host.ok(
        "create",
        json!({"player": {"name": "Host"}, "password": format!(" {secret} "), "max_players": 4}),
    );
    let code = &created["room"]["code"];
    assert_eq!(created["room"]["has_password"], true);
    assert_eq!(created["room"]["max_players"], 4);
    assert!(!created.to_string().contains(secret));
    assert!(created["room"].get("password_hash").is_none());

    let mut guest = peer(server.addr);
    for wrong in [None, Some("incorrect")] {
        let reply = guest.request(
            "join",
            json!({"code": code, "player": {"name": "Guest"}, "password": wrong}),
        );
        assert_eq!(reply["data"]["id"], 27);
        assert_eq!(reply["data"]["status"], 403);
        assert_code(reply, "BAD_PASSWORD");
    }
    assert_code(
        guest.request("join", json!({"code": code, "token": "invalid"})),
        "BAD_PASSWORD",
    );
    let joined = guest.ok(
        "join",
        json!({"code": code, "player": {"name": "Guest"}, "password": format!(" {secret} ")}),
    );
    let chat = "temporary chat should never be in state";
    guest.ok(
        "chat",
        json!({"code": code, "token": joined["you"]["token"], "text": chat}),
    );

    let mut second_host = peer(server.addr);
    second_host.ok(
        "create",
        json!({"player": {"name": "Second host"}, "password": secret}),
    );
    drop((guest, host, second_host));
    drop(server);

    let raw = fs::read_to_string(&state_path).unwrap();
    assert!(!raw.contains(secret));
    assert!(!raw.contains(chat));
    let state: Value = serde_json::from_str(&raw).unwrap();
    let hashes: Vec<_> = state["rooms"]
        .as_array()
        .unwrap()
        .iter()
        .map(|room| &room["password_hash"])
        .collect();
    assert_eq!(hashes.len(), 2);
    for field in ["salt", "hash"] {
        assert_ne!(hashes[0][field], hashes[1][field]);
        assert!(
            hashes
                .iter()
                .all(|hash| hash[field].as_str().unwrap().len() == 64)
        );
    }

    cfg.hub.max_players = 2;
    let restarted = RunningServer::start(cfg).unwrap();
    let mut resumed = peer(restarted.addr);
    let session = resumed.ok(
        "join",
        json!({"code": code, "token": joined["you"]["token"]}),
    );
    assert_eq!(session["you"]["player_id"], joined["you"]["player_id"]);
    assert!(session["you"].get("token").is_none());
    assert_eq!(session["room"]["max_players"], 4);
    let mut extra = peer(restarted.addr);
    assert_code(
        extra.request("join", json!({"code": code, "player": {"name": "Extra"}})),
        "BAD_PASSWORD",
    );
    assert_eq!(
        extra.ok(
            "join",
            json!({"code": code, "player": {"name": "Extra"}, "password": secret})
        )["you"]["seat"],
        2
    );
}

#[test]
fn chat_and_emotes_are_trimmed_and_broadcast_to_every_connected_member() {
    let server = RunningServer::start(config()).unwrap();
    let (mut host, code) = create(server.addr, 3);
    let mut guest = join(server.addr, &code, "Guest");
    let mut third = join(server.addr, &code, "Third");
    for (text, emote) in [
        (Some("  猪猪你好  "), None),
        (None, Some(" 🐷 ")),
        (Some("hi"), Some("wave")),
    ] {
        guest.peer.ok(
            "chat",
            json!({"code": code, "token": guest.token, "text": text, "emote": emote}),
        );
        let event = guest.peer.event("room_chat");
        assert_eq!(event, host.peer.event("room_chat"));
        assert_eq!(event, third.peer.event("room_chat"));
        assert_eq!(event["room"], code);
        assert_eq!(event["from_player_id"], guest.id);
        assert_eq!(event["from_name"], "Guest");
        assert_eq!(event["text"], json!(text.map(str::trim)));
        assert_eq!(event["emote"], json!(emote.map(str::trim)));
        assert!(event["at_ms"].as_i64().unwrap() > 0);
        assert_eq!(event["seq"], host.state(&code)["room"]["seq"]);
    }
    for (text, emote) in [
        ("   ".to_string(), "".to_string()),
        ("猪".repeat(81), "ok".into()),
        ("hi".into(), "🐷".repeat(17)),
    ] {
        assert_code(
            guest.peer.request(
                "chat",
                json!({"code": code, "token": guest.token, "text": text, "emote": emote}),
            ),
            "BAD_REQUEST",
        );
    }
    let mut stranger = peer(server.addr);
    assert_code(
        stranger.request(
            "chat",
            json!({"code": code, "token": guest.token, "text": "stolen"}),
        ),
        "TOKEN_IN_USE",
    );
}

#[test]
fn pig_interactions_validate_the_target_and_include_optional_items() {
    let server = RunningServer::start(config()).unwrap();
    let (mut host, code) = create(server.addr, 3);
    let mut guest = join(server.addr, &code, "Guest");
    let mut third = join(server.addr, &code, "Third");
    for kind in ["pet", "feed", "gift", "wave"] {
        let item = (kind == "feed" || kind == "gift").then_some("apple");
        let item_name = item.map(|_| "苹果");
        guest.peer.ok(
            "interact",
            json!({
                "code": code, "token": guest.token, "target_player_id": host.id, "kind": kind,
                "item_id": item, "item_name": item_name
            }),
        );
        let event = guest.peer.event("room_interact");
        assert_eq!(event, host.peer.event("room_interact"));
        assert_eq!(event, third.peer.event("room_interact"));
        assert_eq!(event["room"], code);
        assert_eq!(event["from_player_id"], guest.id);
        assert_eq!(event["from_name"], "Guest");
        assert_eq!(event["target_player_id"], host.id);
        assert_eq!(event["target_name"], "Host");
        assert_eq!(event["kind"], kind);
        assert_eq!(event["item_id"], json!(item));
        assert_eq!(event["item_name"], json!(item_name));
        assert!(event["at_ms"].as_i64().is_some());
    }
    for (kind, target) in [
        ("pet", &guest.id),
        ("feed", &guest.id),
        ("gift", &guest.id),
        ("wave", &json!("missing")),
        ("dance", &host.id),
    ] {
        assert_code(guest.peer.request("interact", json!({"code": code, "token": guest.token, "target_player_id": target, "kind": kind})), "BAD_REQUEST");
    }
    guest.peer.ok(
        "interact",
        json!({"code": code, "token": guest.token, "target_player_id": guest.id, "kind": "wave"}),
    );
    assert_eq!(
        guest.peer.event("room_interact")["target_player_id"],
        guest.id
    );
}

#[test]
fn two_player_round_starts_solo_hides_picks_and_preserves_scores_on_cancel() {
    let server = RunningServer::start(config()).unwrap();
    let (mut host, code) = create(server.addr, 2);
    assert_eq!(host.game(&code, "start", None)["game"]["state"], "picking");
    let picked = host.game(&code, "move", Some("rock"));
    assert_eq!(picked["game"]["submitted"], json!([host.id]));
    assert!(picked["game"].get("choices").is_none());

    let mut guest = join(server.addr, &code, "Guest");
    let state = guest.state(&code);
    assert_eq!(state["room"]["game"]["submitted"], json!([host.id]));
    assert!(state["room"]["game"].get("choices").is_none());
    let settled = guest.game(&code, "move", Some("scissors"));
    assert_eq!(settled, host.peer.event("room_game"));
    let game = &settled["game"];
    assert_eq!(game["state"], "settled");
    assert_eq!(game["choices"][host.id.as_str().unwrap()], "rock");
    assert_eq!(game["winners"], json!([host.id]));
    assert_eq!(game["scores"][host.id.as_str().unwrap()], 1);
    assert_eq!(game["summary"], "1 位玩家获胜");
    assert_eq!(host.game(&code, "cancel", None)["game"], Value::Null);
    assert!(host.state(&code)["room"].get("game").is_none());

    let next = host.game(&code, "move", Some("paper"));
    assert_eq!(next["game"]["round_id"], 2);
    assert_eq!(next["game"]["scores"][host.id.as_str().unwrap()], 1);
    assert_eq!(next["game"]["state"], "picking");
    assert_code(
        guest.peer.request(
            "game",
            json!({"code": code, "token": guest.token, "action": "move", "choice": "lizard"}),
        ),
        "BAD_REQUEST",
    );
    let draw = guest.game(&code, "move", Some("paper"));
    assert_eq!(draw["game"]["winners"], json!([]));
    assert_eq!(draw["game"]["summary"], "本轮平局");
    assert_eq!(draw["game"]["scores"][host.id.as_str().unwrap()], 1);
}

#[test]
fn three_player_round_awards_each_winner_and_draws_on_three_distinct_gestures() {
    let server = RunningServer::start(config()).unwrap();
    let (mut host, code) = create(server.addr, 3);
    let mut guest = join(server.addr, &code, "Guest");
    let mut third = join(server.addr, &code, "Third");
    for (host_pick, guest_pick, third_pick) in
        [("paper", "paper", "rock"), ("rock", "paper", "scissors")]
    {
        host.game(&code, "move", Some(host_pick));
        assert!(
            guest.peer.event("room_game")["game"]
                .get("choices")
                .is_none()
        );
        guest.game(&code, "move", Some(guest_pick));
        assert!(
            host.peer.event("room_game")["game"]
                .get("choices")
                .is_none()
        );
        let state = third.state(&code);
        assert_eq!(
            state["room"]["game"]["submitted"],
            json!([host.id, guest.id])
        );
        assert!(state["room"]["game"].get("choices").is_none());
        let settled = third.game(&code, "move", Some(third_pick));
        assert_eq!(settled, guest.peer.event("room_game"));
        assert_eq!(settled, host.peer.event("room_game"));
        let game = &settled["game"];
        assert_eq!(game["choices"].as_object().unwrap().len(), 3);
        assert_eq!(
            game["scores"],
            json!({host.id.as_str().unwrap(): 1, guest.id.as_str().unwrap(): 1})
        );
        assert_eq!(
            game["winners"],
            if third_pick == "rock" {
                json!([host.id, guest.id])
            } else {
                json!([])
            }
        );
    }
}

#[test]
fn a_disconnected_unsubmitted_player_does_not_block_settlement() {
    let server = RunningServer::start(config()).unwrap();
    let (mut host, code) = create(server.addr, 3);
    let mut guest = join(server.addr, &code, "Guest");
    let third = join(server.addr, &code, "Third");
    host.game(&code, "move", Some("rock"));
    assert!(
        guest.peer.event("room_game")["game"]
            .get("choices")
            .is_none()
    );
    guest.game(&code, "move", Some("paper"));
    assert!(
        host.peer.event("room_game")["game"]
            .get("choices")
            .is_none()
    );
    drop(third);
    assert_eq!(
        guest.peer.event("room_game")["game"]["winners"],
        json!([guest.id])
    );
}

#[test]
fn a_partial_frame_does_not_block_outbound_events() {
    use std::io::Write;
    let server = RunningServer::start(config()).unwrap();
    let (mut host, code) = create(server.addr, 2);
    let socket = support::tcp(server.addr);
    let mut sender = socket.try_clone().unwrap();
    let mut guest = Peer::new(socket);
    guest.welcome(None);
    guest.ok("join", json!({"code": code, "player": {"name": "Guest"}}));

    sender.write_all(br#"{"id":99,"op":"pi"#).unwrap();
    thread::sleep(Duration::from_millis(50));
    host.peer.ok(
        "chat",
        json!({"code": code, "token": host.token, "text": "hello"}),
    );
    assert_eq!(guest.event("room_chat")["text"], "hello");
    sender.write_all(b"ng\"}\n").unwrap();
    assert_eq!(guest.read()["data"]["pong"], true);
}
