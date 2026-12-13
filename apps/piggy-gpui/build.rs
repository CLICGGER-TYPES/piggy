// Both binary targets share main.rs via include!, which cannot contain a
// crate-level windows_subsystem attribute. Keep the desktop free of a console.
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
            println!("cargo:rustc-link-arg-bins=/SUBSYSTEM:WINDOWS");
            println!("cargo:rustc-link-arg-bins=/ENTRY:mainCRTStartup");
        } else {
            println!("cargo:rustc-link-arg-bins=-mwindows");
        }
    }
}
