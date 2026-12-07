//! Ban and whitelist policy, persisted beside the room state.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::audit::{AuditEntry, AuditLog};
use crate::protocol::ErrorCode;
use crate::room_code;
use crate::store::save_json_atomic;

pub const POLICY_FORMAT: &str = "piggy-room-admin";
pub const POLICY_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BanScope {
    Global,
    Room { code: String },
}

impl BanScope {
    pub fn label(&self) -> String {
        match self {
            BanScope::Global => "global".to_string(),
            BanScope::Room { code } => format!("room:{code}"),
        }
    }

    fn applies_to(&self, room: &str) -> bool {
        match self {
            BanScope::Global => true,
            BanScope::Room { code } => code == room,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BanEntry {
    pub id: String,
    pub scope: BanScope,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub player_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ip: Option<String>,
    pub created_at_ms: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at_ms: Option<i64>,
    pub actor: String,
}

impl BanEntry {
    pub fn active(&self, now_ms: i64) -> bool {
        self.expires_at_ms.is_none_or(|expires| expires > now_ms)
    }

    fn matches(&self, player_id: Option<&str>, name: Option<&str>, ip: Option<&str>) -> bool {
        self.player_id
            .as_deref()
            .is_some_and(|value| player_id == Some(value))
            || self
                .name
                .as_deref()
                .is_some_and(|value| name.is_some_and(|name| value.eq_ignore_ascii_case(name)))
            || self.ip.as_deref().is_some_and(|value| ip == Some(value))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WhitelistEntry {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub player_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ip: Option<String>,
    pub created_at_ms: i64,
    pub actor: String,
}

impl WhitelistEntry {
    fn matches(&self, player_id: Option<&str>, name: Option<&str>, ip: Option<&str>) -> bool {
        self.player_id
            .as_deref()
            .is_some_and(|value| player_id == Some(value))
            || self
                .name
                .as_deref()
                .is_some_and(|value| name.is_some_and(|name| value.eq_ignore_ascii_case(name)))
            || self.ip.as_deref().is_some_and(|value| ip == Some(value))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyData {
    pub format: String,
    pub schema_version: u32,
    pub updated_at_ms: i64,
    pub bans: Vec<BanEntry>,
    pub whitelist_enabled: bool,
    pub whitelist: Vec<WhitelistEntry>,
}

impl Default for PolicyData {
    fn default() -> Self {
        Self {
            format: POLICY_FORMAT.to_string(),
            schema_version: POLICY_SCHEMA_VERSION,
            updated_at_ms: 0,
            bans: Vec::new(),
            whitelist_enabled: false,
            whitelist: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyLoadReport {
    pub status: String,
    pub path: Option<String>,
    pub backup: Option<String>,
    pub reason: Option<String>,
    pub bans: usize,
    pub whitelist_enabled: bool,
    pub whitelist: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdminError {
    pub code: &'static str,
    pub detail: Option<String>,
}

impl AdminError {
    pub fn new(code: &'static str) -> Self {
        Self { code, detail: None }
    }

    pub fn with_detail(code: &'static str, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: Some(detail.into()),
        }
    }

    pub fn to_json(&self) -> Value {
        json!({
            "ok": false,
            "error": self.code,
            "detail": self.detail,
        })
    }
}

#[derive(Debug, Clone, Default)]
pub struct TargetIds {
    pub player_id: Option<String>,
    pub name: Option<String>,
    pub ip: Option<String>,
}

#[derive(Debug, Clone)]
pub struct BanRequest {
    pub scope: BanScope,
    pub target: TargetIds,
    pub duration_ms: Option<i64>,
}

pub struct Policy {
    path: Option<PathBuf>,
    data: Mutex<PolicyData>,
}

impl std::fmt::Debug for Policy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Policy")
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}

impl Policy {
    pub fn in_memory() -> Arc<Self> {
        Arc::new(Self {
            path: None,
            data: Mutex::new(PolicyData::default()),
        })
    }

    pub fn open(path: Option<PathBuf>, now_ms: i64) -> io::Result<(Arc<Self>, PolicyLoadReport)> {
        let Some(path) = path else {
            return Ok((
                Self::in_memory(),
                PolicyLoadReport {
                    status: "disabled".to_string(),
                    path: None,
                    backup: None,
                    reason: None,
                    bans: 0,
                    whitelist_enabled: false,
                    whitelist: 0,
                },
            ));
        };
        let mut report = PolicyLoadReport {
            status: "fresh".to_string(),
            path: Some(path.display().to_string()),
            backup: None,
            reason: None,
            bans: 0,
            whitelist_enabled: false,
            whitelist: 0,
        };
        let data = match fs::read(&path) {
            Ok(bytes) => match serde_json::from_slice::<PolicyData>(&bytes) {
                Ok(data) => match validate(&data) {
                    Ok(()) => data,
                    Err(reason) => {
                        let backup = quarantine(&path, now_ms)?;
                        report.status = "recovered_corrupt".to_string();
                        report.backup = Some(backup.display().to_string());
                        report.reason = Some(reason);
                        PolicyData::default()
                    }
                },
                Err(err) => {
                    let backup = quarantine(&path, now_ms)?;
                    report.status = "recovered_corrupt".to_string();
                    report.backup = Some(backup.display().to_string());
                    report.reason = Some(format!("invalid json: {err}"));
                    PolicyData::default()
                }
            },
            Err(err) if err.kind() == io::ErrorKind::NotFound => PolicyData::default(),
            Err(err) => return Err(err),
        };
        let policy = Arc::new(Self {
            path: Some(path),
            data: Mutex::new(data),
        });
        policy.ensure_writable(now_ms)?;
        let snapshot = policy.lock();
        report.bans = snapshot.bans.len();
        report.whitelist_enabled = snapshot.whitelist_enabled;
        report.whitelist = snapshot.whitelist.len();
        drop(snapshot);
        Ok((policy, report))
    }

    fn lock(&self) -> MutexGuard<'_, PolicyData> {
        self.data.lock().unwrap_or_else(|err| err.into_inner())
    }

    fn ensure_writable(&self, now_ms: i64) -> io::Result<()> {
        if let Some(path) = &self.path {
            let mut data = self.lock().clone();
            data.updated_at_ms = now_ms;
            save_json_atomic(path, &data)?;
            *self.lock() = data;
        }
        Ok(())
    }

    pub fn snapshot(&self) -> PolicyData {
        self.lock().clone()
    }

    pub fn bans(&self) -> Vec<BanEntry> {
        self.lock().bans.clone()
    }

    pub fn whitelist(&self) -> (bool, Vec<WhitelistEntry>) {
        let data = self.lock();
        (data.whitelist_enabled, data.whitelist.clone())
    }

    pub fn active_ban(
        &self,
        room: &str,
        player_id: Option<&str>,
        name: Option<&str>,
        ip: Option<&str>,
        now_ms: i64,
    ) -> Option<BanEntry> {
        self.lock()
            .bans
            .iter()
            .find(|ban| {
                ban.active(now_ms) && ban.scope.applies_to(room) && ban.matches(player_id, name, ip)
            })
            .cloned()
    }

    pub fn global_ban(
        &self,
        name: Option<&str>,
        ip: Option<&str>,
        now_ms: i64,
    ) -> Option<BanEntry> {
        self.lock()
            .bans
            .iter()
            .find(|ban| {
                ban.active(now_ms)
                    && matches!(ban.scope, BanScope::Global)
                    && ban.matches(None, name, ip)
            })
            .cloned()
    }

    /// Enforcement order: active ban first, then whitelist.
    pub fn check_join(
        &self,
        room: &str,
        player_id: Option<&str>,
        name: Option<&str>,
        ip: Option<&str>,
        now_ms: i64,
    ) -> Result<(), ErrorCode> {
        if self.active_ban(room, player_id, name, ip, now_ms).is_some() {
            return Err(ErrorCode::Banned);
        }
        let data = self.lock();
        if data.whitelist_enabled
            && !data
                .whitelist
                .iter()
                .any(|entry| entry.matches(player_id, name, ip))
        {
            return Err(ErrorCode::WhitelistDenied);
        }
        Ok(())
    }

    pub fn check_create(
        &self,
        name: Option<&str>,
        ip: Option<&str>,
        now_ms: i64,
    ) -> Result<(), ErrorCode> {
        if self.global_ban(name, ip, now_ms).is_some() {
            return Err(ErrorCode::Banned);
        }
        Ok(())
    }

    pub fn ban(
        &self,
        request: BanRequest,
        actor: &str,
        audit: &AuditLog,
        now_ms: i64,
    ) -> Result<BanEntry, AdminError> {
        if request.target.player_id.is_none()
            && request.target.name.is_none()
            && request.target.ip.is_none()
        {
            return Err(AdminError::new("BAD_REQUEST"));
        }
        if let Some(duration) = request.duration_ms
            && duration <= 0
        {
            return Err(AdminError::new("BAD_REQUEST"));
        }
        if let BanScope::Room { code } = &request.scope
            && !room_code::is_valid(code)
        {
            return Err(AdminError::new("BAD_REQUEST"));
        }
        let mut data = self.lock();
        let old = data.clone();
        let mut next = data.clone();
        let entry = BanEntry {
            id: format!("ban-{now_ms}-{}", next.bans.len() + 1),
            scope: request.scope,
            player_id: request.target.player_id,
            name: request.target.name,
            ip: request.target.ip,
            created_at_ms: now_ms,
            expires_at_ms: request.duration_ms.map(|ms| now_ms.saturating_add(ms)),
            actor: actor.to_string(),
        };
        next.bans.push(entry.clone());
        next.updated_at_ms = now_ms;
        let audit_entry = AuditEntry {
            ts_ms: now_ms,
            operator: actor.to_string(),
            action: "ban".to_string(),
            target: serde_json::to_value(&entry).unwrap_or(Value::Null),
            result: "ok".to_string(),
            detail: None,
        };
        self.commit(&old, &next, audit, &audit_entry)?;
        *data = next;
        Ok(entry)
    }

    pub fn unban(
        &self,
        id: &str,
        actor: &str,
        audit: &AuditLog,
        now_ms: i64,
    ) -> Result<BanEntry, AdminError> {
        let mut data = self.lock();
        let old = data.clone();
        let mut next = data.clone();
        let index = next
            .bans
            .iter()
            .position(|ban| ban.id == id)
            .ok_or_else(|| AdminError::new("NOT_FOUND"))?;
        let removed = next.bans.remove(index);
        next.updated_at_ms = now_ms;
        let audit_entry = AuditEntry {
            ts_ms: now_ms,
            operator: actor.to_string(),
            action: "unban".to_string(),
            target: serde_json::to_value(&removed).unwrap_or(Value::Null),
            result: "ok".to_string(),
            detail: None,
        };
        self.commit(&old, &next, audit, &audit_entry)?;
        *data = next;
        Ok(removed)
    }

    pub fn set_whitelist(
        &self,
        enabled: bool,
        actor: &str,
        audit: &AuditLog,
        now_ms: i64,
    ) -> Result<bool, AdminError> {
        let mut data = self.lock();
        let old = data.clone();
        let mut next = data.clone();
        next.whitelist_enabled = enabled;
        next.updated_at_ms = now_ms;
        let audit_entry = AuditEntry {
            ts_ms: now_ms,
            operator: actor.to_string(),
            action: if enabled {
                "whitelist_on".to_string()
            } else {
                "whitelist_off".to_string()
            },
            target: json!({"whitelist_enabled": enabled}),
            result: "ok".to_string(),
            detail: None,
        };
        self.commit(&old, &next, audit, &audit_entry)?;
        *data = next;
        Ok(enabled)
    }

    pub fn add_whitelist(
        &self,
        target: TargetIds,
        actor: &str,
        audit: &AuditLog,
        now_ms: i64,
    ) -> Result<WhitelistEntry, AdminError> {
        if target.player_id.is_none() && target.name.is_none() && target.ip.is_none() {
            return Err(AdminError::new("BAD_REQUEST"));
        }
        let mut data = self.lock();
        let old = data.clone();
        let mut next = data.clone();
        let entry = WhitelistEntry {
            id: format!("wl-{now_ms}-{}", next.whitelist.len() + 1),
            player_id: target.player_id,
            name: target.name,
            ip: target.ip,
            created_at_ms: now_ms,
            actor: actor.to_string(),
        };
        next.whitelist.push(entry.clone());
        next.updated_at_ms = now_ms;
        let audit_entry = AuditEntry {
            ts_ms: now_ms,
            operator: actor.to_string(),
            action: "whitelist_add".to_string(),
            target: serde_json::to_value(&entry).unwrap_or(Value::Null),
            result: "ok".to_string(),
            detail: None,
        };
        self.commit(&old, &next, audit, &audit_entry)?;
        *data = next;
        Ok(entry)
    }

    pub fn remove_whitelist(
        &self,
        id: &str,
        actor: &str,
        audit: &AuditLog,
        now_ms: i64,
    ) -> Result<WhitelistEntry, AdminError> {
        let mut data = self.lock();
        let old = data.clone();
        let mut next = data.clone();
        let index = next
            .whitelist
            .iter()
            .position(|entry| entry.id == id)
            .ok_or_else(|| AdminError::new("NOT_FOUND"))?;
        let removed = next.whitelist.remove(index);
        next.updated_at_ms = now_ms;
        let audit_entry = AuditEntry {
            ts_ms: now_ms,
            operator: actor.to_string(),
            action: "whitelist_remove".to_string(),
            target: serde_json::to_value(&removed).unwrap_or(Value::Null),
            result: "ok".to_string(),
            detail: None,
        };
        self.commit(&old, &next, audit, &audit_entry)?;
        *data = next;
        Ok(removed)
    }

    fn commit(
        &self,
        old: &PolicyData,
        next: &PolicyData,
        audit: &AuditLog,
        audit_entry: &AuditEntry,
    ) -> Result<(), AdminError> {
        if let Some(path) = &self.path
            && let Err(err) = save_json_atomic(path, next)
        {
            return Err(AdminError::with_detail(
                "POLICY_WRITE_FAILED",
                err.to_string(),
            ));
        }
        if let Err(err) = audit.append(audit_entry) {
            if let Some(path) = &self.path {
                let _ = save_json_atomic(path, old);
            }
            return Err(AdminError::with_detail(
                "AUDIT_WRITE_FAILED",
                err.to_string(),
            ));
        }
        Ok(())
    }
}

fn validate(data: &PolicyData) -> Result<(), String> {
    if data.format != POLICY_FORMAT {
        return Err(format!("unexpected format {:?}", data.format));
    }
    if data.schema_version != POLICY_SCHEMA_VERSION {
        return Err(format!(
            "unsupported schema_version {}",
            data.schema_version
        ));
    }
    let mut ids = std::collections::HashSet::new();
    for ban in &data.bans {
        if !ids.insert(ban.id.as_str()) {
            return Err(format!("duplicate ban id {}", ban.id));
        }
        if ban.player_id.is_none() && ban.name.is_none() && ban.ip.is_none() {
            return Err(format!("ban {} has no identifier", ban.id));
        }
        if let BanScope::Room { code } = &ban.scope
            && !room_code::is_valid(code)
        {
            return Err(format!("ban {} has invalid room code", ban.id));
        }
    }
    let mut wl_ids = std::collections::HashSet::new();
    for entry in &data.whitelist {
        if !wl_ids.insert(entry.id.as_str()) {
            return Err(format!("duplicate whitelist id {}", entry.id));
        }
        if entry.player_id.is_none() && entry.name.is_none() && entry.ip.is_none() {
            return Err(format!("whitelist {} has no identifier", entry.id));
        }
    }
    Ok(())
}

fn quarantine(path: &Path, now_ms: i64) -> io::Result<PathBuf> {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "admin.json".to_string());
    let mut target = path.with_file_name(format!("{name}.corrupt-{now_ms}"));
    let mut attempt = 0;
    while target.exists() {
        attempt += 1;
        target = path.with_file_name(format!("{name}.corrupt-{now_ms}-{attempt}"));
    }
    fs::rename(path, &target)?;
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    const T0: i64 = 1_765_000_000_000;

    fn dir(name: &str) -> PathBuf {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-tmp/m3.4")
            .join(format!("policy-{name}-{}-{unique}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn target(id: Option<&str>, name: Option<&str>, ip: Option<&str>) -> TargetIds {
        TargetIds {
            player_id: id.map(str::to_string),
            name: name.map(str::to_string),
            ip: ip.map(str::to_string),
        }
    }

    #[test]
    fn bans_match_id_name_ip_scope_and_expiry() {
        let policy = Policy::in_memory();
        let audit = AuditLog::new(dir("audit").join("audit.log"));
        policy
            .ban(
                BanRequest {
                    scope: BanScope::Room {
                        code: "ABC234".to_string(),
                    },
                    target: target(Some("p1"), Some("甲"), Some("10.0.0.1")),
                    duration_ms: Some(1_000),
                },
                "unix:test",
                &audit,
                T0,
            )
            .unwrap();
        assert_eq!(
            policy.check_join("ABC234", Some("p1"), None, None, T0),
            Err(ErrorCode::Banned)
        );
        assert_eq!(
            policy.check_join("ZZZZZZ", Some("p1"), None, None, T0),
            Ok(())
        );
        assert_eq!(
            policy.check_join("ABC234", None, Some("甲"), None, T0),
            Err(ErrorCode::Banned)
        );
        assert_eq!(
            policy.check_join("ABC234", None, None, Some("10.0.0.1"), T0),
            Err(ErrorCode::Banned)
        );
        assert_eq!(
            policy.check_join("ABC234", Some("p1"), None, None, T0 + 1_001),
            Ok(())
        );
    }

    #[test]
    fn whitelist_toggles_and_denies_strangers() {
        let policy = Policy::in_memory();
        let audit = AuditLog::new(dir("audit").join("audit.log"));
        policy.set_whitelist(true, "unix:test", &audit, T0).unwrap();
        assert_eq!(
            policy.check_join("ABC234", None, Some("乙"), None, T0),
            Err(ErrorCode::WhitelistDenied)
        );
        policy
            .add_whitelist(target(None, Some("乙"), None), "unix:test", &audit, T0)
            .unwrap();
        assert_eq!(
            policy.check_join("ABC234", None, Some("乙"), None, T0),
            Ok(())
        );
        policy
            .set_whitelist(false, "unix:test", &audit, T0)
            .unwrap();
        assert_eq!(
            policy.check_join("ABC234", None, Some("丙"), None, T0),
            Ok(())
        );
    }

    #[test]
    fn ban_unban_roundtrip_and_persistence() {
        let dir = dir("persist");
        let path = dir.join("admin.json");
        let audit = AuditLog::new(dir.join("audit.log"));
        let (policy, report) = Policy::open(Some(path.clone()), T0).unwrap();
        assert_eq!(report.status, "fresh");
        let ban = policy
            .ban(
                BanRequest {
                    scope: BanScope::Global,
                    target: target(Some("p1"), None, None),
                    duration_ms: None,
                },
                "unix:test",
                &audit,
                T0,
            )
            .unwrap();
        let (reopened, report) = Policy::open(Some(path.clone()), T0 + 1).unwrap();
        assert_eq!(report.bans, 1);
        assert_eq!(
            reopened.check_join("ABC234", Some("p1"), None, None, T0 + 1),
            Err(ErrorCode::Banned)
        );
        reopened
            .unban(&ban.id, "unix:test", &audit, T0 + 2)
            .unwrap();
        let (reopened, report) = Policy::open(Some(path), T0 + 3).unwrap();
        assert_eq!(report.bans, 0);
        assert_eq!(
            reopened.check_join("ABC234", Some("p1"), None, None, T0 + 3),
            Ok(())
        );
        let lines = fs::read_to_string(dir.join("audit.log")).unwrap();
        assert_eq!(lines.lines().count(), 2);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn corrupt_policy_is_quarantined() {
        let dir = dir("corrupt");
        let path = dir.join("admin.json");
        fs::write(&path, b"{broken").unwrap();
        let (_policy, report) = Policy::open(Some(path.clone()), T0).unwrap();
        assert_eq!(report.status, "recovered_corrupt");
        assert!(report.backup.is_some());
        assert!(path.exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn audit_failure_rolls_back_policy() {
        let dir = dir("audit-fail");
        let path = dir.join("admin.json");
        let (policy, _) = Policy::open(Some(path.clone()), T0).unwrap();
        let blocker = dir.join("blocker");
        fs::write(&blocker, b"file").unwrap();
        let audit = AuditLog::new(blocker.join("audit.log"));
        let err = policy
            .ban(
                BanRequest {
                    scope: BanScope::Global,
                    target: target(Some("p1"), None, None),
                    duration_ms: None,
                },
                "unix:test",
                &audit,
                T0,
            )
            .unwrap_err();
        assert_eq!(err.code, "AUDIT_WRITE_FAILED");
        assert!(policy.bans().is_empty());
        let (reopened, report) = Policy::open(Some(path), T0 + 1).unwrap();
        assert_eq!(report.bans, 0);
        assert!(reopened.bans().is_empty());
        fs::remove_dir_all(dir).unwrap();
    }
}
