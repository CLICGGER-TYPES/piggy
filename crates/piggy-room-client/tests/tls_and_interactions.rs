use std::fs;
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use piggy_room::server::{RunningServer, ServerConfig};
use piggy_room_client::{
    ClientConfig, ClientErrorCode, ClientEvent, ConnectionState, Gesture, InteractionKind,
    RoomClient, RoomGameSnapshot, RoomInvite, RoundState, SystemClock, TcpTransport, TlsOptions,
    TlsTransport, Transport,
};

const ACCESS_KEY: &str = "loopback-access";
const PASSWORD: &str = "loopback-room";
const WAIT: Duration = Duration::from_secs(3);
const READ_POLL: Duration = Duration::from_millis(10);

fn server_config() -> ServerConfig {
    ServerConfig {
        listen: "127.0.0.1:0".parse().unwrap(),
        log: false,
        ..ServerConfig::default()
    }
}

fn client(transport: impl Transport + 'static, access_key: Option<&str>) -> RoomClient {
    RoomClient::new(
        ClientConfig {
            connect_timeout_ms: 1_000,
            access_key: access_key.map(str::to_string),
            ..ClientConfig::default()
        },
        Box::new(transport),
        Arc::new(SystemClock),
    )
}

fn plain_client(access_key: Option<&str>) -> RoomClient {
    client(TcpTransport::with_read_poll_timeout(READ_POLL), access_key)
}

fn wait_event(client: &mut RoomClient, matches: impl Fn(&ClientEvent) -> bool) -> ClientEvent {
    let deadline = Instant::now() + WAIT;
    while Instant::now() < deadline {
        if let Some(event) = client.poll().into_iter().find(&matches) {
            return event;
        }
        thread::sleep(Duration::from_millis(2));
    }
    panic!(
        "missing event, state {:?}, last error {:?}",
        client.state(),
        client.last_error()
    );
}

fn wait_joined(client: &mut RoomClient) {
    wait_event(client, |event| {
        matches!(
            event,
            ClientEvent::StateChanged {
                state: ConnectionState::Joined
            }
        )
    });
}

fn assert_fatal(client: &mut RoomClient, code: ClientErrorCode, zh: &str) {
    let ClientEvent::Escalation { error } = wait_event(client, |event| {
        matches!(event, ClientEvent::Escalation { .. })
    }) else {
        unreachable!();
    };
    assert_eq!(client.state(), ConnectionState::Fatal);
    assert_eq!(error.code, code);
    assert_eq!(error.zh(), zh);
    assert!(!error.retryable());
    client.retry_now();
    assert!(client.poll().is_empty());
    assert_eq!(client.retry_attempt(), 0);
}

fn play_round(players: &mut [&mut RoomClient], round_id: u64) {
    let host_id = players[0].session_info().unwrap().player_id;
    players[0].send_game_start().unwrap();
    for client in players.iter_mut() {
        wait_game(client, |game| {
            game.round_id == round_id
                && game.state == RoundState::Picking
                && game.submitted.is_empty()
                && game.choices.is_none()
        });
    }

    let count = players.len();
    for index in 0..count {
        let choice = if index == 0 { "rock" } else { "scissors" };
        players[index].send_game_move(choice).unwrap();
        for client in players.iter_mut() {
            if index + 1 < count {
                wait_game(client, |game| {
                    game.round_id == round_id
                        && game.state == RoundState::Picking
                        && game.submitted.len() == index + 1
                        && game.choices.is_none()
                });
            } else {
                wait_game(client, |game| {
                    game.round_id == round_id
                        && game.state == RoundState::Settled
                        && game.submitted.len() == count
                        && game.winners == [host_id.as_str()]
                        && game.scores.get(&host_id).copied().map(u64::from) == Some(round_id)
                        && game.choices.as_ref().is_some_and(|choices| {
                            choices.len() == count
                                && choices[&host_id] == Gesture::Rock
                                && choices.iter().all(|(id, choice)| {
                                    id == &host_id || *choice == Gesture::Scissors
                                })
                        })
                });
            }
        }
    }
}

fn wait_game(client: &mut RoomClient, matches: impl Fn(&RoomGameSnapshot) -> bool) {
    let ClientEvent::GameUpdated { game } = wait_event(
        client,
        |event| matches!(event, ClientEvent::GameUpdated { game: Some(game) } if matches(game)),
    ) else {
        unreachable!();
    };
    assert_eq!(client.room().unwrap().game, game);
}

#[test]
fn protected_room_broadcasts_chat_interactions_and_two_and_three_player_games() {
    let server = RunningServer::start(ServerConfig {
        access_key: Some(ACCESS_KEY.to_string()),
        ..server_config()
    })
    .unwrap();
    let addr = server.addr.to_string();
    let mut host = plain_client(Some(ACCESS_KEY));
    assert!(host.send_game_start().is_err());
    host.connect_create_with(&addr, "Host", Some(3), Some(PASSWORD.to_string()))
        .unwrap();
    wait_joined(&mut host);
    let room = host.room().unwrap();
    assert_eq!(room.max_players, 3);
    assert!(room.has_password);
    let code = room.code.clone();
    assert!(!host.room_invite().unwrap().tls);
    assert!(host.room_invite_with_tls(true).unwrap().tls);

    let mut rejected = plain_client(Some("wrong-key"));
    rejected.connect_create(&addr, "Rejected").unwrap();
    assert_fatal(
        &mut rejected,
        ClientErrorCode::BadAccessKey,
        "服务器访问密钥不正确",
    );

    let mut guest = plain_client(Some(ACCESS_KEY));
    guest
        .connect_join_with(&addr, &code, "Guest", Some("wrong-password".to_string()))
        .unwrap();
    assert_fatal(&mut guest, ClientErrorCode::BadPassword, "房间密码不正确");
    guest
        .connect_join_with(&addr, &code, "Guest", Some(PASSWORD.to_string()))
        .unwrap();
    wait_joined(&mut guest);
    play_round(&mut [&mut host, &mut guest], 1);

    let mut third = plain_client(Some(ACCESS_KEY));
    third
        .connect_join_with(&addr, &code, "Third", Some(PASSWORD.to_string()))
        .unwrap();
    wait_joined(&mut third);
    assert_eq!(third.room().unwrap().players.len(), 3);
    assert_eq!(third.room().unwrap().game, host.room().unwrap().game);

    let host_id = host.session_info().unwrap().player_id;
    let target_id = guest.session_info().unwrap().player_id;
    host.send_chat(Some("大家好"), None).unwrap();
    for member in [&mut host, &mut guest, &mut third] {
        wait_event(member, |event| {
            matches!(event, ClientEvent::Chat { message }
                if message.room == code && message.from_player_id == host_id
                    && message.from_name == "Host" && message.text.as_deref() == Some("大家好")
                    && message.emote.is_none() && message.at_ms > 0)
        });
        assert_eq!(member.room().unwrap().players.len(), 3);
    }
    guest.send_chat(None, Some("wave")).unwrap();
    for member in [&mut host, &mut guest, &mut third] {
        wait_event(member, |event| {
            matches!(event, ClientEvent::Chat { message } if message.from_player_id == target_id
                && message.text.is_none() && message.emote.as_deref() == Some("wave"))
        });
    }

    // A rejected action and a regular state request can be in flight together.
    host.send_chat(None, None).unwrap();
    host.request_state().unwrap();
    let mut received = Vec::new();
    let deadline = Instant::now() + WAIT;
    while received.len() < 2 && Instant::now() < deadline {
        received.extend(host.poll().into_iter().filter(|event| {
            matches!(
                event,
                ClientEvent::Escalation { .. } | ClientEvent::RoomState { .. }
            )
        }));
    }
    assert!(matches!(&received[..],
        [ClientEvent::Escalation { error }, ClientEvent::RoomState { .. }]
        if error.detail.as_deref().is_some_and(|detail| detail.starts_with("BAD_REQUEST:"))));
    assert!(host.is_joined());

    for (wire_kind, kind, item_id, item_name) in [
        ("pet", InteractionKind::Pet, None, None),
        (
            "feed",
            InteractionKind::Feed,
            Some("carrot"),
            Some("胡萝卜"),
        ),
        ("gift", InteractionKind::Gift, Some("rose"), Some("玫瑰")),
        ("wave", InteractionKind::Wave, None, None),
        ("cheer", InteractionKind::Cheer, None, None),
    ] {
        host.send_interact(&target_id, wire_kind, item_id, item_name)
            .unwrap();
        for member in [&mut host, &mut guest, &mut third] {
            wait_event(member, |event| {
                matches!(event, ClientEvent::Interaction { interaction }
                    if interaction.room == code && interaction.from_player_id == host_id
                        && interaction.target_player_id == target_id
                        && interaction.target_name == "Guest" && interaction.kind == kind
                        && interaction.item_id.as_deref() == item_id
                        && interaction.item_name.as_deref() == item_name)
            });
        }
    }

    play_round(&mut [&mut host, &mut guest, &mut third], 2);
    host.send_game_cancel().unwrap();
    for member in [&mut host, &mut guest, &mut third] {
        wait_event(member, |event| {
            matches!(event, ClientEvent::GameUpdated { game: None })
        });
        assert!(member.room().unwrap().game.is_none());
    }
}

struct CertDir(PathBuf);

impl CertDir {
    fn generate() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("piggy-client-tls-{}-{nonce}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let dir = Self(path);
        let output = Command::new("openssl")
            .current_dir(&dir.0)
            .args([
                "req",
                "-x509",
                "-newkey",
                "rsa:2048",
                "-nodes",
                "-days",
                "1",
                "-subj",
                "/CN=localhost",
                "-addext",
                "subjectAltName=DNS:localhost,IP:127.0.0.1",
                "-addext",
                "basicConstraints=critical,CA:FALSE",
                "-out",
                "cert.pem",
                "-keyout",
                "key.pem",
            ])
            .output()
            .expect("openssl is required for TLS integration tests");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        dir
    }
}

impl Drop for CertDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn tls_invite_can_join_and_exchange_events_with_custom_ca() {
    let dir = CertDir::generate();
    let cert = dir.0.join("cert.pem");
    let server = RunningServer::start(ServerConfig {
        tls_cert: Some(cert.clone()),
        tls_key: Some(dir.0.join("key.pem")),
        ..server_config()
    })
    .unwrap();
    let addr = server.addr.to_string();
    let mut host = client(
        TlsTransport::new(TlsOptions {
            enabled: true,
            ca_cert_path: Some(cert.clone()),
            ..TlsOptions::default()
        }),
        None,
    );
    host.connect_create_with(&addr, "Host", Some(4), None)
        .unwrap();
    wait_joined(&mut host);
    assert_eq!(host.room().unwrap().max_players, 4);
    let invite = host.room_invite().unwrap();
    assert!(invite.tls);
    assert_eq!(invite.addr, addr);
    let invite = RoomInvite::parse(&invite.render()).unwrap();

    let mut transport = TlsTransport::new(TlsOptions {
        ca_cert_path: Some(cert),
        server_name: Some("localhost".to_string()),
        ..TlsOptions::default()
    });
    transport.read_poll_timeout = READ_POLL;
    let mut guest = client(transport, None);
    guest.connect_invite(&invite, Some("Guest")).unwrap();
    wait_joined(&mut guest);
    assert_eq!(guest.room_invite().unwrap(), invite);
    let idle = Instant::now();
    assert!(guest.poll().is_empty());
    assert!(idle.elapsed() < Duration::from_millis(500));
    assert!(guest.is_joined());

    guest.send_chat(Some("TLS room"), Some("wave")).unwrap();
    for member in [&mut host, &mut guest] {
        wait_event(member, |event| {
            matches!(event, ClientEvent::Chat { message } if message.from_name == "Guest"
                && message.text.as_deref() == Some("TLS room")
                && message.emote.as_deref() == Some("wave"))
        });
    }
    let guest_id = guest.session_info().unwrap().player_id;
    host.send_interact(&guest_id, "pet", None, None).unwrap();
    for member in [&mut host, &mut guest] {
        wait_event(member, |event| {
            matches!(event, ClientEvent::Interaction { interaction } if interaction.kind == InteractionKind::Pet
                && interaction.target_player_id == guest_id)
        });
    }

    let mut untrusted = plain_client(None);
    untrusted
        .connect_invite(&invite, Some("Untrusted"))
        .unwrap();
    let started = Instant::now();
    let events = untrusted.poll();
    assert!(started.elapsed() < WAIT);
    assert_eq!(untrusted.state(), ConnectionState::Reconnecting);
    assert!(events.iter().any(|event| {
        matches!(event, ClientEvent::Escalation { error } if error.code == ClientErrorCode::Network
            && error.detail.as_deref().is_some_and(|detail| detail.contains("TLS handshake failed")
                && detail.contains("UnknownIssuer")))
    }), "{events:?}");
}

#[test]
fn stalled_tls_peer_respects_connect_timeout() {
    // The kernel accepts the TCP connection while the listener stays silent.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = format!("tls://{}", listener.local_addr().unwrap());
    let started = Instant::now();
    let error = TcpTransport::new()
        .connect(&addr, Duration::from_millis(100))
        .err()
        .expect("silent server must fail the handshake");
    assert!(started.elapsed() < Duration::from_secs(1));
    assert!(
        error.to_string().contains("TLS handshake failed"),
        "{error}"
    );
}
