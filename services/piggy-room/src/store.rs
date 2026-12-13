//! Durable room state: atomic JSON snapshots plus corrupt-file quarantine.
//!
//! Only credential hashes are persisted. Writes go to a
//! mode-0600 temp file in the same directory, fsync, rename, then fsync the
//! directory, so a crash leaves either the old or the new snapshot.

use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

use crate::room_code;
use crate::token;

/// Stable file format marker.
pub const STATE_FORMAT: &str = "piggy-room-state";
/// Current persisted schema. Bump when the shape changes.
pub const STATE_SCHEMA_VERSION: u32 = 1;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredState {
    pub format: String,
    pub schema_version: u32,
    pub saved_at_ms: i64,
    pub service_version: String,
    pub next_player: u64,
    pub rooms: Vec<StoredRoom>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredRoom {
    pub code: String,
    pub created_at_ms: i64,
    pub seq: u64,
    pub host: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_players: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password_hash: Option<token::PasswordHash>,
    pub players: Vec<StoredPlayer>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredPlayer {
    pub player_id: String,
    pub name: String,
    pub seat: u8,
    pub role: String,
    pub joined_at_ms: i64,
    pub token_hash: String,
    #[serde(default)]
    pub disconnected_at_ms: Option<i64>,
    #[serde(default)]
    pub pig: Option<crate::protocol::PigPose>,
}

impl StoredState {
    pub fn new(
        now_ms: i64,
        service_version: &str,
        next_player: u64,
        rooms: Vec<StoredRoom>,
    ) -> Self {
        Self {
            format: STATE_FORMAT.to_string(),
            schema_version: STATE_SCHEMA_VERSION,
            saved_at_ms: now_ms,
            service_version: service_version.to_string(),
            next_player,
            rooms,
        }
    }
}

/// Result of loading a state file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadResult {
    /// No file existed yet.
    Missing,
    /// Parsed and validated.
    Loaded(Box<StoredState>),
    /// Unusable file; it was renamed to `backup` and the service may start empty.
    Corrupt { backup: PathBuf, reason: String },
}

#[derive(Debug, Clone)]
pub struct Store {
    path: PathBuf,
}

impl Store {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load(&self, now_ms: i64) -> io::Result<LoadResult> {
        let bytes = match fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(LoadResult::Missing),
            Err(err) => return Err(err),
        };
        let state: StoredState = match serde_json::from_slice(&bytes) {
            Ok(state) => state,
            Err(err) => {
                return self.quarantine(now_ms, format!("invalid json: {err}"));
            }
        };
        if let Err(reason) = validate(&state) {
            return self.quarantine(now_ms, reason);
        }
        Ok(LoadResult::Loaded(Box::new(state)))
    }

    fn quarantine(&self, now_ms: i64, reason: String) -> io::Result<LoadResult> {
        let backup = self.unique_backup_path(now_ms);
        fs::rename(&self.path, &backup)?;
        #[cfg(unix)]
        sync_parent(&backup)?;
        Ok(LoadResult::Corrupt { backup, reason })
    }

    fn unique_backup_path(&self, now_ms: i64) -> PathBuf {
        let file_name = self
            .path
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| "state.json".to_string());
        for attempt in 0..1000 {
            let suffix = if attempt == 0 {
                format!(".corrupt-{now_ms}")
            } else {
                format!(".corrupt-{now_ms}-{attempt}")
            };
            let candidate = self.path.with_file_name(format!("{file_name}{suffix}"));
            if !candidate.exists() {
                return candidate;
            }
        }
        self.path.with_file_name(format!(
            "{file_name}.corrupt-{now_ms}-{pid}",
            pid = std::process::id()
        ))
    }

    /// Atomically replace the state file. Parent directories are created.
    pub fn save(&self, state: &StoredState) -> io::Result<()> {
        save_json_atomic(&self.path, state)
    }
}

/// Atomic JSON write used by room state, admin policy and any small sidecar.
///
/// Same-directory temp file (0600) -> fsync -> rename -> parent fsync. The
/// caller gets an error instead of a half-written file.
pub fn save_json_atomic<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)?;
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "state.json".to_string());
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let temp = parent.join(format!(".{file_name}.tmp-{}-{counter}", std::process::id()));

    let payload = serde_json::to_vec_pretty(value)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    let result = (|| {
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&temp)?;
        file.write_all(&payload)?;
        file.write_all(b"\n")?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, path)?;
        #[cfg(unix)]
        sync_parent(path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

#[cfg(unix)]
fn sync_parent(path: &Path) -> io::Result<()> {
    let Some(parent) = path.parent() else {
        return Ok(());
    };
    let parent = if parent.as_os_str().is_empty() {
        Path::new(".")
    } else {
        parent
    };
    fs::File::open(parent)?.sync_all()
}

/// Structural checks that must hold before a file is trusted.
pub fn validate(state: &StoredState) -> Result<(), String> {
    if state.format != STATE_FORMAT {
        return Err(format!("unexpected format {:?}", state.format));
    }
    if state.schema_version != STATE_SCHEMA_VERSION {
        return Err(format!(
            "unsupported schema_version {}",
            state.schema_version
        ));
    }
    if state.next_player == 0 && !state.rooms.is_empty() {
        return Err("next_player is zero but rooms exist".to_string());
    }

    let mut codes = HashSet::new();
    let mut token_hashes = HashSet::new();
    for room in &state.rooms {
        if room_code::normalize(&room.code).as_deref() != Some(room.code.as_str()) {
            return Err(format!("invalid room code {:?}", room.code));
        }
        if !codes.insert(room.code.clone()) {
            return Err(format!("duplicate room code {}", room.code));
        }
        if room.seq == 0 {
            return Err(format!("room {} has seq 0", room.code));
        }
        if room.players.is_empty() {
            return Err(format!("room {} has no players", room.code));
        }
        if let Some(max) = room.max_players
            && (!(1..=8).contains(&max) || room.players.iter().any(|p| p.seat >= max))
        {
            return Err(format!("room {} has invalid capacity", room.code));
        }
        if room
            .password_hash
            .as_ref()
            .is_some_and(|hash| !hash.valid())
        {
            return Err(format!("room {} has invalid password hash", room.code));
        }
        let mut seats = HashSet::new();
        let mut host_players = 0;
        for player in &room.players {
            if player.player_id.is_empty() || player.player_id.len() > 32 {
                return Err(format!("room {} has invalid player id", room.code));
            }
            if player.name.is_empty() || player.name.chars().count() > 24 {
                return Err(format!("room {} has invalid player name", room.code));
            }
            if player.seat >= 8 {
                return Err(format!(
                    "room {} has invalid seat {}",
                    room.code, player.seat
                ));
            }
            if !seats.insert(player.seat) {
                return Err(format!(
                    "room {} has duplicate seat {}",
                    room.code, player.seat
                ));
            }
            if !token::is_well_formed(&player.token_hash) {
                return Err(format!("room {} has invalid token hash", room.code));
            }
            if !token_hashes.insert(player.token_hash.clone()) {
                return Err(format!("duplicate token hash in room {}", room.code));
            }
            match player.role.as_str() {
                "host" if player.player_id == room.host => host_players += 1,
                "guest" if player.player_id != room.host => {}
                other => {
                    return Err(format!(
                        "room {} has invalid role {:?} for {}",
                        room.code, other, player.player_id
                    ));
                }
            }
        }
        if host_players != 1 {
            return Err(format!("room {} does not have exactly one host", room.code));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn test_dir(name: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-tmp/m3.2")
            .join(format!("{name}-{}-{unique}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn sample_state() -> StoredState {
        StoredState::new(
            1_765_000_000_000,
            "test",
            2,
            vec![StoredRoom {
                code: "ABC234".to_string(),
                created_at_ms: 1_765_000_000_000,
                seq: 2,
                host: "00000001".to_string(),
                max_players: None,
                password_hash: None,
                players: vec![
                    StoredPlayer {
                        player_id: "00000001".to_string(),
                        name: "甲".to_string(),
                        seat: 0,
                        role: "host".to_string(),
                        joined_at_ms: 1_765_000_000_000,
                        token_hash: token::hash("a".repeat(64).as_str()),
                        disconnected_at_ms: None,
                        pig: None,
                    },
                    StoredPlayer {
                        player_id: "00000002".to_string(),
                        name: "乙".to_string(),
                        seat: 1,
                        role: "guest".to_string(),
                        joined_at_ms: 1_765_000_000_001,
                        token_hash: token::hash("b".repeat(64).as_str()),
                        disconnected_at_ms: Some(1_765_000_000_002),
                        pig: None,
                    },
                ],
            }],
        )
    }

    #[test]
    fn missing_file_is_not_an_error() {
        let dir = test_dir("missing");
        let store = Store::new(dir.join("state.json"));
        assert_eq!(store.load(0).unwrap(), LoadResult::Missing);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn save_load_roundtrip_is_atomic_and_private() {
        let dir = test_dir("roundtrip");
        let store = Store::new(dir.join("state.json"));
        let state = sample_state();
        store.save(&state).unwrap();

        let loaded = match store.load(1).unwrap() {
            LoadResult::Loaded(state) => *state,
            other => panic!("unexpected {other:?}"),
        };
        assert_eq!(loaded, state);

        let entries: Vec<String> = fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        assert_eq!(entries, vec!["state.json"], "no temp file may remain");

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(store.path()).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn invalid_json_is_quarantined() {
        let dir = test_dir("invalid-json");
        let path = dir.join("state.json");
        fs::write(&path, b"{not json").unwrap();
        let store = Store::new(&path);

        let result = store.load(1_765_000_000_000).unwrap();
        let backup = match result {
            LoadResult::Corrupt { backup, reason } => {
                assert!(reason.contains("invalid json"), "{reason}");
                backup
            }
            other => panic!("unexpected {other:?}"),
        };
        assert!(!path.exists());
        assert_eq!(fs::read(&backup).unwrap(), b"{not json");
        assert!(
            backup
                .file_name()
                .unwrap()
                .to_string_lossy()
                .contains(".corrupt-")
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn unsupported_schema_is_quarantined() {
        let dir = test_dir("schema");
        let path = dir.join("state.json");
        let mut state = sample_state();
        state.schema_version = 99;
        fs::write(&path, serde_json::to_vec_pretty(&state).unwrap()).unwrap();
        let store = Store::new(&path);
        let backup = match store.load(1).unwrap() {
            LoadResult::Corrupt { backup, reason } => {
                assert!(reason.contains("schema_version"), "{reason}");
                backup
            }
            other => panic!("unexpected {other:?}"),
        };
        assert!(backup.exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn structural_errors_are_quarantined() {
        let dir = test_dir("structure");
        let path = dir.join("state.json");
        let mut state = sample_state();
        state.rooms[0].host = "missing".to_string();
        fs::write(&path, serde_json::to_vec_pretty(&state).unwrap()).unwrap();
        let store = Store::new(&path);
        let reason = match store.load(1).unwrap() {
            LoadResult::Corrupt { reason, .. } => reason,
            other => panic!("unexpected {other:?}"),
        };
        assert!(reason.contains("host"), "{reason}");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn empty_file_is_quarantined() {
        let dir = test_dir("empty");
        let path = dir.join("state.json");
        fs::write(&path, b"").unwrap();
        let store = Store::new(&path);
        assert!(matches!(store.load(1).unwrap(), LoadResult::Corrupt { .. }));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn save_reports_io_errors_without_leaving_temp_files() {
        let dir = test_dir("io-error");
        let blocker = dir.join("blocker");
        fs::write(&blocker, b"not a directory").unwrap();
        let store = Store::new(blocker.join("state.json"));
        assert!(store.save(&sample_state()).is_err());
        let leftovers: Vec<String> = fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        assert_eq!(leftovers, vec!["blocker"]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn duplicate_backup_names_get_a_suffix() {
        let dir = test_dir("backup-suffix");
        let path = dir.join("state.json");
        fs::write(&path, b"bad one").unwrap();
        let store = Store::new(&path);
        let first = match store.load(42).unwrap() {
            LoadResult::Corrupt { backup, .. } => backup,
            other => panic!("unexpected {other:?}"),
        };
        fs::write(&path, b"bad two").unwrap();
        let second = match store.load(42).unwrap() {
            LoadResult::Corrupt { backup, .. } => backup,
            other => panic!("unexpected {other:?}"),
        };
        assert_ne!(first, second);
        assert!(
            second
                .file_name()
                .unwrap()
                .to_string_lossy()
                .ends_with("-1")
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
