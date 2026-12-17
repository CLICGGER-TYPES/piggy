use crate::*;
use piggy_room_client::client::ConnectionState;
use piggy_room_client::error::{ClientError, ClientErrorCode};
use piggy_room_client::event::ClientEvent;
use piggy_room_client::model::{PlayerSnapshot, RoomSnapshot};

fn player(id: &str, name: &str, seat: u8, role: &str) -> PlayerSnapshot {
    PlayerSnapshot {
        player_id: id.to_string(),
        name: name.to_string(),
        seat,
        role: role.to_string(),
        connected: true,
        joined_at_ms: 1,
        pig: None,
    }
}

fn room() -> RoomSnapshot {
    RoomSnapshot {
        code: "ABC234".to_string(),
        created_at_ms: 1,
        seq: 2,
        status: "open".to_string(),
        host: "p1".to_string(),
        max_players: 2,
        has_password: false,
        game: None,
        players: vec![
            player("p1", "甲", 0, "host"),
            player("p2", "乙", 1, "guest"),
        ],
    }
}

#[test]
fn online_is_an_added_home_entry() {
    assert!(AppKey::ALL.contains(&AppKey::Online));
    assert_eq!(AppKey::Online.key(), "online");
    assert_eq!(AppKey::Online.label(), "联机");
    assert!(!AppKey::Online.emoji().is_empty());
    assert!(!AppKey::ALL.contains(&AppKey::Stats));
    for key in [
        AppKey::Status,
        AppKey::Card,
        AppKey::Dex,
        AppKey::Skins,
        AppKey::Study,
        AppKey::Work,
        AppKey::Shop,
        AppKey::Travel,
        AppKey::Bag,
        AppKey::Pomodoro,
        AppKey::Fishing,
        AppKey::Extensions,
        AppKey::Settings,
    ] {
        assert!(AppKey::ALL.contains(&key), "{key:?}");
    }
    let panel = PiggyPanel::new();
    assert_eq!(panel.home_pages(), 2);
}

#[test]
fn online_has_two_entry_paths() {
    assert_eq!(OnlineMode::Local.label(), "本地");
    assert_eq!(OnlineMode::Server.label(), "服务器");
    assert_ne!(OnlineMode::Local.label(), OnlineMode::Server.label());
    assert!(OnlineMode::Local.hint().contains("LAN"));
    assert!(OnlineMode::Server.hint().contains("邀请串"));
}

#[test]
fn online_status_labels_cover_every_state() {
    let mut labels = std::collections::HashSet::new();
    let mut colors = std::collections::HashSet::new();
    for state in [
        ConnectionState::Disconnected,
        ConnectionState::Connecting,
        ConnectionState::Joined,
        ConnectionState::Reconnecting,
        ConnectionState::Fatal,
    ] {
        let label = online_status_label(state);
        assert!(!label.is_empty());
        assert!(labels.insert(label), "duplicate label {label}");
        assert!(colors.insert(online_status_color(state)));
    }
    assert_eq!(labels.len(), 5);
}

#[test]
fn online_events_drive_notice_and_feed() {
    let mut online = OnlineUiState::new("团子", "127.0.0.1:47824");
    let drop = online.apply_events(vec![
        ClientEvent::PlayerJoined {
            player: player("p2", "乙", 1, "guest"),
        },
        ClientEvent::RoomState { room: room() },
    ]);
    assert!(!drop);
    assert_eq!(online.notice.as_deref(), Some("房间更新：2 人"));
    assert!(
        online
            .event_log
            .iter()
            .any(|line| line.contains("加入：乙"))
    );

    let drop = online.apply_events(vec![ClientEvent::SeatChanged {
        player_id: "p2".to_string(),
        from: 1,
        to: 2,
    }]);
    assert!(!drop);
    assert!(online.notice.as_deref().unwrap().contains("座位调整"));

    let drop = online.apply_events(vec![ClientEvent::Escalation {
        error: ClientError::new(ClientErrorCode::RoomNotFound),
    }]);
    assert!(!drop);
    assert_eq!(
        online.notice.as_deref(),
        Some(ClientErrorCode::RoomNotFound.zh())
    );

    let drop = online.apply_events(vec![ClientEvent::Left {
        room_code: "ABC234".to_string(),
    }]);
    assert!(drop);
    assert!(online.notice.as_deref().unwrap().contains("已离开"));
}

#[test]
fn online_start_validates_address_and_retry_requires_request() {
    let mut online = OnlineUiState::new("团子", "127.0.0.1:47824");
    let err = online
        .start(OnlineRequest::Create {
            addr: "   ".to_string(),
            name: "甲".to_string(),
        })
        .unwrap_err();
    assert_eq!(err.code, ClientErrorCode::InviteInvalid);
    assert!(online.client.is_none());

    let err = online.retry().unwrap_err();
    assert_eq!(err.code, ClientErrorCode::Busy);
}

#[test]
fn discovery_results_update_online_state() {
    use piggy_room_client::discovery::{
        DISCOVERY_FORMAT, DISCOVERY_VERSION, DiscoveryPacket, RoomAd,
    };
    use std::sync::mpsc;

    let mut online = OnlineUiState::new("团子", "127.0.0.1:47824");
    let (tx, rx) = mpsc::channel();
    online.discovery_rx = Some(rx);
    online.discovery_busy = true;
    tx.send(Ok(vec![DiscoveryPacket {
        tls: false,
        format: DISCOVERY_FORMAT.to_string(),
        version: DISCOVERY_VERSION,
        service: "piggy-room".to_string(),
        server_version: "test".to_string(),
        instance: "abc".to_string(),
        addr: "192.0.2.22".to_string(),
        port: 47824,
        rooms: vec![RoomAd {
            code: "ABC234".to_string(),
            room_name: "团子的房间".into(),
            host_name: "团子".into(),
            has_password: false,
            players: 1,
            max_players: 2,
        }],
        sent_at_ms: 1,
    }]))
    .unwrap();
    assert!(online.poll_discovery());
    assert!(!online.discovery_busy);
    assert_eq!(online.discovered.len(), 1);
    assert_eq!(online.discovered[0].addr, "192.0.2.22");
    assert!(online.notice.as_deref().unwrap().contains("发现 1"));
}

#[test]
fn online_route_back_keeps_a_joined_client_until_disconnected() {
    let mut panel = PiggyPanel::new();
    panel.route = Route::App(AppKey::Online);
    panel.online.tls_enabled = false;
    panel.online.access_key_seed = String::from("fixture-access");
    panel.online.password_seed = String::from("fixture-password");
    panel.online.max_players = 3;
    let (addr, server) = room_fixture(serde_json::json!({
        "op": "create",
        "data": {"player": {"name": "甲"}, "max_players": 3, "password": "fixture-password"}
    }));
    panel
        .online
        .start(OnlineRequest::Create {
            addr,
            name: "甲".into(),
        })
        .unwrap();
    finish_handshake(&mut panel.online);
    assert_eq!(panel.home_tile_badge(AppKey::Online), Some("2人"));

    assert!(panel.back_one_level());
    assert_eq!(panel.route, Route::Home);
    assert_eq!(panel.online.state(), ConnectionState::Joined);
    let visitor = panel.online.desktop_visitors().pop().unwrap();
    assert_eq!(visitor.player_id, "p2");
    let snapshot = piggy_core::extension_ipc::Snapshot::from(&panel);
    assert!(snapshot.has_visitors);
    assert!(snapshot.room_connected);
    assert_eq!(snapshot.room_code.as_deref(), Some("ABC234"));
    panel.apply_online_events(
        (1..=14)
            .map(|seq| ClientEvent::Chat {
                message: piggy_room_client::model::RoomChatEvent {
                    room: "ABC234".into(),
                    seq,
                    from_player_id: if seq == 14 { "p1" } else { "p2" }.into(),
                    from_name: if seq == 14 { "甲" } else { "乙" }.into(),
                    text: Some(format!("消息 {seq}")),
                    emote: None,
                    at_ms: 1,
                },
            })
            .collect(),
    );
    let live = piggy_core::extension_ipc::Snapshot::from(&panel);
    assert_eq!(live.room_chat.len(), 12);
    assert_eq!(live.room_chat[0].id, 3);
    assert!(!live.room_chat[10].is_self && live.room_chat[11].is_self);
    assert_eq!(live.visitors[0].bubble.as_deref(), Some("消息 13"));
    assert_eq!(live.bubble.as_deref(), Some("消息 14"));
    assert_eq!(snapshot.visitors[0].player_id, visitor.player_id);
    panel
        .online
        .bubbles
        .insert("p2".into(), ("来串门啦".into(), Instant::now()));
    let chat = piggy_core::extension_ipc::Snapshot::from(&panel);
    assert_ne!(snapshot, chat);
    assert_eq!(chat.visitors[0].bubble.as_deref(), Some("来串门啦"));
    panel.apply_online_events(vec![interaction_event("p1")]);
    assert!(panel.desktop_feedback.is_some());
    assert_eq!(panel.online.reactions["p1"].0, "❤️ 被摸摸");

    panel.online.disconnect();
    assert_eq!(panel.online.state(), ConnectionState::Disconnected);
    assert!(panel.online.client.is_none());
    assert!(panel.online.desktop_visitors().is_empty());
    assert!(!piggy_core::extension_ipc::Snapshot::from(&panel).has_visitors);
    assert!(panel.online.reactions.is_empty());
    assert_eq!(panel.home_tile_badge(AppKey::Online), None);
    server.join().unwrap();
}

#[test]
fn online_visitors_follow_seat_order_and_expire_independent_overlays() {
    use piggy_room_client::model::PigPose;
    use std::time::{Duration, Instant};

    let mut online = OnlineUiState::new("团子", "127.0.0.1:47824");
    let mut room = room();
    room.players[1].seat = 3;
    room.players[1].pig = Some(PigPose {
        name: "薄荷猪".into(),
        skin: "mint".into(),
        action: "out".into(),
        x: 180,
        y: 300,
        at_ms: 1,
        version: 1,
    });
    room.players.push(player("p3", "丙", 1, "guest"));
    room.players.push(PlayerSnapshot {
        connected: false,
        ..player("p4", "丁", 2, "guest")
    });

    let now = Instant::now();
    online.bubbles.insert("p2".into(), ("你好".into(), now));
    online
        .reactions
        .insert("p2".into(), ("❤️ 被摸摸".into(), now));
    let visitors = online.visitors_at(&room, "p1", now + Duration::from_secs(1));
    assert_eq!(
        visitors
            .iter()
            .map(|visitor| visitor.player_id.as_str())
            .collect::<Vec<_>>(),
        ["p3", "p2"]
    );
    assert_eq!(visitors[0].skin, "default");
    assert_eq!(visitors[1].name, "薄荷猪");
    assert_eq!(visitors[1].skin, "mint");
    assert_eq!(visitors[1].action, "out");
    assert_eq!(visitors[1].bubble.as_deref(), Some("你好"));
    assert_eq!(visitors[1].reaction.as_deref(), Some("❤️ 被摸摸"));
    assert_eq!(visitors[1].reaction_age_secs, Some(1.));

    let visitors = online.visitors_at(&room, "p1", now + Duration::from_secs(3));
    assert_eq!(visitors[1].reaction_age_secs, None);
    assert_eq!(visitors[1].bubble.as_deref(), Some("你好"));
    assert!(online.expire_visuals(now + Duration::from_secs(5)));
    assert!(online.bubbles.is_empty());
    assert!(online.reactions.is_empty());
    assert!(!online.expire_visuals(now + Duration::from_secs(6)));
}

#[test]
fn online_applies_chat_interaction_and_server_game_events() {
    use piggy_room_client::model::{RoomChatEvent, RoomGameSnapshot, RoundState};
    let mut online = OnlineUiState::new("团子", "127.0.0.1:47824");
    for seq in 1..=21 {
        online.apply_events(vec![ClientEvent::Chat {
            message: RoomChatEvent {
                room: "ABC234".into(),
                seq,
                from_player_id: "p2".into(),
                from_name: "乙".into(),
                text: (seq != 21).then(|| "你好".into()),
                emote: (seq == 21).then(|| "👋".into()),
                at_ms: 1,
            },
        }]);
    }
    assert_eq!(online.chat_log.len(), 20);
    assert_eq!(online.chat_log[0].seq, 2);
    assert_eq!(online.bubbles["p2"].0, "👋");

    let game = RoomGameSnapshot {
        round_id: 1,
        state: RoundState::Settled,
        submitted: vec!["p1".into(), "p2".into()],
        choices: Some(std::collections::HashMap::new()),
        winners: vec!["p2".into()],
        summary: "1 位玩家获胜".into(),
        scores: [("p2".into(), 1)].into(),
        updated_at_ms: 1,
    };
    online.apply_events(vec![
        interaction_event("p2"),
        ClientEvent::GameUpdated {
            game: Some(game.clone()),
        },
    ]);
    assert_eq!(online.reactions["p2"].0, "❤️ 被摸摸");
    assert_eq!(online.game.as_ref(), Some(&game));
    assert_eq!(online.scores["p2"], 1);
    online.apply_events(vec![ClientEvent::GameUpdated { game: None }]);
    assert!(online.game.is_none());
    assert_eq!(online.scores["p2"], 1);
}

#[test]
fn desktop_pet_width_adds_one_slot_per_connected_visitor() {
    assert_eq!(
        (0..=3)
            .map(crate::desktop_pet::desktop_pet_width)
            .collect::<Vec<_>>(),
        [174., 256., 338., 420.]
    );
}

#[test]
fn online_resolves_tls_options_and_invites() {
    use piggy_room_client::model::RoomInvite;
    let mut online = OnlineUiState::new("团子", "127.0.0.1:47824");
    online.ca_path_seed = "/example/room-ca.pem".into();
    let text = "piggy-room+tls://[::1]:47824/ABC234";
    let request = OnlineRequest::Invite {
        addr: "unused:1234".into(),
        text: text.into(),
        name: "甲".into(),
    };
    let (addr, invite) = request.destination(false).unwrap();
    assert_eq!(addr, "tls://[::1]:47824");
    assert_eq!(invite.unwrap().render(), text);
    let transport = online.transport_options(&addr);
    assert!(transport.enabled);
    assert_eq!(
        transport.ca_cert_path.unwrap(),
        std::path::Path::new("/example/room-ca.pem")
    );

    let direct = OnlineRequest::Join {
        addr: "host:47824".into(),
        code: "ABC234".into(),
        name: "甲".into(),
    };
    assert_eq!(direct.destination(true).unwrap().0, "tls://host:47824");
    assert_eq!(direct.destination(false).unwrap().0, "host:47824");
    let with_token = format!("{text}?token=fixture-token");
    assert_eq!(
        RoomInvite::parse(&with_token).unwrap().token.unwrap(),
        "fixture-token"
    );
}

#[test]
fn online_plain_invite_uses_room_password_and_access_key() {
    let mut online = OnlineUiState::new("团子", "127.0.0.1:47824");
    online.tls_enabled = false;
    online.access_key_seed = String::from("fixture-access");
    online.password_seed = String::from("fixture-password");
    let (addr, server) = room_fixture(serde_json::json!({
        "op": "join",
        "data": {"code": "ABC234", "player": {"name": "甲"}, "password": "fixture-password"}
    }));
    online
        .start(OnlineRequest::Invite {
            addr: String::new(),
            text: format!("piggy-room://{addr}/ABC234"),
            name: "甲".into(),
        })
        .unwrap();
    finish_handshake(&mut online);
    assert_eq!(
        online
            .client
            .as_ref()
            .unwrap()
            .room_invite()
            .unwrap()
            .render(),
        format!("piggy-room://{addr}/ABC234")
    );
    online.disconnect();
    server.join().unwrap();
}

fn interaction_event(target: &str) -> ClientEvent {
    use piggy_room_client::model::{InteractionKind, RoomInteractEvent};
    ClientEvent::Interaction {
        interaction: RoomInteractEvent {
            room: "ABC234".into(),
            seq: 3,
            from_player_id: "p2".into(),
            from_name: "乙".into(),
            target_player_id: target.into(),
            target_name: "甲".into(),
            kind: InteractionKind::Pet,
            item_id: None,
            item_name: None,
            at_ms: 1,
        },
    }
}

fn room_fixture(expected: serde_json::Value) -> (String, std::thread::JoinHandle<()>) {
    use serde_json::{Value, json};
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::time::Duration;

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let server =
        std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            let mut input = BufReader::new(stream);
            let mut line = String::new();
            input.read_line(&mut line).unwrap();
            let hello: Value = serde_json::from_str(&line).unwrap();
            assert_eq!(hello["data"]["access_key"], "fixture-access");
            writeln!(
                input.get_mut(),
                "{}",
                json!({
                    "op": "welcome", "data": {"proto": "piggy-room/1"}
                })
            )
            .unwrap();

            line.clear();
            input.read_line(&mut line).unwrap();
            let command: Value = serde_json::from_str(&line).unwrap();
            assert_eq!(command["op"], expected["op"]);
            assert_eq!(command["data"], expected["data"]);
            let mut snapshot = room();
            snapshot.max_players = 3;
            snapshot.has_password = true;
            writeln!(input.get_mut(), "{}", json!({
            "op": "ok",
            "re": command["id"],
            "data": {
                "room": snapshot,
                "you": {"player_id": "p1", "seat": 0, "role": "host", "token": "fixture-token"}
            }
        })).unwrap();
            if let Some(actions) = expected["actions"].as_array() {
                for action in actions {
                    line.clear();
                    input.read_line(&mut line).unwrap();
                    let request: Value = serde_json::from_str(&line).unwrap();
                    assert_eq!(request["op"], action["op"]);
                    assert_eq!(request["data"]["code"], "ABC234");
                    for (key, value) in action["data"].as_object().unwrap() {
                        assert_eq!(&request["data"][key], value);
                    }
                }
            }
            line.clear();
            assert_eq!(input.read_line(&mut line).unwrap(), 0);
        });
    (addr, server)
}

fn finish_handshake(online: &mut OnlineUiState) {
    use std::time::{Duration, Instant};
    let end = Instant::now() + Duration::from_secs(3);
    while online.state() != ConnectionState::Joined && Instant::now() < end {
        let events = online.client.as_mut().unwrap().poll();
        online.apply_events(events);
    }
    assert_eq!(
        online.state(),
        ConnectionState::Joined,
        "{:?}",
        online.error()
    );
}

#[test]
fn online_auto_supports_legacy_room_codes_and_tls_invites() {
    let (request, name) = OnlineRequest::auto(" localhost:47824 | ABC234 | 乙 ", "团子").unwrap();
    assert!(matches!(request, OnlineRequest::Join { ref code, .. } if code == "ABC234"));
    assert_eq!(name, "乙");
    let (request, _) = OnlineRequest::auto("tls://localhost:47824||甲", "团子").unwrap();
    assert!(matches!(request, OnlineRequest::Create { .. }));
    assert_eq!(
        request.destination(false).unwrap().0,
        "tls://localhost:47824"
    );
    let (request, _) =
        OnlineRequest::auto("piggy-room+tls://localhost:47824/ABC234||乙", "团子").unwrap();
    assert!(matches!(request, OnlineRequest::Invite { .. }));
    assert_eq!(
        request.destination(false).unwrap().0,
        "tls://localhost:47824"
    );
}

#[test]
fn offline_scene_chat_is_bounded_local_and_cannot_send_interactions() {
    use piggy_core::extension_ipc::{CHAT_HISTORY, CHAT_LIMIT, Message, Snapshot};
    let mut panel = PiggyPanel::new();
    for id in 0..=CHAT_HISTORY {
        panel.handle_room_command(Message::SendRoomChat {
            text: format!(" 你好 {id} "),
        });
    }
    for text in ["  ".into(), "界".repeat(CHAT_LIMIT + 1), "abc\ndef".into()] {
        panel.handle_room_command(Message::SendRoomChat { text });
    }
    panel.handle_room_command(Message::SendRoomInteract {
        target_player_id: "p2".into(),
        action: "wave".into(),
    });
    let snap = Snapshot::from(&panel);
    assert!(!snap.room_connected && snap.room_code.is_none() && snap.room_commands);
    assert_eq!(snap.room_chat.len(), CHAT_HISTORY);
    assert_eq!(snap.room_chat[0].id, 2);
    assert!(snap.room_chat.iter().all(|line| line.is_self));
    assert_eq!(snap.bubble.as_deref(), Some("你好 12"));
    assert!(panel.online.reactions.is_empty() && panel.online.chat_log.is_empty());
}

#[test]
fn scene_dispatches_valid_chat_and_interactions_through_the_joined_client() {
    use piggy_core::extension_ipc::Message;
    let mut panel = PiggyPanel::new();
    panel.online.tls_enabled = false;
    panel.online.access_key_seed = "fixture-access".into();
    panel.online.password_seed.clear();
    panel.online.max_players = 3;
    let (addr, server) = room_fixture(serde_json::json!({
        "op":"create", "data":{"player":{"name":"甲"},"max_players":3},
        "actions":[
            {"op":"chat","data":{"text":"你好"}},
            {"op":"interact","data":{"kind":"wave","target_player_id":"p2"}},
            {"op":"interact","data":{"kind":"pet","target_player_id":"p2"}},
            {"op":"interact","data":{"kind":"cheer","target_player_id":"p2"}}
        ]
    }));
    panel
        .online
        .start(OnlineRequest::Create {
            addr,
            name: "甲".into(),
        })
        .unwrap();
    finish_handshake(&mut panel.online);
    panel.handle_room_command(Message::SendRoomChat {
        text: " 你好 ".into(),
    });
    for (target, action) in [
        ("p1", "wave"),
        ("p2", "fake"),
        ("gone", "pet"),
        ("p2", "wave"),
        ("p2", "pet"),
        ("p2", "cheer"),
    ] {
        panel.handle_room_command(Message::SendRoomInteract {
            target_player_id: target.into(),
            action: action.into(),
        });
    }
    assert!(
        panel.online.chat_log.is_empty(),
        "the server echo owns the log entry"
    );
    panel.online.disconnect();
    server.join().unwrap();
}

#[test]
fn smart_join_distinguishes_invites_addresses_and_short_codes() {
    let mut state = OnlineUiState::new("甲", "");
    let request = state
        .smart_join(
            "piggy-room+tls://[::1]:47824/abc234?password=a%26b%20%2B",
            "甲".into(),
        )
        .unwrap();
    let (addr, invite) = request.destination(false).unwrap();
    assert_eq!(addr, "tls://[::1]:47824");
    let invite = invite.unwrap();
    assert_eq!(invite.password.as_deref(), Some("a&b +"));
    assert_eq!(
        piggy_room_client::model::RoomInvite::parse(&invite.render()).unwrap(),
        invite
    );
    assert!(
        matches!(state.smart_join("localhost:47824","甲".into()),Ok(OnlineRequest::Join{code,..}) if code.is_empty())
    );
    for invalid in [
        "",
        "localhost:0",
        "host:99999",
        "host:/ABC234",
        "ABC123",
        "https://bad/ABC234",
    ] {
        assert!(state.smart_join(invalid, "甲".into()).is_err(), "{invalid}");
    }
    state.mode = OnlineMode::Server;
    state.addr_seed = "example.org:47824".into();
    let short = state.smart_join("abc123", "甲".into()).unwrap();
    assert!(
        matches!(short,OnlineRequest::Join{addr,code,..} if addr=="example.org:47824" && code=="ABC123")
    );
}

fn poll_until(state: &mut OnlineUiState, ready: impl Fn(&OnlineUiState) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(3);
    while !ready(state) {
        assert!(
            Instant::now() < deadline,
            "timeout {:?} {:?}",
            state.state(),
            state.error()
        );
        let events = state.client.as_mut().unwrap().poll();
        if state.apply_events(events) {
            state.disconnect();
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn embedded_lan_invite_direct_join_presence_chat_and_shutdown() {
    use std::net::{TcpStream, UdpSocket};
    let mut host = OnlineUiState::new("桃桃", "");
    host.discovery_port = 0;
    host.password_seed = "小猪 + &?".into();
    host.host_local("桃桃".into()).unwrap();
    finish_handshake(&mut host);
    let server = host.host.as_ref().unwrap();
    let addr = server.loopback();
    let udp = server.discovery_addr().unwrap();
    let mut guest = OnlineUiState::new("乙", "");
    guest.discovered = piggy_room_client::discovery::discover_from(
        ("127.0.0.1".parse::<std::net::IpAddr>().unwrap(), udp.port()).into(),
        Duration::from_millis(350),
    )
    .unwrap();
    let room = &guest.discovered[0].rooms[0];
    assert_eq!(room.host_name, "桃桃");
    assert_eq!(room.room_name, "桃桃的房间");
    assert!(room.has_password);
    let code = room.code.clone();
    let mut invite = host.share_invite().unwrap();
    assert_eq!(
        guest
            .smart_join(&code, "乙".into())
            .unwrap()
            .destination(false)
            .unwrap()
            .0,
        invite.addr
    );
    assert!(invite.token.is_none());
    assert_eq!(invite.password, Some(host.password_seed.clone()));
    invite.addr = addr.to_string();
    let request = guest.smart_join(&invite.render(), "乙".into()).unwrap();
    guest.start(request).unwrap();
    finish_handshake(&mut guest);
    let mut third = OnlineUiState::new("丙", "");
    let req = third
        .smart_join(&format!("{addr}/{code}"), "丙".into())
        .unwrap();
    third.start(req).unwrap();
    poll_until(&mut third, |s| s.password_prompt);
    assert_eq!(third.state(), ConnectionState::Fatal);
    third.password_seed = host.password_seed.clone();
    third.retry().unwrap();
    finish_handshake(&mut third);
    server.set_password(&code, None).unwrap();
    let mut fourth = OnlineUiState::new("丁", "");
    fourth
        .start(fourth.smart_join(&addr.to_string(), "丁".into()).unwrap())
        .unwrap();
    finish_handshake(&mut fourth);
    host.client.as_mut().unwrap().request_state().unwrap();
    poll_until(&mut host, |s| {
        s.client
            .as_ref()
            .unwrap()
            .room()
            .is_some_and(|room| room.players.len() == 4 && !room.has_password)
    });
    guest
        .client
        .as_mut()
        .unwrap()
        .send_chat(Some("一起去出猪屋！"), None)
        .unwrap();
    for client in [&mut host, &mut third, &mut fourth] {
        poll_until(client, |s| {
            s.chat_log
                .back()
                .is_some_and(|m| m.text.as_deref() == Some("一起去出猪屋！"))
        });
    }
    host.client.as_mut().unwrap().leave().unwrap();
    poll_until(&mut host, |s| s.host.is_none());
    assert!(TcpStream::connect_timeout(&addr, Duration::from_millis(250)).is_err());
    let _reuse = UdpSocket::bind(udp).expect("beacon stopped");
    poll_until(&mut guest, |s| s.state() != ConnectionState::Joined);
}
