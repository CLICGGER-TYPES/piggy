use super::{
    BOMB_CAP, COMBO_MS, CellKind, Mine, fossil_label,
    generation::{Stream, WIDTH},
    ore_by_key, ore_label,
};

impl Mine {
    fn start_dig(&mut self, index: usize, now: i64) -> Result<(), String> {
        if !self.can_dig(index) {
            return Err("请选择与已挖区域相邻的岩块".into());
        }
        self.settle_stamina(now);
        if self.stamina == 0 {
            return Err("体力不足，休息一会儿再来".into());
        }
        self.stand = index;
        self.last_bonus = 0;
        self.last_action_at_ms = now;
        self.stamina -= 1;
        self.digs = self.digs.saturating_add(1);
        if self.stamina_at_ms == 0 {
            self.stamina_at_ms = now;
        }
        Ok(())
    }

    pub fn dig(&mut self, index: usize, now: i64, coins: &mut i64) -> Result<String, String> {
        self.start_dig(index, now)?;
        let cell = &mut self.cells[index];
        cell.hp = cell.hp.saturating_sub(1);
        self.last_event = if cell.hp > 0 {
            format!("岩层开裂，还需 {} 镐", cell.hp)
        } else {
            self.reveal(index, now, coins)
        };
        Ok(self.last_event.clone())
    }

    pub fn blast(&mut self, index: usize, now: i64, coins: &mut i64) -> Result<String, String> {
        if self.bombs == 0 {
            return Err("宝箱里可以找到炸弹".into());
        }
        self.start_dig(index, now)?;
        self.bombs -= 1;
        let mut opened = 0;
        let mut drops = Vec::new();
        for i in WIDTH..self.cells.len() {
            if self.cells[i].revealed
                || (i / WIDTH).abs_diff(index / WIDTH) > 1
                || (i % WIDTH).abs_diff(index % WIDTH) > 1
            {
                continue;
            }
            let message = self.reveal(i, now, coins);
            match self.cells[i].kind {
                // Keep the chest payout visible even on a crowded blast.
                CellKind::Chest => drops.insert(0, message),
                CellKind::Ore | CellKind::Fossil | CellKind::Ladder => drops.push(message),
                _ => {}
            }
            opened += 1;
        }
        self.last_event = format!("炸开 {opened} 格");
        if !drops.is_empty() {
            self.last_event
                .push_str(&format!(" · {}", drops.join("，")));
        }
        Ok(self.last_event.clone())
    }

    fn reveal(&mut self, index: usize, now: i64, coins: &mut i64) -> String {
        let cell = &mut self.cells[index];
        cell.revealed = true;
        cell.hp = 0;
        match cell.kind {
            CellKind::Ore => {
                let (key, price) = ore_by_key(&cell.key).unwrap_or(("coal", 8));
                self.add_ore(key, price);
                self.ore_count = self.ore_count.saturating_add(1);
                let elapsed = now.saturating_sub(self.combo_at_ms);
                self.combo_count = if (0..=COMBO_MS).contains(&elapsed) {
                    self.combo_count.saturating_add(1)
                } else {
                    1
                };
                self.combo_at_ms = now;
                let bonus = price * i64::from((self.combo_count - 1).min(5)) / 10;
                self.last_bonus = self.last_bonus.saturating_add(bonus);
                *coins = coins.saturating_add(bonus);
                let label = ore_label(key);
                if self.combo_count > 1 {
                    format!("{label} +1 · 连挖 ×{}，金币 +{bonus}", self.combo_count)
                } else {
                    format!("矿袋 · {label} +1")
                }
            }
            CellKind::Fossil => {
                let key = cell.key.clone();
                self.add_fossil(&key);
                format!("图鉴 · {} +1", fossil_label(&key))
            }
            CellKind::Chest => {
                let roll = Stream::new(self.run, usize::from(self.depth) * 101 + index).roll();
                if roll < 0.3 && self.bombs < BOMB_CAP {
                    cell.key = "bomb".into();
                    self.bombs += 1;
                    "开启宝箱 · 炸弹 +1".into()
                } else {
                    cell.key = "coin".into();
                    let base = i64::from(self.depth) * 4;
                    let reward = 10 + base + (roll * base as f64) as i64;
                    self.last_bonus = self.last_bonus.saturating_add(reward);
                    *coins = coins.saturating_add(reward);
                    format!("开启宝箱 · 金币 +{reward}")
                }
            }
            CellKind::Ladder => "发现梯子！".into(),
            _ => "挖开了一块岩土".into(),
        }
    }
}
