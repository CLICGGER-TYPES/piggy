//! Mining progression, inventory and real-time stamina.
mod excavation;
mod generation;
use serde::{Deserialize, Serialize};

pub const MAX_DEPTH: u8 = 20;
pub const BOMB_PRICE: i64 = 300;
pub const BOMB_CAP: u32 = 5;
pub const GRID_CELLS: usize = 48;
pub const MAX_STAMINA: u16 = 100;
pub const STAMINA_REGEN_MS: i64 = 60_000;
pub const CHECKPOINTS: [u8; 4] = [1, 6, 11, 16];
pub const COMBO_MS: i64 = 6_000;
fn default_stand() -> usize {
    2
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mine {
    pub depth: u8,
    pub stamina: u16,
    pub stamina_at_ms: i64,
    pub run: u32,
    pub pickaxe: u8,
    pub cells: Vec<MineCell>,
    #[serde(default = "default_stand")]
    pub stand: usize,
    pub last_bonus: i64,
    pub last_action_at_ms: i64,
    pub ores: Vec<OreStack>,
    pub last_event: String,
    pub deepest: u8,
    pub digs: u64,
    pub bombs: u32,
    pub ore_count: u64,
    pub fossils: Vec<FossilStack>,
    pub combo_count: u8,
    pub combo_at_ms: i64,
    pub helper: MineHelper,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MineCell {
    pub kind: CellKind,
    pub key: String,
    pub hp: u8,
    pub revealed: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CellKind {
    #[default]
    Soil,
    Rock,
    Hard,
    Ore,
    Fossil,
    Chest,
    Ladder,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OreStack {
    pub key: String,
    pub amount: u32,
    pub price: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FossilStack {
    pub key: String,
    pub amount: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MineHelper {
    pub hired: bool,
    pub cart: u8,
    pub lamp: u8,
    pub floor: u8,
    pub stock: Vec<OreStack>,
    pub used_ms: i64,
    pub last_at_ms: i64,
    pub remainder_ms: i64,
    pub sequence: u64,
}
impl Default for MineHelper {
    fn default() -> Self {
        Self {
            hired: false,
            cart: 0,
            lamp: 0,
            floor: 1,
            stock: Vec::new(),
            used_ms: 0,
            last_at_ms: 0,
            remainder_ms: 0,
            sequence: 0,
        }
    }
}

impl Default for Mine {
    fn default() -> Self {
        let mut mine = Self {
            depth: 1,
            stamina: MAX_STAMINA,
            stamina_at_ms: 0,
            run: 1,
            pickaxe: 1,
            cells: Vec::new(),
            stand: default_stand(),
            last_bonus: 0,
            last_action_at_ms: 0,
            ores: Vec::new(),
            last_event: "准备好开始挖矿".into(),
            deepest: 1,
            digs: 0,
            bombs: 0,
            ore_count: 0,
            fossils: Vec::new(),
            combo_count: 0,
            combo_at_ms: 0,
            helper: MineHelper::default(),
        };
        mine.generate_floor();
        mine
    }
}
impl Default for MineCell {
    fn default() -> Self {
        Self {
            kind: CellKind::Soil,
            key: String::new(),
            hp: 1,
            revealed: false,
        }
    }
}
impl Default for OreStack {
    fn default() -> Self {
        Self {
            key: "coal".into(),
            amount: 0,
            price: 2,
        }
    }
}

impl Mine {
    pub fn normalize(&mut self) {
        self.depth = self.depth.clamp(1, MAX_DEPTH);
        self.stamina = self.stamina.min(MAX_STAMINA);
        self.run = self.run.max(1);
        self.pickaxe = self.pickaxe.clamp(1, 5);
        self.deepest = self.deepest.clamp(self.depth, MAX_DEPTH);
        self.helper.cart = self.helper.cart.min(3);
        self.helper.lamp = self.helper.lamp.min(3);
        self.helper.floor = if CHECKPOINTS.contains(&self.helper.floor) {
            self.helper.floor
        } else {
            1
        };
        self.helper.used_ms = self.helper.used_ms.clamp(0, 21_600_000);
        self.helper.remainder_ms = self.helper.remainder_ms.clamp(0, 3_600_000);
        self.helper.last_at_ms = self.helper.last_at_ms.max(0);
        self.helper.sequence = self.helper.sequence.min(1_000_000_000);
        self.helper.stock.truncate(ORES.len());
        for ore in &mut self.helper.stock {
            ore.amount = ore.amount.min(1_000_000);
            ore.price = ore.price.clamp(1, 1_000_000);
        }
        self.digs = self.digs.min(1_000_000_000_000);
        self.cells.truncate(GRID_CELLS);
        self.stand = self.stand.min(GRID_CELLS - 1);
        if self.cells.len() != GRID_CELLS {
            self.generate_floor();
        }
        for cell in &mut self.cells {
            cell.hp = if cell.revealed {
                0
            } else {
                cell.hp.clamp(1, 4)
            };
            if cell.key.len() > 32 {
                cell.key.clear();
            }
        }
        self.ores.truncate(32);
        self.fossils.truncate(32);
        for ore in &mut self.ores {
            ore.amount = ore.amount.min(1_000_000);
            ore.price = ore.price.clamp(1, 1_000_000);
        }
    }
    pub fn summary(&self, now_ms: i64) -> String {
        let stamina = self.stamina_at(now_ms);
        format!("{} 层 · 体力 {}", self.depth, stamina)
    }
    pub fn stamina_at(&self, now_ms: i64) -> u16 {
        if self.stamina >= MAX_STAMINA || self.stamina_at_ms <= 0 || now_ms <= self.stamina_at_ms {
            return self.stamina.min(MAX_STAMINA);
        }
        (self.stamina as i64 + (now_ms - self.stamina_at_ms) / STAMINA_REGEN_MS)
            .clamp(0, MAX_STAMINA as i64) as u16
    }
    pub fn settle_stamina(&mut self, now_ms: i64) {
        let prior = self.stamina;
        self.stamina = self.stamina_at(now_ms);
        if self.stamina >= MAX_STAMINA {
            self.stamina_at_ms = 0;
        } else if self.stamina > prior {
            self.stamina_at_ms += (self.stamina - prior) as i64 * STAMINA_REGEN_MS;
        }
    }
    pub fn bag_value(&self) -> i64 {
        self.ores.iter().map(|o| o.amount as i64 * o.price).sum()
    }
    pub fn can_dig(&self, index: usize) -> bool {
        index < self.cells.len()
            && !self.cells[index].revealed
            && (index == 0 || self.neighbor_revealed(index))
    }
    pub fn remaining_hits(&self, index: usize) -> u8 {
        self.cells.get(index).map_or(0, |c| c.hp)
    }
    pub fn hits_needed(&self, index: usize) -> u8 {
        let Some(c) = self.cells.get(index) else {
            return 0;
        };
        let base: u8 = match c.kind {
            CellKind::Soil | CellKind::Ladder => 1,
            CellKind::Rock => 2,
            CellKind::Hard => 4,
            CellKind::Ore | CellKind::Fossil | CellKind::Chest => 3,
        };
        if self.pickaxe >= 5 {
            1
        } else if c.kind == CellKind::Hard {
            base.saturating_sub(if self.pickaxe >= 4 {
                2
            } else if self.pickaxe >= 3 {
                1
            } else {
                0
            })
        } else {
            base.saturating_sub(
                if self.pickaxe >= 2
                    && matches!(
                        c.kind,
                        CellKind::Rock | CellKind::Ore | CellKind::Fossil | CellKind::Chest
                    )
                {
                    1
                } else {
                    0
                },
            )
        }
    }
    pub fn can_descend(&self) -> bool {
        self.depth < MAX_DEPTH
            && self.pickaxe >= pickaxe_for(self.depth + 1)
            && self
                .cells
                .iter()
                .any(|c| c.kind == CellKind::Ladder && c.revealed)
    }
    pub fn checkpoints(&self) -> Vec<u8> {
        CHECKPOINTS
            .into_iter()
            .filter(|f| *f <= self.deepest && self.pickaxe >= pickaxe_for(*f))
            .collect()
    }
    pub fn set_helper_floor(&mut self, floor: u8) -> Result<(), String> {
        if !self.helper.hired || !self.helper_stops().contains(&floor) {
            return Err("矿工猪还不能到达这个深度".into());
        }
        self.helper.floor = floor;
        Ok(())
    }
    pub fn helper_stops(&self) -> Vec<u8> {
        CHECKPOINTS
            .into_iter()
            .enumerate()
            .filter_map(|(i, f)| {
                (f <= self.deepest
                    && self.pickaxe >= pickaxe_for(f)
                    && i <= self.helper.lamp as usize)
                    .then_some(f)
            })
            .collect()
    }
    pub fn settle_helper(&mut self, now_ms: i64) {
        if !self.helper.hired || now_ms <= 0 {
            return;
        }
        if self.helper.last_at_ms == 0 {
            self.helper.last_at_ms = now_ms;
            return;
        }
        if now_ms <= self.helper.last_at_ms {
            return;
        }
        let duration =
            (now_ms - self.helper.last_at_ms).min(6 * 60 * 60 * 1000 - self.helper.used_ms);
        let elapsed = duration + self.helper.remainder_ms;
        let speed = [1.0, 1.05, 1.10, 1.15][self.helper.cart.min(3) as usize];
        let rate = [8.0, 14.0, 18.0, 22.0, 26.0][self.pickaxe as usize - 1] * speed;
        let interval = (3_600_000.0 / rate) as i64;
        let count = elapsed / interval;
        for n in 0..count {
            let floor = self.helper.floor + ((self.helper.sequence + n as u64) % 5) as u8;
            let (key, price) = generation::helper_ore(
                floor.min(MAX_DEPTH),
                self.pickaxe,
                self.helper.sequence + n as u64,
            );
            self.add_helper_ore(key, price);
        }
        self.helper.sequence += count as u64;
        self.helper.used_ms += duration;
        self.helper.remainder_ms = elapsed - count * interval;
        self.helper.last_at_ms = now_ms;
    }
    pub fn collect_helper(&mut self) -> u32 {
        let mut count = 0u32;
        for ore in &self.helper.stock {
            count = count.saturating_add(ore.amount)
        }
        for ore in std::mem::take(&mut self.helper.stock) {
            self.add_ore_amount(&ore.key, ore.price, ore.amount)
        }
        self.helper.used_ms = 0;
        count
    }
    pub fn helper_value(&self) -> i64 {
        self.helper
            .stock
            .iter()
            .map(|ore| i64::from(ore.amount) * ore.price)
            .sum()
    }
    /// Return the proceeds for the caller to credit, leaving bag contents untouched.
    pub fn collect_and_sell_helper(&mut self) -> i64 {
        let value = self.helper_value();
        if !self.helper.stock.is_empty() {
            self.helper.stock.clear();
            self.helper.used_ms = 0;
        }
        value
    }
    pub fn buy_bomb(&mut self, wallet: &mut i64) -> Result<(), String> {
        if self.bombs >= BOMB_CAP {
            return Err("炸弹已满".into());
        }
        if *wallet < BOMB_PRICE {
            return Err(format!("需要 {BOMB_PRICE} 金币"));
        }
        *wallet -= BOMB_PRICE;
        self.bombs += 1;
        Ok(())
    }
    pub fn upgrade_cost(&self, kind: &str) -> Option<i64> {
        match kind {
            "pickaxe" => [0, 1500, 4000, 10000, 25000]
                .get(self.pickaxe as usize)
                .copied(),
            "helper-hire" => (!self.helper.hired).then_some(3000),
            "helper-cart" if self.helper.hired => {
                [1000, 3000, 9000].get(self.helper.cart as usize).copied()
            }
            "helper-lamp" if self.helper.hired => {
                [1500, 4000, 10000].get(self.helper.lamp as usize).copied()
            }
            _ => None,
        }
    }
    pub fn descend(&mut self) -> Result<(), String> {
        if !self
            .cells
            .iter()
            .any(|c| c.kind == CellKind::Ladder && c.revealed)
        {
            return Err("先找到梯子".into());
        }
        if self.depth >= MAX_DEPTH {
            return Err("已经到达最深处".into());
        }
        if self.pickaxe < pickaxe_for(self.depth + 1) {
            return Err(format!("下一层需要 {} 级镐", pickaxe_for(self.depth + 1)));
        }
        self.depth += 1;
        self.deepest = self.deepest.max(self.depth);
        self.generate_floor();
        self.last_event = format!("深入第 {} 层", self.depth);
        Ok(())
    }
    pub fn new_run(&mut self, floor: u8) -> Result<(), String> {
        if !CHECKPOINTS.contains(&floor)
            || floor > self.deepest
            || self.pickaxe < pickaxe_for(floor)
        {
            return Err("尚未解锁这个矿洞入口".into());
        }
        self.run = self.run.wrapping_add(1).max(1);
        self.depth = floor;
        self.generate_floor();
        self.last_event = "新的一趟探险开始了".into();
        self.combo_count = 0;
        Ok(())
    }
    pub fn sell(&mut self, key: Option<&str>) -> i64 {
        let mut value = 0;
        self.ores.retain_mut(|o| {
            if key.is_none() || key == Some(o.key.as_str()) {
                value += o.amount as i64 * o.price;
                o.amount = 0;
            }
            o.amount > 0
        });
        value
    }
    /// Sell duplicates while retaining one specimen of each fossil for the catalog.
    pub fn sell_excess_fossils(&mut self) -> i64 {
        let mut value = 0i64;
        for fossil in &mut self.fossils {
            let excess = fossil.amount.saturating_sub(1);
            value = value.saturating_add(
                i64::from(excess).saturating_mul(generation::fossil_price(&fossil.key)),
            );
            fossil.amount -= excess;
        }
        value
    }
    pub fn upgrade(&mut self, kind: &str, wallet: &mut i64) -> Result<String, String> {
        let price = self
            .upgrade_cost(kind)
            .ok_or_else(|| "已经升到最高级或升级项无效".to_string())?;
        if *wallet < price {
            return Err(format!("需要 {price} 金币"));
        }
        *wallet -= price;
        let (label, level) = match kind {
            "pickaxe" => {
                let prior: Vec<_> = (0..self.cells.len()).map(|i| self.hits_needed(i)).collect();
                self.pickaxe += 1;
                for (i, old) in prior.into_iter().enumerate() {
                    if !self.cells[i].revealed {
                        let hits = old.saturating_sub(self.cells[i].hp);
                        self.cells[i].hp = self.hits_needed(i).saturating_sub(hits).max(1);
                    }
                }
                ("镐子", self.pickaxe)
            }
            "helper-hire" => {
                self.helper.hired = true;
                self.helper.last_at_ms = 0;
                ("矿工猪", 1)
            }
            "helper-cart" => {
                self.helper.cart += 1;
                ("矿车", self.helper.cart)
            }
            "helper-lamp" => {
                self.helper.lamp += 1;
                ("头灯", self.helper.lamp)
            }
            _ => return Err("未知升级".into()),
        };
        Ok(format!("{label}升级到 Lv.{level}"))
    }
    fn add_ore(&mut self, key: &str, price: i64) {
        self.add_ore_amount(key, price, 1)
    }
    fn add_ore_amount(&mut self, key: &str, price: i64, amount: u32) {
        if let Some(o) = self.ores.iter_mut().find(|o| o.key == key) {
            o.amount = o.amount.saturating_add(amount)
        } else {
            self.ores.push(OreStack {
                key: key.into(),
                amount,
                price,
            })
        }
    }
    fn add_fossil(&mut self, key: &str) {
        if let Some(v) = self.fossils.iter_mut().find(|v| v.key == key) {
            v.amount = v.amount.saturating_add(1)
        } else {
            self.fossils.push(FossilStack {
                key: key.into(),
                amount: 1,
            })
        }
    }
    fn add_helper_ore(&mut self, key: &str, price: i64) {
        if let Some(v) = self.helper.stock.iter_mut().find(|v| v.key == key) {
            v.amount = v.amount.saturating_add(1)
        } else {
            self.helper.stock.push(OreStack {
                key: key.into(),
                amount: 1,
                price,
            })
        }
    }
    fn neighbor_revealed(&self, index: usize) -> bool {
        let x = index % 6;
        let y = index / 6;
        let mut neighbors = Vec::with_capacity(4);
        if x > 0 {
            neighbors.push(index - 1)
        }
        if x < 5 {
            neighbors.push(index + 1)
        }
        if y > 0 {
            neighbors.push(index - 6)
        }
        if y < 7 {
            neighbors.push(index + 6)
        }
        neighbors
            .into_iter()
            .any(|i| self.cells.get(i).is_some_and(|c| c.revealed))
    }
}
const ORES: [(&str, u8, i64); 10] = [
    ("coal", 1, 8),
    ("copper", 1, 15),
    ("iron", 2, 20),
    ("silver", 5, 35),
    ("gold", 7, 80),
    ("gem", 9, 200),
    ("jade", 11, 260),
    ("ruby", 13, 360),
    ("sapphire", 15, 450),
    ("star", 19, 1200),
];
pub const FOSSILS: [(&str, u8); 12] = [
    ("bone", 1),
    ("ammonite", 1),
    ("dinosaur", 1),
    ("trex", 1),
    ("feather", 1),
    ("fish", 1),
    ("trilobite", 8),
    ("amber", 10),
    ("sabertooth", 12),
    ("mammoth", 14),
    ("footprint", 17),
    ("leaf", 20),
];
pub fn ore_label(key: &str) -> &'static str {
    match key {
        "coal" => "煤",
        "copper" => "铜",
        "iron" => "铁",
        "silver" => "银",
        "gold" => "金",
        "gem" => "宝石",
        "jade" => "翡翠",
        "ruby" => "红宝石",
        "sapphire" => "蓝宝石",
        "star" => "星辰石",
        _ => "矿石",
    }
}
pub fn fossil_label(key: &str) -> &'static str {
    match key {
        "bone" => "骨头",
        "ammonite" => "菊石",
        "dinosaur" => "恐龙骨",
        "trex" => "霸王龙牙",
        "feather" => "羽毛化石",
        "fish" => "鱼化石",
        "trilobite" => "三叶虫",
        "amber" => "琥珀",
        "sabertooth" => "剑齿虎牙",
        "mammoth" => "猛犸象牙",
        "footprint" => "鸟脚印化石",
        "leaf" => "古树叶",
        _ => "化石",
    }
}
pub fn fossil_unit_price(key: &str) -> i64 {
    generation::fossil_price(key)
}
fn ore_by_key(key: &str) -> Option<(&'static str, i64)> {
    ORES.iter()
        .find(|(k, _, _)| *k == key)
        .map(|(k, _, p)| (*k, *p))
}
pub fn pickaxe_for(floor: u8) -> u8 {
    if floor >= 16 {
        4
    } else if floor >= 11 {
        3
    } else if floor >= 6 {
        2
    } else {
        1
    }
}
#[cfg(test)]
mod tests;
