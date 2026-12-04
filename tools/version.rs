//! The helpers' `--version` line, shared by idiot-store, idiot-helper and
//! idiot-fetch (each includes this file with `#[path]`).
//!
//! `<name> <version> tools <id>`: the version is the install's, read from
//! `share/version` beside the running binary's `libexec/` (`dev` when the
//! binary isn't in an install), so it always says what `idiot version`
//! says; the id is the identity of the `tools/` sources the binary was
//! built from (snap/local/tools-id, given at build time as IDIOT_TOOLS_ID;
//! `unknown` without it), which idiot doctor compares with the install's
//! `share/tools-id`.

use std::path::Path;

/// The `--version` line for helper `name`.
pub fn line(name: &str) -> String {
    let exe = std::env::current_exe().ok();
    format_line(
        name,
        exe.as_deref().and_then(install_version),
        option_env!("IDIOT_TOOLS_ID"),
    )
}

/// The version of the install binary `exe` is in: `<exe>/../../share/version`
/// (lib/idiot/libexec/<helper> beside lib/idiot/share/version).
fn install_version(exe: &Path) -> Option<String> {
    let file = exe.parent()?.parent()?.join("share").join("version");
    let version = std::fs::read_to_string(file).ok()?;
    let version = version.trim();
    (!version.is_empty()).then(|| version.to_string())
}

fn format_line(name: &str, version: Option<String>, id: Option<&str>) -> String {
    format!(
        "{name} {} tools {}",
        version.as_deref().unwrap_or("dev"),
        id.filter(|i| !i.is_empty()).unwrap_or("unknown")
    )
}

#[cfg(test)]
mod version_tests {
    use super::*;

    #[test]
    fn formats_and_falls_back() {
        assert_eq!(
            format_line("idiot-fetch", Some("v1.2.3".into()), Some("d586cfab0f68")),
            "idiot-fetch v1.2.3 tools d586cfab0f68"
        );
        assert_eq!(
            format_line("idiot-store", None, None),
            "idiot-store dev tools unknown"
        );
        assert_eq!(
            format_line("idiot-helper", None, Some("")),
            "idiot-helper dev tools unknown"
        );
    }

    #[test]
    fn reads_the_install_beside_libexec() {
        let d = std::env::temp_dir().join(format!("idiot-version-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("libexec")).unwrap();
        std::fs::create_dir_all(d.join("share")).unwrap();
        let exe = d.join("libexec").join("idiot-store");
        assert_eq!(install_version(&exe), None);
        std::fs::write(d.join("share").join("version"), "v0.12.0-83-g4d1d1ab\n").unwrap();
        assert_eq!(
            install_version(&exe).as_deref(),
            Some("v0.12.0-83-g4d1d1ab")
        );
        std::fs::write(d.join("share").join("version"), "\n").unwrap();
        assert_eq!(install_version(&exe), None);
        let _ = std::fs::remove_dir_all(&d);
    }
}
