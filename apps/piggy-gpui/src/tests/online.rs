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
    // Existing entries are all still present.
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
        AppKey::Stats,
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
