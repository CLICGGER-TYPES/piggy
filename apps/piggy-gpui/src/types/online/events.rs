use super::*;

impl OnlineUiState {
    pub(crate) fn apply_events(&mut self, events: Vec<ClientEvent>) -> bool {
        let mut drop_client = false;
        for event in events {
            if !matches!(&event, ClientEvent::Chat { .. })
                && let Ok(json) = serde_json::to_string(&event)
            {
                online_log(&json);
            }
            // Periodic pose snapshots should keep portraits current without
            // replacing chat, connection and room activity in the event feed.
            if !matches!(&event, ClientEvent::RoomState { room } if room.players.len() == self.room_player_count)
            {
                self.event_log.push_back(event_summary(&event));
                if self.event_log.len() > 5 {
                    self.event_log.pop_front();
                }
            }
            match event {
                ClientEvent::StateChanged { state } => {
                    if self.last_state == ConnectionState::Reconnecting
                        && state == ConnectionState::Joined
                    {
                        self.notice = Some("已回到房间".to_owned());
                    }
                    if state == ConnectionState::Joined {
                        self.password_prompt = false;
                    }
                    self.last_state = state;
                }
                ClientEvent::RoomState { room } => {
                    if room.players.len() != self.room_player_count {
                        self.room_player_count = room.players.len();
                        // Occupancy is already visible in the joined room header.
                        self.notice = (self.state() != ConnectionState::Joined)
                            .then(|| format!("房间更新：{} 人", self.room_player_count));
                    }
                    self.update_game(room.game);
                }
                ClientEvent::PlayerJoined { player } => {
                    self.notice = Some(format!("{} 加入了房间", player.name));
                }
                ClientEvent::PlayerLeft { player } => {
                    self.notice = Some(format!("{} 离开了房间", player.name));
                }
                ClientEvent::SeatChanged {
                    player_id,
                    from,
                    to,
                } => {
                    self.notice = Some(format!("座位调整：{player_id} 从 {from} 号到 {to} 号"));
                }
                ClientEvent::Chat { message } => {
                    self.bubbles.insert(
                        message.from_player_id.clone(),
                        (chat_line(&message), Instant::now()),
                    );
                    if self.chat_log.len() == 20 {
                        self.chat_log.pop_front();
                    }
                    self.chat_log.push_back(message);
                }
                ClientEvent::Interaction { interaction } => self.record_reaction(&interaction),
                ClientEvent::GameUpdated { game } => self.update_game(game),
                ClientEvent::Escalation { error } => {
                    if error.code == ClientErrorCode::BadPassword {
                        self.password_prompt = true;
                        self.password_input = None;
                        self.password_seed.clear();
                    }
                    self.notice = Some(error.zh().to_string());
                }
                ClientEvent::Left { room_code } => {
                    self.notice = Some(format!("已离开房间 {room_code}"));
                    drop_client = true;
                }
            }
        }
        drop_client
    }

    fn update_game(&mut self, game: Option<RoomGameSnapshot>) {
        if let Some(game) = &game {
            self.scores.clone_from(&game.scores);
        }
        self.game = game;
    }

    fn record_reaction(&mut self, interaction: &RoomInteractEvent) {
        self.show_reaction(&interaction.target_player_id, interaction.kind);
    }

    pub(crate) fn show_reaction(&mut self, player_id: &str, kind: InteractionKind) {
        self.reactions.insert(
            player_id.to_owned(),
            (online_reaction(kind).1.to_owned(), Instant::now()),
        );
    }

    pub(crate) fn expire_visuals(&mut self, now: Instant) -> bool {
        let count = self.bubbles.len() + self.reactions.len();
        self.bubbles
            .retain(|_, (_, started)| now.duration_since(*started) < BUBBLE_TIME);
        self.reactions
            .retain(|_, (_, started)| now.duration_since(*started) < REACTION_TIME);
        count != self.bubbles.len() + self.reactions.len()
    }

    pub(crate) fn bubble(&self, id: &str, now: Instant) -> Option<&str> {
        self.bubbles
            .get(id)
            .filter(|(_, started)| now.duration_since(*started) < BUBBLE_TIME)
            .map(|(line, _)| line.as_str())
    }

    pub(crate) fn reaction(&self, id: &str, now: Instant) -> Option<(&str, f32)> {
        let (line, started) = self.reactions.get(id)?;
        let age = now.duration_since(*started);
        (age < REACTION_TIME).then_some((line.as_str(), age.as_secs_f32()))
    }

    pub(crate) fn joined_session(&self) -> Option<piggy_room_client::model::SessionInfo> {
        self.client
            .as_ref()
            .filter(|c| c.is_joined())?
            .session_info()
    }

    pub(crate) fn speak_locally(&mut self, name: &str, text: String) {
        use piggy_core::extension_ipc::{CHAT_HISTORY, RoomChatEntry};
        let id = self.local_chat.back().map_or(1, |m| m.id + 1);
        if self.local_chat.len() >= CHAT_HISTORY {
            self.local_chat.pop_front();
        }
        self.local_chat.push_back(RoomChatEntry {
            id,
            sender_id: "local".into(),
            sender_name: name.chars().take(80).collect(),
            text,
            is_self: true,
        });
        self.local_spoke = Some(Instant::now());
    }

    pub(crate) fn host_bubble(&self) -> Option<&str> {
        if let Some(me) = self.joined_session() {
            return self.bubble(&me.player_id, Instant::now());
        }
        self.local_spoke.filter(|t| t.elapsed() < BUBBLE_TIME)?;
        Some(&self.local_chat.back()?.text)
    }

    pub(crate) fn recent_chat(&self) -> Vec<piggy_core::extension_ipc::RoomChatEntry> {
        use piggy_core::extension_ipc::{CHAT_HISTORY, RoomChatEntry};
        let Some(me) = self.joined_session() else {
            return self.local_chat.iter().cloned().collect();
        };
        self.chat_log
            .iter()
            .skip(self.chat_log.len().saturating_sub(CHAT_HISTORY))
            .map(|m| RoomChatEntry {
                id: m.seq,
                sender_id: m.from_player_id.clone(),
                sender_name: m.from_name.clone(),
                text: chat_line(m),
                is_self: m.from_player_id == me.player_id,
            })
            .collect()
    }

    pub(crate) fn desktop_visitors(&self) -> Vec<DesktopVisitor> {
        if self.state() != ConnectionState::Joined {
            return Vec::new();
        }
        let Some((room, me)) = self
            .client
            .as_ref()
            .and_then(|client| client.room().zip(client.session_info()))
        else {
            return Vec::new();
        };
        self.visitors_at(room, &me.player_id, Instant::now())
    }

    pub(crate) fn visitors_at(
        &self,
        room: &RoomSnapshot,
        me: &str,
        now: Instant,
    ) -> Vec<DesktopVisitor> {
        let mut players: Vec<_> = room
            .players
            .iter()
            .filter(|player| player.connected && player.player_id != me)
            .collect();
        players.sort_unstable_by_key(|player| player.seat);
        players
            .into_iter()
            .take(3)
            .map(|player| {
                let id = &player.player_id;
                let (reaction, reaction_age_secs) =
                    self.reaction(id, now).map_or((None, None), |(line, age)| {
                        (Some(line.to_owned()), Some(age))
                    });
                DesktopVisitor {
                    player_id: id.clone(),
                    name: online_player_name(player).to_owned(),
                    skin: player
                        .pig
                        .as_ref()
                        .map_or("default", |pig| &pig.skin)
                        .to_owned(),
                    action: player
                        .pig
                        .as_ref()
                        .map_or("idle", |pig| &pig.action)
                        .to_owned(),
                    bubble: self.bubble(id, now).map(str::to_owned),
                    reaction,
                    reaction_age_secs,
                }
            })
            .collect()
    }

    pub(crate) fn select_target(&mut self, requested: Option<&str>) {
        let target = self.client.as_ref().and_then(|client| {
            let (room, me) = client.room().zip(client.session_info())?;
            let remote =
                |player: &&PlayerSnapshot| player.connected && player.player_id != me.player_id;
            requested
                .or(self.selected_target.as_deref())
                .and_then(|id| room.player(id))
                .filter(remote)
                .or_else(|| {
                    room.players
                        .iter()
                        .filter(remote)
                        .min_by_key(|player| player.seat)
                })
                .map(|player| player.player_id.clone())
        });
        self.selected_target = target;
    }
}
