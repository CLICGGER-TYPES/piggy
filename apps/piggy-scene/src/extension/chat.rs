//! Process keys and IME callbacks in winit order. Preedit is transient and
//! never enters the draft, the socket, or a pig's speech balloon.
use super::*;
use bevy::{
    input::keyboard::Key,
    window::{Ime, PrimaryWindow, WindowEvent},
};
use piggy_core::extension_ipc::{CHAT_HISTORY, CHAT_LIMIT, RoomChatEntry};

#[derive(Default)]
pub struct Chat {
    pub open: bool,
    pub unread: bool,
    pub draft: String,
    pub preedit: String,
    last_friend: Option<(String, u64)>,
}

impl Chat {
    pub fn set_open(&mut self, open: bool) {
        self.open = open;
        self.preedit.clear();
        if open {
            self.unread = false;
        }
    }

    pub fn observe(&mut self, snapshot: &Snapshot) {
        let Some(newest) = snapshot.room_chat.iter().rev().find(|line| !line.is_self) else {
            self.last_friend = None;
            self.unread = false;
            return;
        };
        let code = snapshot.room_code.as_deref().unwrap_or_default();
        if self
            .last_friend
            .as_ref()
            .is_none_or(|(c, id)| c != code || *id != newest.id)
        {
            self.unread = !self.open;
            self.last_friend = Some((code.to_owned(), newest.id));
        }
    }

    fn insert(&mut self, text: &str) {
        let space = CHAT_LIMIT.saturating_sub(self.draft.chars().count());
        self.draft
            .extend(text.chars().filter(|c| !c.is_control()).take(space));
    }

    pub fn display(&self) -> String {
        if self.draft.is_empty() && self.preedit.is_empty() {
            return "说点什么…".into();
        }
        let full = format!("{}{}│", self.draft, self.preedit);
        // Keep the caret visible even with an 80-character CJK draft.
        let mut width = 0;
        for (index, ch) in full.char_indices().rev() {
            width += if ch.is_ascii() { 1 } else { 2 };
            if width > 34 {
                return format!("…{}", &full[index + ch.len_utf8()..]);
            }
        }
        full
    }

    fn key(&mut self, key: &Key, repeat: bool) -> bool {
        if !self.open {
            if !repeat
                && (matches!(key, Key::Enter)
                    || matches!(key, Key::Character(c) if c.eq_ignore_ascii_case("t")))
            {
                self.set_open(true);
            }
            return false;
        }
        if matches!(key, Key::Escape) {
            self.set_open(false);
        } else if self.preedit.is_empty() {
            match key {
                Key::Character(text) => self.insert(text),
                Key::Space => self.insert(" "),
                Key::Backspace => {
                    self.draft.pop();
                }
                Key::Enter if !repeat => return true,
                _ => {}
            }
        }
        false
    }

    fn ime(&mut self, event: &Ime) {
        if !self.open {
            return;
        }
        match event {
            Ime::Preedit { value, .. } => self.preedit.clone_from(value),
            Ime::Commit { value, .. } => {
                self.preedit.clear();
                self.insert(value);
            }
            Ime::Disabled { .. } => self.preedit.clear(),
            Ime::Enabled { .. } => {}
        }
    }
}

pub fn send(text: &str, game: &mut Game, link: Option<&mut Connection>) -> bool {
    let text = text.trim();
    if text.is_empty() || !game.ready {
        return false;
    }
    if let Some(link) = link {
        if !game.snapshot.room_commands {
            game.hint("请更新桌宠后再发送消息");
            return false;
        }
        if link
            .0
            .send(&Message::SendRoomChat { text: text.into() })
            .is_err()
        {
            game.hint("发送失败，请稍后重试");
            return false;
        }
    } else {
        let history = &mut game.snapshot.room_chat;
        let id = history.last().map_or(1, |e| e.id + 1);
        if history.len() >= CHAT_HISTORY {
            history.remove(0);
        }
        history.push(RoomChatEntry {
            id,
            sender_id: "local".into(),
            sender_name: game.snapshot.name.clone(),
            text: text.into(),
            is_self: true,
        });
    }
    game.actors[0].say(text);
    true
}

#[allow(clippy::too_many_arguments)]
pub fn input(
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    mut events: MessageReader<WindowEvent>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut hud: ResMut<hud::Hud>,
    mut game: ResMut<Game>,
    mut rig: ResMut<play::Rig>,
    mut link: Option<ResMut<Connection>>,
) {
    hud.chat.observe(&game.snapshot);
    let mut consumed = hud.chat.open;
    let mut lost = !window.focused;
    let mut committed = false;
    for event in events.read() {
        if matches!(event, WindowEvent::WindowFocused(focus) if !focus.focused) {
            lost = true;
        }
        if lost {
            continue;
        }
        match event {
            WindowEvent::Ime(ime) => {
                hud.chat.ime(ime);
                committed |= matches!(ime, Ime::Commit { .. });
            }
            WindowEvent::KeyboardInput(k) if k.state.is_pressed() => {
                if hud.menu && k.logical_key == Key::Escape {
                    hud.menu = false;
                    consumed = true;
                } else if !(committed && k.logical_key == Key::Enter) {
                    if hud.chat.key(&k.logical_key, k.repeat)
                        && send(&hud.chat.draft, &mut game, link.as_deref_mut())
                    {
                        hud.chat.draft.clear();
                    }
                    if hud.chat.open {
                        hud.menu = false;
                        consumed = true;
                    }
                }
            }
            _ => {}
        }
    }
    if lost {
        hud.blur();
        rig.over_ui = false;
        mouse.reset_all();
        if game.editor.selection.is_some() {
            game.edit(play::Edit::Cancel);
        }
    }
    // A left click may close the drawer later this frame. Don't let any
    // concurrent scroll, held drag buttons or Tab fall through to the camera.
    hud.block_controls = lost || consumed;
    if hud.block_controls {
        mouse.reset(MouseButton::Right);
        mouse.reset(MouseButton::Middle);
        keys.reset_all();
        if let Some(host) = game.actors.first_mut() {
            host.stop_steering();
        }
    }
    if window.ime_enabled != hud.chat.open {
        window.ime_enabled = hud.chat.open;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ime_preedit_stays_out_of_draft_and_enter_does_not_send_a_candidate() {
        let mut chat = Chat::default();
        let window = Entity::PLACEHOLDER;
        chat.key(&Key::Character("t".into()), false);
        chat.key(&Key::Character("w".into()), false);
        chat.ime(&Ime::Preedit {
            window,
            value: "nihao".into(),
            cursor: Some((5, 5)),
        });
        assert!(chat.display().contains("nihao"));
        assert!(!chat.key(&Key::Enter, false));
        assert_eq!(chat.draft, "w");
        chat.ime(&Ime::Commit {
            window,
            value: "你好".into(),
        });
        chat.key(&Key::Backspace, false);
        assert_eq!(chat.draft, "w你");
        assert!(chat.key(&Key::Enter, false));
        chat.key(&Key::Escape, false);
        chat.ime(&Ime::Commit {
            window,
            value: "迟到".into(),
        });
        assert!(!chat.open);
        assert_eq!(chat.draft, "w你");
    }

    #[test]
    fn standalone_messages_are_bounded_and_only_friends_mark_unread() {
        let mut game = Game::default();
        game.sync(Snapshot::default());
        let mut chat = Chat::default();
        chat.insert(&"你\n".repeat(90));
        assert_eq!(chat.draft.chars().count(), CHAT_LIMIT);
        assert!(!send("  ", &mut game, None));
        for _ in 0..20 {
            assert!(send("hello", &mut game, None));
        }
        assert_eq!(game.actors[0].bubble(), Some("hello"));
        assert_eq!(game.snapshot.room_chat.len(), CHAT_HISTORY);
        chat.observe(&game.snapshot);
        assert!(!chat.unread);
        game.snapshot.room_chat[0].is_self = false;
        chat.observe(&game.snapshot);
        assert!(chat.unread);
        chat.set_open(true);
        chat.set_open(false);
        chat.observe(&game.snapshot);
        assert!(!chat.unread);
    }
}
