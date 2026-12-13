use piggy_core::work_events::{WORK_EVENT_VERSION, write_private};
use serde_json::{Value, json};
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process,
};

pub(super) const ROLE: &str = "piggy-work-events";

fn secret() -> io::Result<String> {
    let mut bytes = [0; 32];
    getrandom::getrandom(&mut bytes).map_err(|_| io::Error::other("no entropy"))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

pub(super) fn private_directory(path: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(path)?;
    let meta = path.symlink_metadata()?;
    if !meta.is_dir() {
        return Err(io::ErrorKind::NotADirectory.into());
    }
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        // SAFETY: geteuid has no preconditions.
        if meta.uid() != unsafe { libc::geteuid() } {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

pub(super) fn marker_dir(root: &Path, default_profile: bool) -> Option<PathBuf> {
    let nonempty = |name| {
        env::var_os(name)
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
    };
    if cfg!(test) {
        return None;
    }
    if let Some(dir) = nonempty("PIGGY_DSH_MARKER_DIR") {
        return Some(dir);
    }
    if !default_profile || root.starts_with(env::temp_dir()) || root.starts_with("/tmp") {
        return None;
    }
    dsh_marker(
        nonempty("DSH_HOME"),
        nonempty(if cfg!(windows) { "USERPROFILE" } else { "HOME" }),
    )
}

fn dsh_marker(dsh_home: Option<PathBuf>, user_home: Option<PathBuf>) -> Option<PathBuf> {
    dsh_home
        .or_else(|| user_home.map(|home| home.join(".dsh")))
        .map(|home| home.join("dsh-piggy"))
}

fn read(path: &Path) -> Option<Value> {
    let meta = path.symlink_metadata().ok()?;
    if !meta.is_file() || meta.len() > 16384 {
        return None;
    }
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

pub(super) struct Discovery {
    pub token: String,
    pub pair_token: Option<String>,
    files: Vec<(PathBuf, Value)>,
}

impl Discovery {
    pub fn publish(dir: &Path, marker: Option<&Path>, port: u16) -> io::Result<Self> {
        let mut discovery = Self {
            token: secret()?,
            pair_token: None,
            files: Vec::new(),
        };
        let pid = process::id();
        let endpoint = |role: &str, token: &str| {
            json!({
                "version":WORK_EVENT_VERSION,"role":role,"port":port,"token":token,"pid":pid
            })
        };
        discovery.publish_file(dir.join("endpoint.json"), endpoint(ROLE, &discovery.token))?;
        if let Some(marker) = marker {
            // PR #155's DSH detector also probes /pair/info. Offer only
            // discovery, with a separate credential and no management API.
            let result = (|| -> io::Result<()> {
                private_directory(marker)?;
                let pair = secret()?;
                discovery.publish_file(dir.join("pair.json"), endpoint("piggy-pair", &pair))?;
                let version = piggy_core::VERSION;
                discovery.publish_file(marker.join("desktop-app.json"),json!({
                    "version":1,"pid":pid,"client":"piggy","appVersion":version,"gameVersion":version,
                    "stateVersion":piggy_core::save::NATIVE_SCHEMA_VERSION,
                    "userData":dir.parent(),"external":{"enabled":true,"workEndpointDir":dir,"pair":false}
                }))?;
                discovery.pair_token = Some(pair);
                Ok(())
            })();
            if let Err(err) = result {
                eprintln!("工作接口已开启，DSH 发现标记写入失败：{err}");
            }
        }
        Ok(discovery)
    }

    fn publish_file(&mut self, path: PathBuf, body: Value) -> io::Result<()> {
        write_private(&path, &serde_json::to_vec(&body)?)?;
        self.files.push((path, body));
        Ok(())
    }

    pub fn cleanup(&self) {
        // Check complete documents so a newer owner's files survive shutdown.
        for (path, body) in self.files.iter().rev() {
            if read(path).as_ref() == Some(body) {
                let _ = fs::remove_file(path);
            }
        }
    }
}

impl Drop for Discovery {
    fn drop(&mut self) {
        self.cleanup();
    }
}

#[test]
fn explicit_dsh_home_overrides_the_user_profile() {
    let profile = PathBuf::from("profile");
    let custom = PathBuf::from("custom");
    assert_eq!(
        dsh_marker(None, Some(profile.clone())),
        Some(profile.join(".dsh/dsh-piggy"))
    );
    assert_eq!(
        dsh_marker(Some(custom.clone()), Some(profile)),
        Some(custom.join("dsh-piggy"))
    );
    assert_eq!(dsh_marker(None, None), None);
}
