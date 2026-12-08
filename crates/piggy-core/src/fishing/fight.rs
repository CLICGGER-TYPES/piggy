//! Three manual-fight rules, kept pure so the panel and tests share them.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FightMode {
    Ring,
    Bar,
    Pull,
}

impl FightMode {
    pub fn key(self) -> &'static str {
        match self {
            Self::Ring => "ring",
            Self::Bar => "bar",
            Self::Pull => "pull",
        }
    }
}

pub fn pick_mode(seed: u64) -> FightMode {
    match seed % 3 {
        0 => FightMode::Ring,
        1 => FightMode::Bar,
        _ => FightMode::Pull,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FightState {
    pub mode: FightMode,
    pub progress: i64,
    pub misses: u8,
    pub tension: i64,
    pub slack_ms: i64,
    pub done: bool,
    pub won: bool,
}

impl FightState {
    pub fn new(mode: FightMode) -> Self {
        Self {
            mode,
            progress: 20,
            misses: 0,
            tension: 50,
            slack_ms: 0,
            done: false,
            won: false,
        }
    }

    /// A tap/pull. `roll` is 0..1 from the injected RNG.
    pub fn tap(&mut self, roll: f64) {
        if self.done {
            return;
        }
        match self.mode {
            FightMode::Ring => {
                if roll < 0.35 {
                    self.misses += 1;
                    if self.misses >= 3 {
                        self.done = true;
                    }
                } else {
                    self.progress += 25;
                }
            }
            FightMode::Bar => {
                if roll < 0.12 {
                    self.progress -= 8;
                } else {
                    self.progress += 18;
                }
                self.tension = (self.tension + 12).min(100);
            }
            FightMode::Pull => {
                if roll < 0.15 {
                    self.done = true;
                } else {
                    self.progress += 22;
                }
            }
        }
        if self.progress >= 100 {
            self.progress = 100;
            self.done = true;
            self.won = true;
        }
    }

    /// Time step for the bar/pull modes; ring ignores slipping.
    pub fn tick(&mut self, ms: i64, holding: bool) {
        if self.done {
            return;
        }
        match self.mode {
            FightMode::Ring => {}
            FightMode::Bar => {
                self.tension = (self.tension + if holding { 18 } else { -14 }).clamp(0, 100);
                if self.tension > 92 {
                    self.done = true;
                } else if (35..=75).contains(&self.tension) {
                    self.progress += 2;
                } else {
                    self.progress -= 1;
                }
                if self.progress >= 100 {
                    self.progress = 100;
                    self.done = true;
                    self.won = true;
                }
            }
            FightMode::Pull => {
                if holding {
                    self.progress += 3;
                    self.slack_ms = 0;
                } else {
                    self.slack_ms += ms;
                    self.progress -= 1;
                }
                if self.slack_ms > 8_000 || self.progress <= 0 {
                    self.done = true;
                }
                if self.progress >= 100 {
                    self.progress = 100;
                    self.done = true;
                    self.won = true;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_is_deterministic_and_covers_three() {
        assert_eq!(pick_mode(0), FightMode::Ring);
        assert_eq!(pick_mode(1), FightMode::Bar);
        assert_eq!(pick_mode(2), FightMode::Pull);
    }

    #[test]
    fn ring_needs_three_misses_to_fail_or_four_hits_to_win() {
        let mut ring = FightState::new(FightMode::Ring);
        ring.tap(0.1);
        ring.tap(0.1);
        assert!(!ring.done);
        ring.tap(0.1);
        assert!(ring.done && !ring.won);
        let mut ring = FightState::new(FightMode::Ring);
        for _ in 0..4 {
            ring.tap(0.9);
        }
        assert!(ring.done && ring.won);
    }

    #[test]
    fn bar_holding_raises_tension_and_progress() {
        let mut bar = FightState::new(FightMode::Bar);
        let before = bar.progress;
        for _ in 0..20 {
            bar.tick(500, true);
        }
        assert!(bar.progress > before);
        assert!(bar.done);
    }

    #[test]
    fn pull_fails_when_slack_or_break_roll() {
        let mut pull = FightState::new(FightMode::Pull);
        pull.tap(0.05);
        assert!(pull.done && !pull.won);
        let mut pull = FightState::new(FightMode::Pull);
        pull.tick(9_000, false);
        assert!(pull.done && !pull.won);
        let mut pull = FightState::new(FightMode::Pull);
        for _ in 0..4 {
            pull.tap(0.9);
        }
        assert!(pull.done && pull.won);
    }
}
