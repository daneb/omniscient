//! `omniscient config` with a partial `~/.omniscient/config.toml`: missing
//! settings and sections fall back to `Config::default()` (issue #19).

use std::path::{Path, PathBuf};
use std::process::Command;

fn sandbox(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "omniscient-partial-cfg-{name}-{}-{:?}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(dir.join(".omniscient")).unwrap();
    dir
}

fn home_with_config(name: &str, contents: &str) -> PathBuf {
    let home = sandbox(name);
    std::fs::write(home.join(".omniscient").join("config.toml"), contents).unwrap();
    home
}

fn config_bytes(home: &Path) -> Vec<u8> {
    std::fs::read(home.join(".omniscient").join("config.toml")).unwrap()
}

fn run_config(home: &Path) -> (Option<i32>, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_omniscient"))
        .arg("config")
        .env("HOME", home)
        .env_remove("ZDOTDIR")
        .current_dir(home)
        .output()
        .expect("running omniscient");
    (
        out.status.code(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

const CAPTURE_ONLY: &str = "[capture]\nmin_duration_ms = 100\n";
const STORAGE_ONLY: &str = "[storage]\npath = \"~/elsewhere.db\"\n";
const PRIVACY_ONLY: &str = "[privacy]\nenabled = false\n";

#[test]
fn capture_only_config_uses_defaults_for_everything_else() {
    let home = home_with_config("capture-only", CAPTURE_ONLY);
    let (code, out) = run_config(&home);
    assert_eq!(code, Some(0), "{out}");
    assert!(
        out.contains("min_duration=100ms, max_history=100000"),
        "{out}"
    );
    assert!(out.contains("sqlite at ~/.omniscient/history.db"), "{out}");
}

#[test]
fn storage_only_path_falls_back_to_sqlite_type() {
    let home = home_with_config("storage-only", STORAGE_ONLY);
    let (code, out) = run_config(&home);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("sqlite at ~/elsewhere.db"), "{out}");
}

#[test]
fn privacy_only_enabled_flag_keeps_default_patterns() {
    let home = home_with_config("privacy-only", PRIVACY_ONLY);
    let (code, out) = run_config(&home);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("disabled (patterns: 5)"), "{out}");
}

#[test]
fn empty_config_file_gives_the_defaults() {
    let home = home_with_config("empty", "");
    let (code, out) = run_config(&home);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("sqlite at ~/.omniscient/history.db"), "{out}");
    assert!(out.contains("enabled (patterns: 5)"), "{out}");
    assert!(
        out.contains("min_duration=0ms, max_history=100000"),
        "{out}"
    );
}

#[test]
fn capture_only_config_file_is_not_rewritten() {
    let home = home_with_config("keep-capture", CAPTURE_ONLY);
    let (_code, out) = run_config(&home);
    assert_eq!(config_bytes(&home), CAPTURE_ONLY.as_bytes(), "{out}");
}

#[test]
fn storage_only_config_file_is_not_rewritten() {
    let home = home_with_config("keep-storage", STORAGE_ONLY);
    let (_code, out) = run_config(&home);
    assert_eq!(config_bytes(&home), STORAGE_ONLY.as_bytes(), "{out}");
}

#[test]
fn privacy_only_config_file_is_not_rewritten() {
    let home = home_with_config("keep-privacy", PRIVACY_ONLY);
    let (_code, out) = run_config(&home);
    assert_eq!(config_bytes(&home), PRIVACY_ONLY.as_bytes(), "{out}");
}

#[test]
fn empty_config_file_is_not_rewritten() {
    let home = home_with_config("keep-empty", "");
    let (_code, out) = run_config(&home);
    assert!(config_bytes(&home).is_empty(), "{out}");
}

#[test]
fn invalid_toml_config_is_an_error() {
    let home = home_with_config("invalid-toml", "[capture\nmin_duration_ms = 100\n");
    let (code, out) = run_config(&home);
    assert_ne!(code, Some(0), "{out}");
    assert!(!out.contains("min_duration="), "{out}");
}

#[test]
fn wrongly_typed_setting_is_an_error() {
    let home = home_with_config("wrong-type", "[capture]\nmin_duration_ms = \"soon\"\n");
    let (code, out) = run_config(&home);
    assert_ne!(code, Some(0), "{out}");
    assert!(!out.contains("min_duration="), "{out}");
}
