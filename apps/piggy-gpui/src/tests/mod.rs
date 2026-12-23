mod lifecycle;
mod online;
mod parity;
mod part1;
mod part2;
mod part3;

#[test]
fn setup_uses_the_imported_profile_even_with_a_writable_portable_tree() {
    let app = tempfile::tempdir().unwrap();
    std::fs::create_dir(app.path().join("libexec")).unwrap();
    std::fs::write(app.path().join("piggy.install.ini"), "[Piggy]\nInstalled=1").unwrap();
    assert_eq!(crate::portable_save_root(app.path()), None);
    assert!(!app.path().join("save-data").exists());
}

#[test]
fn writable_portable_saves_leave_no_probe_and_preserve_existing_files() {
    let app = tempfile::tempdir().unwrap();
    assert_eq!(crate::portable_save_root(app.path()), None);
    let saves = app.path().join("save-data");
    std::fs::create_dir(app.path().join("libexec")).unwrap();
    assert_eq!(crate::portable_save_root(app.path()).as_ref(), Some(&saves));
    assert_eq!(saves.read_dir().unwrap().count(), 0);
    std::fs::write(saves.join("state.json"), "old").unwrap();
    assert_eq!(crate::portable_save_root(app.path()).as_ref(), Some(&saves));
    assert_eq!(saves.read_dir().unwrap().count(), 1);
    assert_eq!(
        std::fs::read_to_string(saves.join("state.json")).unwrap(),
        "old"
    );
}

#[cfg(unix)]
#[test]
fn read_only_package_falls_back_to_user_storage() {
    use std::fs::{self, Permissions};
    use std::os::unix::fs::PermissionsExt;
    let app = tempfile::tempdir().unwrap();
    fs::create_dir(app.path().join("libexec")).unwrap();
    let saves = app.path().join("save-data");
    // Root may bypass Unix permission bits. /proc still rejects regular files.
    if unsafe { libc::geteuid() } == 0 {
        std::os::unix::fs::symlink("/proc", &saves).unwrap();
        assert_eq!(crate::portable_save_root(app.path()), None);
        return;
    }
    fs::set_permissions(app.path(), Permissions::from_mode(0o555)).unwrap();
    assert_eq!(crate::portable_save_root(app.path()), None);
    assert!(!saves.exists());
    fs::set_permissions(app.path(), Permissions::from_mode(0o755)).unwrap();
    fs::create_dir(&saves).unwrap();
    fs::set_permissions(&saves, Permissions::from_mode(0o555)).unwrap();
    assert_eq!(crate::portable_save_root(app.path()), None);
    assert_eq!(saves.read_dir().unwrap().count(), 0);
}
