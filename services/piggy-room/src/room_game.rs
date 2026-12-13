use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::protocol::{GameAction, Gesture};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoundState {
    Picking,
    Settled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomGameView {
    pub round_id: u64,
    pub state: RoundState,
    pub submitted: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choices: Option<HashMap<String, Gesture>>,
    pub winners: Vec<String>,
    pub summary: String,
    pub scores: HashMap<String, u32>,
    pub updated_at_ms: i64,
}

#[derive(Debug)]
struct Round {
    state: RoundState,
    choices: HashMap<String, Gesture>,
    winners: Vec<String>,
    summary: String,
    updated_at_ms: i64,
}

#[derive(Debug, Default)]
pub(crate) struct RoomGame {
    round_id: u64,
    round: Option<Round>,
    scores: HashMap<String, u32>,
}

impl RoomGame {
    pub(crate) fn view(&self) -> Option<RoomGameView> {
        let round = self.round.as_ref()?;
        let mut submitted: Vec<_> = round.choices.keys().cloned().collect();
        submitted.sort_unstable();
        Some(RoomGameView {
            round_id: self.round_id,
            state: round.state,
            submitted,
            choices: (round.state == RoundState::Settled).then(|| round.choices.clone()),
            winners: round.winners.clone(),
            summary: round.summary.clone(),
            scores: self.scores.clone(),
            updated_at_ms: round.updated_at_ms,
        })
    }

    fn start(&mut self, now_ms: i64) -> &mut Round {
        self.round_id += 1;
        self.round.insert(Round {
            state: RoundState::Picking,
            choices: HashMap::new(),
            winners: Vec::new(),
            summary: "等待出拳".to_string(),
            updated_at_ms: now_ms,
        })
    }

    pub(crate) fn apply(&mut self, action: GameAction, sender: String, now_ms: i64) {
        match action {
            GameAction::Start => {
                self.start(now_ms);
            }
            GameAction::Move { choice } => {
                let round = match self.round.as_mut() {
                    Some(round) if round.state == RoundState::Picking => round,
                    _ => self.start(now_ms),
                };
                round.choices.insert(sender, choice);
                round.updated_at_ms = now_ms;
            }
            GameAction::Cancel => self.round = None,
        }
    }

    pub(crate) fn remove_pick(&mut self, player_id: &str, now_ms: i64) -> bool {
        if let Some(round) = &mut self.round
            && round.state == RoundState::Picking
            && round.choices.remove(player_id).is_some()
        {
            round.updated_at_ms = now_ms;
            return true;
        }
        false
    }

    pub(crate) fn settle(&mut self, connected: &[&str], now_ms: i64) -> bool {
        let Some(round) = &mut self.round else {
            return false;
        };
        if round.state != RoundState::Picking
            || connected.len() < 2
            || connected.iter().any(|id| !round.choices.contains_key(*id))
        {
            return false;
        }

        round
            .choices
            .retain(|id, _| connected.contains(&id.as_str()));
        let gestures: HashSet<_> = round.choices.values().copied().collect();
        if gestures.len() == 2 {
            let winning = gestures.iter().copied().find(|gesture| {
                gestures.contains(&match gesture {
                    Gesture::Rock => Gesture::Scissors,
                    Gesture::Paper => Gesture::Rock,
                    Gesture::Scissors => Gesture::Paper,
                })
            });
            for id in connected {
                if Some(round.choices[*id]) == winning {
                    round.winners.push((*id).to_string());
                    let score = self.scores.entry((*id).to_string()).or_default();
                    *score = score.saturating_add(1);
                }
            }
        }
        round.state = RoundState::Settled;
        round.summary = if round.winners.is_empty() {
            "本轮平局".to_string()
        } else {
            format!("{} 位玩家获胜", round.winners.len())
        };
        round.updated_at_ms = now_ms;
        true
    }
}
