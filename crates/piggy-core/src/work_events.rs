//! piggy-work-events v1. The desktop is the only writer. A batch commits
//! its receipts and cumulative work progress together before acknowledging.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub const WORK_EVENT_VERSION: u8 = 1;
pub const WORK_EVENT_TYPES: [&str; 5] = ["message", "turn", "tool", "toolError", "agentError"];
pub const WORK_EVENT_WINDOW_MS: i64 = 7 * 24 * 60 * 60 * 1000;
pub const WORK_EVENT_FUTURE_SKEW_MS: i64 = 5 * 60 * 1000;
pub const WORK_EVENT_BATCH_LIMIT: usize = 256;
pub const WORK_RECEIPT_LIMIT: usize = 100_000;
pub const WORK_RECEIPT_MAX_BYTES: usize = 32 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkError(pub u16, pub &'static str);

const INVALID: WorkError = WorkError(400, "invalid work event");
const FULL: WorkError = WorkError(429, "work receipt capacity reached");

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkEvent {
    version: u8,
    source: String,
    id: String,
    #[serde(rename = "type")]
    kind: String,
    at: i64,
}

fn valid_key(source: &str, id: &str) -> bool {
    source.len() <= 64
        && source
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_lowercase)
        && source
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b".-".contains(&b))
        && (1..=160).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.:/-".contains(&b))
}

impl WorkEvent {
    pub fn parse(value: &Value, now: i64) -> Result<Self, WorkError> {
        // serde structs also accept positional arrays. The wire format does not.
        if !value.is_object() {
            return Err(INVALID);
        }
        let event = Self::deserialize(value).map_err(|_| INVALID)?;
        if event.version != WORK_EVENT_VERSION
            || !valid_key(&event.source, &event.id)
            || !WORK_EVENT_TYPES.contains(&event.kind.as_str())
            || !(0..=9_007_199_254_740_991).contains(&event.at)
        {
            return Err(INVALID);
        }
        if event.at < now.saturating_sub(WORK_EVENT_WINDOW_MS)
            || event.at > now.saturating_add(WORK_EVENT_FUTURE_SKEW_MS)
        {
            return Err(WorkError(422, "work event outside receipt window"));
        }
        Ok(event)
    }
}

pub fn batch_events(value: &Value) -> Result<&[Value], WorkError> {
    let invalid = WorkError(400, "invalid work event batch");
    let object = value.as_object().ok_or(invalid)?;
    let events = value["events"].as_array().ok_or(invalid)?;
    if object.len() != 2
        || value["version"] != WORK_EVENT_VERSION
        || !(1..=WORK_EVENT_BATCH_LIMIT).contains(&events.len())
    {
        return Err(invalid);
    }
    Ok(events)
}

/// Write within the destination directory so rename is atomic even on
/// profiles mounted on a different filesystem. Never follow a temporary link.
pub fn write_private(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let mut random = [0; 8];
    getrandom::getrandom(&mut random).map_err(|_| io::Error::other("no entropy"))?;
    let tmp = parent.join(format!(".work-{:016x}.tmp", u64::from_le_bytes(random)));
    let mut options = OpenOptions::new();
    options.create_new(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&tmp)?;
    let result = (|| {
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)?;
        #[cfg(unix)]
        fs::File::open(parent)?.sync_all()?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

// Retain the original type alongside the timestamp to distinguish a retry
// from reusing an id for a different event (PR #155, HTTP 409).
type Index = HashMap<(String, String), (i64, String)>;
type Row<S> = (S, S, i64, S);

/// Persist points in the same transaction as the idempotency receipts. Old
/// ledgers start at zero so an upgrade never re-scores historical events.
#[derive(Clone, Default, Serialize, Deserialize)]
struct WorkGrowth {
    day: String,
    today: u16,
    earned: u64,
}

impl WorkGrowth {
    fn credit(&mut self, day: &str, accepted: &Index) {
        if day < self.day.as_str() || day.is_empty() {
            return;
        }
        if day != self.day {
            self.day = day.into();
            self.today = 0;
        }
        for (_, kind) in accepted.values() {
            let points = match kind.as_str() {
                "turn" => 3,
                "tool" => 1,
                _ => continue,
            };
            let granted = points.min(300u16.saturating_sub(self.today));
            self.today += granted;
            self.earned = self.earned.saturating_add(u64::from(granted));
        }
    }
}

#[derive(Serialize, Deserialize)]
struct FileData<S> {
    version: u8,
    total: u64,
    #[serde(default)]
    growth: WorkGrowth,
    receipts: Vec<Row<S>>,
}

pub struct Ledger {
    path: PathBuf,
    index: Index,
    total: u64,
    growth: WorkGrowth,
    earliest: i64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Accepted,
    Duplicate,
}

impl Ledger {
    pub fn open(path: PathBuf) -> io::Result<Self> {
        let mut ledger = Self {
            path,
            index: Index::new(),
            total: 0,
            growth: WorkGrowth::default(),
            earliest: i64::MAX,
        };
        let metadata = match ledger.path.symlink_metadata() {
            Ok(m) => m,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(ledger),
            Err(e) => return Err(e),
        };
        let invalid = io::ErrorKind::InvalidData;
        if !metadata.is_file() || metadata.len() > WORK_RECEIPT_MAX_BYTES as u64 {
            return Err(invalid.into());
        }
        let data: FileData<String> = serde_json::from_slice(&fs::read(&ledger.path)?)?;
        if data.growth.today > 300
            || data.growth.earned > data.total.saturating_mul(3)
            || data.version != WORK_EVENT_VERSION
            || data.receipts.len() > WORK_RECEIPT_LIMIT
            || data.total < data.receipts.len() as u64
        {
            return Err(invalid.into());
        }
        for (source, id, at, kind) in data.receipts {
            if !valid_key(&source, &id)
                || at < 0
                || !WORK_EVENT_TYPES.contains(&kind.as_str())
                || ledger.index.insert((source, id), (at, kind)).is_some()
            {
                return Err(invalid.into());
            }
            ledger.earliest = ledger.earliest.min(at);
        }
        ledger.total = data.total;
        ledger.growth = data.growth;
        Ok(ledger)
    }

    pub fn total(&self) -> u64 {
        self.total
    }

    /// Stage only new keys. One fsync/rename per changed batch, none for a
    /// replay. On a failed write no staged key becomes a false duplicate.
    pub fn ingest(
        &mut self,
        events: &[Value],
        now: i64,
    ) -> io::Result<Vec<Result<Outcome, WorkError>>> {
        self.ingest_for_day(events, now, None)
    }

    pub fn earned_xp(&self) -> u64 {
        self.growth.earned
    }

    /// Pass the local game day only for a hatched, living resident.
    pub fn ingest_for_day(
        &mut self,
        events: &[Value],
        now: i64,
        day: Option<&str>,
    ) -> io::Result<Vec<Result<Outcome, WorkError>>> {
        let cutoff = now.saturating_sub(WORK_EVENT_WINDOW_MS);
        let pruned = self.earliest < cutoff;
        if pruned {
            self.index.retain(|_, (at, _)| *at >= cutoff);
            self.earliest = self.index.values().map(|v| v.0).min().unwrap_or(i64::MAX);
        }
        let mut staged = Index::new();
        let mut results = Vec::with_capacity(events.len());
        for raw in events {
            results.push(WorkEvent::parse(raw, now).and_then(|event| {
                let key = (event.source, event.id);
                if let Some((at, kind)) = self.index.get(&key).or_else(|| staged.get(&key)) {
                    if *at != event.at || *kind != event.kind {
                        return Err(WorkError(409, "work event id conflict"));
                    }
                    return Ok(Outcome::Duplicate);
                }
                if self.index.len() + staged.len() >= WORK_RECEIPT_LIMIT {
                    return Err(FULL);
                }
                staged.insert(key, (event.at, event.kind));
                Ok(Outcome::Accepted)
            }));
        }
        if staged.is_empty() && !pruned {
            return Ok(results);
        }
        let total = self.total.saturating_add(staged.len() as u64);
        let receipts = self
            .index
            .iter()
            .chain(&staged)
            .map(|((s, id), (at, kind))| (s, id, *at, kind))
            .collect();
        let mut growth = self.growth.clone();
        if let Some(day) = day {
            growth.credit(day, &staged);
        }
        let bytes = serde_json::to_vec(&FileData {
            growth: growth.clone(),
            version: WORK_EVENT_VERSION,
            total,
            receipts,
        })?;
        // The compact rows are bounded by the ASCII field limits. Keep a
        // separate byte guard in case the persisted schema grows.
        if bytes.len() > WORK_RECEIPT_MAX_BYTES {
            for (raw, result) in events.iter().zip(&mut results) {
                if let Ok(event) = WorkEvent::parse(raw, now)
                    && staged.contains_key(&(event.source, event.id))
                {
                    *result = Err(FULL);
                }
            }
            return Ok(results);
        }
        write_private(&self.path, &bytes)?;
        for (key, receipt) in staged {
            self.earliest = self.earliest.min(receipt.0);
            self.index.insert(key, receipt);
        }
        self.growth = growth;
        self.total = total;
        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn validation_is_strict_and_window_inclusive() {
        let now = 2 * WORK_EVENT_WINDOW_MS;
        let valid =
            json!({"version":1,"source":"a.b-9","type":"toolError","id":"A_2/1:.-","at":now});
        for (name, bad) in [
            ("version", json!(2)),
            ("extra", json!(false)),
            ("source", json!("1bot")),
            ("source", json!("a_b")),
            ("source", json!("A")),
            ("source", json!("a".repeat(65))),
            ("id", json!("中文")),
            ("id", json!("")),
            ("id", json!("x".repeat(161))),
            ("type", json!("error")),
            ("at", json!(-1)),
            ("at", json!(1.2)),
            ("at", json!("1")),
        ] {
            let mut raw = valid.clone();
            raw[name] = bad;
            assert_eq!(WorkEvent::parse(&raw, now).unwrap_err(), INVALID);
        }
        for key in valid.as_object().unwrap().keys() {
            let mut raw = valid.clone();
            raw.as_object_mut().unwrap().remove(key);
            assert_eq!(WorkEvent::parse(&raw, now).unwrap_err(), INVALID);
        }
        for at in [now - WORK_EVENT_WINDOW_MS, now + WORK_EVENT_FUTURE_SKEW_MS] {
            let mut raw = valid.clone();
            raw["at"] = json!(at);
            WorkEvent::parse(&raw, now).unwrap();
        }
        for at in [
            now - WORK_EVENT_WINDOW_MS - 1,
            now + WORK_EVENT_FUTURE_SKEW_MS + 1,
        ] {
            let mut raw = valid.clone();
            raw["at"] = json!(at);
            assert_eq!(WorkEvent::parse(&raw, now).unwrap_err().0, 422);
        }
    }

    #[test]
    fn work_growth_is_weighted_daily_and_atomic_with_receipts() {
        let dir = std::env::temp_dir().join(format!("piggy-work-xp-{}", std::process::id()));
        let path = dir.join("receipts.json");
        let event = |id: usize, kind: &str| json!({"version":1,"type":kind,"source":"dsh","id":id.to_string(),"at":1});
        let mut ledger = Ledger::open(path.clone()).unwrap();
        let first = [
            event(1, "turn"),
            event(2, "tool"),
            event(3, "message"),
            event(4, "agentError"),
            event(5, "toolError"),
        ];
        assert!(
            ledger
                .ingest_for_day(&first, 1, Some("2026-12-17"))
                .is_err()
        );
        assert_eq!(ledger.earned_xp(), 0);
        fs::create_dir(&dir).unwrap();
        ledger
            .ingest_for_day(&first, 1, Some("2026-12-17"))
            .unwrap();
        let mut ledger = Ledger::open(path.clone()).unwrap();
        ledger
            .ingest_for_day(&first, 1, Some("2026-12-17"))
            .unwrap();
        assert_eq!(ledger.earned_xp(), 4);
        let batch: Vec<_> = (6..110).map(|i| event(i, "turn")).collect();
        ledger
            .ingest_for_day(&batch, 1, Some("2026-12-17"))
            .unwrap();
        assert_eq!(ledger.earned_xp(), 300);
        ledger
            .ingest_for_day(&[event(110, "turn")], 1, None)
            .unwrap();
        ledger
            .ingest_for_day(&[event(111, "turn")], 1, Some("2026-12-18"))
            .unwrap();
        ledger
            .ingest_for_day(&[event(112, "turn")], 1, Some("2026-12-17"))
            .unwrap();
        assert_eq!(Ledger::open(path.clone()).unwrap().earned_xp(), 303);
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn failed_commit_retry_restart_and_expiry() {
        let dir = std::env::temp_dir().join(format!("work-ledger-{}", std::process::id()));
        let path = dir.join("receipts.json");
        let mut ledger = Ledger::open(path.clone()).unwrap();
        let mut event = json!({"version":1,"type":"tool","source":"dsh","id":"one","at":1});
        assert!(ledger.ingest(std::slice::from_ref(&event), 1).is_err());
        assert_eq!(ledger.total(), 0);
        fs::create_dir(&dir).unwrap();
        assert_eq!(
            ledger.ingest(&[event.clone(), event.clone()], 1).unwrap(),
            [Ok(Outcome::Accepted), Ok(Outcome::Duplicate)]
        );
        let mut ledger = Ledger::open(path.clone()).unwrap();
        assert_eq!(
            ledger.ingest(std::slice::from_ref(&event), 1).unwrap(),
            [Ok(Outcome::Duplicate)]
        );
        event["at"] = json!(2 + WORK_EVENT_WINDOW_MS);
        assert_eq!(
            ledger.ingest(std::slice::from_ref(&event), 2).unwrap()[0]
                .as_ref()
                .unwrap_err()
                .0,
            422
        );
        assert_eq!(
            ledger.ingest(&[event], 2 + WORK_EVENT_WINDOW_MS).unwrap(),
            [Ok(Outcome::Accepted)]
        );
        assert_eq!(Ledger::open(path.clone()).unwrap().total(), 2);
        fs::write(&path, b"corrupt").unwrap();
        assert!(Ledger::open(path).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
