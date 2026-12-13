use super::*;

impl RoomClient {
    // ---- frame handling ------------------------------------------------

    pub(super) fn handle_frame(&mut self, line: &[u8]) {
        let Ok(frame) = serde_json::from_slice::<InboundReply>(line) else {
            return;
        };
        match frame.op.as_str() {
            "welcome" => self.on_welcome(frame),
            "ok" => self.on_ok(frame),
            "error" => self.on_error_frame(frame),
            "event" => self.on_event(frame),
            _ => {}
        }
    }

    fn on_welcome(&mut self, frame: InboundReply) {
        if !matches!(self.awaiting, Some(Awaiting::Welcome { .. })) {
            return;
        }
        let proto = frame
            .data
            .as_ref()
            .and_then(|data| data.get("proto"))
            .and_then(Value::as_str)
            .unwrap_or("");
        if proto != PROTOCOL {
            self.fatal(ClientError::new(ClientErrorCode::ProtocolMismatch));
            return;
        }
        self.awaiting = None;
        let now = self.clock.now_ms();
        self.send_action(now);
    }

    fn on_ok(&mut self, frame: InboundReply) {
        let kind = match &self.awaiting {
            Some(Awaiting::Result { id, purpose, .. }) if frame.re == Some(*id) => {
                Some(PendingKind::Joined(*purpose))
            }
            Some(Awaiting::State { id }) if frame.re == Some(*id) => Some(PendingKind::State),
            Some(Awaiting::Leave { id }) if frame.re == Some(*id) => Some(PendingKind::Leave),
            _ => None,
        };
        let Some(kind) = kind else {
            return;
        };
        self.awaiting = None;
        let data = frame.data.unwrap_or(Value::Null);
        match kind {
            PendingKind::Joined(purpose) => self.on_joined(data, purpose),
            PendingKind::State => self.on_state_reply(&data),
            PendingKind::Leave => self.on_left(),
            PendingKind::Welcome => {}
        }
    }

    fn on_error_frame(&mut self, frame: InboundReply) {
        let data = frame.data.as_ref();
        let code = data
            .and_then(|data| data.get("code"))
            .and_then(Value::as_str)
            .unwrap_or("UNKNOWN");
        let message = data
            .and_then(|data| data.get("message"))
            .and_then(Value::as_str)
            .map(str::to_string);
        let error = ClientError::from_wire(code, message);
        let kind = match &self.awaiting {
            Some(Awaiting::Welcome { .. }) => Some(PendingKind::Welcome),
            Some(Awaiting::Result { id, purpose, .. })
                if frame.re.is_none() || frame.re == Some(*id) =>
            {
                Some(PendingKind::Joined(*purpose))
            }
            Some(Awaiting::State { id }) if frame.re.is_none() || frame.re == Some(*id) => {
                Some(PendingKind::State)
            }
            Some(Awaiting::Leave { id }) if frame.re.is_none() || frame.re == Some(*id) => {
                Some(PendingKind::Leave)
            }
            _ => None,
        };
        let Some(kind) = kind else {
            // A rejected in-room action should leave the seat usable.
            let action_rejected = self.is_joined()
                && frame.re.is_some()
                && matches!(code, "BAD_REQUEST" | "UNKNOWN_COMMAND");
            if action_rejected || error.retryable() {
                self.emit_error(error);
            } else {
                self.fatal(error);
            }
            return;
        };
        self.awaiting = None;
        match kind {
            PendingKind::Welcome | PendingKind::Joined(_) => {
                if error.retryable() {
                    self.retry_with_error(error, self.clock.now_ms());
                } else {
                    self.fatal(error);
                }
            }
            PendingKind::State | PendingKind::Leave => {
                if error.retryable() {
                    self.emit_error(error);
                } else {
                    self.fatal(error);
                }
            }
        }
    }

    fn on_event(&mut self, frame: InboundReply) {
        let Some(data) = frame.data else {
            return;
        };
        let Some(kind) = data.get("type").and_then(Value::as_str) else {
            return;
        };
        match kind {
            "player_joined" => {
                let Some(room) = parse_room(data.get("room")) else {
                    return;
                };
                let Some(player) = parse_player(data.get("player")) else {
                    return;
                };
                self.room = Some(room.clone());
                self.update_me_from_room();
                self.pending.push_back(ClientEvent::PlayerJoined { player });
                self.pending.push_back(ClientEvent::RoomState { room });
            }
            "player_left" => {
                let Some(room) = parse_room(data.get("room")) else {
                    return;
                };
                let Some(player) = parse_player(data.get("player")) else {
                    return;
                };
                self.room = Some(room.clone());
                self.update_me_from_room();
                self.pending.push_back(ClientEvent::PlayerLeft { player });
                self.pending.push_back(ClientEvent::RoomState { room });
            }
            "room_closed" => {
                let reason = data
                    .get("reason")
                    .and_then(Value::as_str)
                    .unwrap_or("room_closed");
                self.release_conn();
                self.awaiting = None;
                self.room = None;
                self.me = None;
                let error =
                    ClientError::new(ClientErrorCode::RoomClosed).with_detail(reason.to_string());
                self.last_error = Some(error.clone());
                self.pending.push_back(ClientEvent::Escalation { error });
                self.set_state(ConnectionState::Fatal);
            }
            "room_chat" => {
                if let Ok(message) = serde_json::from_value(data) {
                    self.pending.push_back(ClientEvent::Chat { message });
                }
            }
            "room_interact" => {
                if let Ok(interaction) = serde_json::from_value(data) {
                    self.pending
                        .push_back(ClientEvent::Interaction { interaction });
                }
            }
            "room_game" => {
                if let Ok(update) = serde_json::from_value::<GameUpdate>(data)
                    && let Some(room) = self.room.as_mut()
                    && room.code == update.room
                    && room.seq <= update.seq
                {
                    room.seq = update.seq;
                    room.game = update.game.clone();
                    self.pending
                        .push_back(ClientEvent::GameUpdated { game: update.game });
                }
            }
            _ => {}
        }
    }

    fn on_joined(&mut self, data: Value, purpose: Purpose) {
        let Some(room) = parse_room(data.get("room")) else {
            self.fatal(ClientError::new(ClientErrorCode::Server).with_detail("missing room"));
            return;
        };
        let Some(you) = parse_you(data.get("you")) else {
            self.fatal(ClientError::new(ClientErrorCode::Server).with_detail("missing seat"));
            return;
        };
        let existing_token = match self.session.as_ref().map(|session| &session.action) {
            Some(Action::Resume { token, .. }) => Some(token.clone()),
            _ => None,
        };
        let Some(token) = you.token.clone().or(existing_token) else {
            self.fatal(ClientError::new(ClientErrorCode::TokenInvalid));
            return;
        };
        if let Some(session) = self.session.as_mut() {
            session.action = Action::Resume {
                code: room.code.clone(),
                token,
            };
        }
        self.me = Some(Me {
            player_id: you.player_id,
            seat: you.seat,
            role: you.role,
        });
        let diff = purpose == Purpose::Reconnect || self.room.is_some();
        self.attempt = 0;
        self.last_error = None;
        self.last_ping_ms = self.clock.now_ms();
        self.set_state(ConnectionState::Joined);
        self.sync_room(room, diff);
    }

    fn on_state_reply(&mut self, data: &Value) {
        let Some(room) = parse_room(data.get("room")) else {
            self.fatal(ClientError::new(ClientErrorCode::Server).with_detail("missing room"));
            return;
        };
        if let Some(you) = parse_you(data.get("you")) {
            self.me = Some(Me {
                player_id: you.player_id,
                seat: you.seat,
                role: you.role,
            });
        }
        self.sync_room(room, true);
    }

    fn on_left(&mut self) {
        let room_code = self
            .room
            .as_ref()
            .map(|room| room.code.clone())
            .or_else(|| self.room_code().map(str::to_string))
            .unwrap_or_default();
        self.release_conn();
        self.session = None;
        self.room = None;
        self.me = None;
        self.pending.push_back(ClientEvent::Left { room_code });
        self.set_state(ConnectionState::Disconnected);
    }
    fn sync_room(&mut self, room: RoomSnapshot, diff: bool) {
        if diff && let Some(old) = self.room.as_ref() {
            for old_player in &old.players {
                match room.player(&old_player.player_id) {
                    None => self.pending.push_back(ClientEvent::PlayerLeft {
                        player: old_player.clone(),
                    }),
                    Some(new_player) if new_player.seat != old_player.seat => {
                        self.pending.push_back(ClientEvent::SeatChanged {
                            player_id: new_player.player_id.clone(),
                            from: old_player.seat,
                            to: new_player.seat,
                        });
                    }
                    Some(_) => {}
                }
            }
            for new_player in &room.players {
                if old.player(&new_player.player_id).is_none() {
                    self.pending.push_back(ClientEvent::PlayerJoined {
                        player: new_player.clone(),
                    });
                }
            }
        }
        self.room = Some(room.clone());
        self.update_me_from_room();
        self.pending.push_back(ClientEvent::RoomState { room });
    }

    fn update_me_from_room(&mut self) {
        let Some(me) = self.me.as_mut() else {
            return;
        };
        let Some(room) = self.room.as_ref() else {
            return;
        };
        if let Some(player) = room.player(&me.player_id) {
            me.seat = player.seat;
            me.role = player.role.clone();
        }
    }
}

fn parse_room(value: Option<&Value>) -> Option<RoomSnapshot> {
    serde_json::from_value(value?.clone()).ok()
}

fn parse_player(value: Option<&Value>) -> Option<PlayerSnapshot> {
    serde_json::from_value(value?.clone()).ok()
}

fn parse_you(value: Option<&Value>) -> Option<YouData> {
    serde_json::from_value(value?.clone()).ok()
}
