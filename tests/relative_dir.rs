//! `--dir` should match recorded directories whether it is given as a
//! relative, dotted, or trailing-slash path, or names a deleted directory.

use std::path::{Path, PathBuf};
use std::process::Command;

const APP_CMD: &str = "git status";
const OTHER_CMD: &str = "git log";

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_omniscient"))
}

/// Sandbox HOME with `app` and `other` subdirectories. The path is
/// canonicalised so it matches what the child process sees as its cwd
/// (e.g. macOS `/var` -> `/private/var`).
fn sandbox(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "omniscient-reldir-{name}-{}-{:?}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(dir.join(".omniscient")).unwrap();
    std::fs::create_dir_all(dir.join("app")).unwrap();
    std::fs::create_dir_all(dir.join("other")).unwrap();
    dir.canonicalize().unwrap()
}

fn run(home: &Path, cwd: &Path, args: &[&str]) -> (Option<i32>, String) {
    let out = Command::new(bin())
        .args(args)
        .env("HOME", home)
        .env_remove("ZDOTDIR")
        .current_dir(cwd)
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

fn capture(home: &Path, cwd: &Path, command: &str) {
    let args = ["capture", "--exit-code", "0", "--duration", "10", command];
    let (code, out) = run(home, cwd, &args);
    assert_eq!(code, Some(0), "capture of {command:?} failed: {out}");
}

/// Record APP_CMD in `<home>/app` and OTHER_CMD in `<home>/other`.
fn seeded(name: &str) -> PathBuf {
    let home = sandbox(name);
    capture(&home, &home.join("app"), APP_CMD);
    capture(&home, &home.join("other"), OTHER_CMD);
    home
}

fn assert_shows_app_only(home: &Path, cwd: &Path, args: &[&str]) {
    let (code, out) = run(home, cwd, args);
    assert_eq!(code, Some(0), "{args:?}: {out}");
    assert!(
        out.contains(APP_CMD),
        "{args:?} should show app command: {out}"
    );
    assert!(
        !out.contains(OTHER_CMD),
        "{args:?} should hide other command: {out}"
    );
}

#[test]
fn recent_dir_dot_matches_current_directory() {
    let home = seeded("dot");
    assert_shows_app_only(&home, &home.join("app"), &["recent", "10", "--dir", "."]);
}

#[test]
fn recent_dir_bare_relative_name_resolves_against_cwd() {
    let home = seeded("bare");
    assert_shows_app_only(&home, &home, &["recent", "10", "--dir", "app"]);
}

#[test]
fn recent_dir_dot_slash_prefix_resolves_against_cwd() {
    let home = seeded("dotslash");
    assert_shows_app_only(&home, &home, &["recent", "10", "--dir", "./app"]);
}

#[test]
fn recent_dir_relative_with_trailing_slash_resolves_against_cwd() {
    let home = seeded("relslash");
    assert_shows_app_only(&home, &home, &["recent", "10", "--dir", "app/"]);
}

#[test]
fn recent_dir_with_parent_component_is_normalised() {
    let home = seeded("dotdot");
    assert_shows_app_only(&home, &home, &["recent", "10", "--dir", "other/../app"]);
}

#[test]
fn recent_dir_absolute_path_matches() {
    let home = seeded("abs");
    let dir = home.join("app").to_string_lossy().to_string();
    assert_shows_app_only(&home, &home, &["recent", "10", "--dir", &dir]);
}

#[test]
fn recent_dir_absolute_path_with_trailing_slash_matches() {
    let home = seeded("absslash");
    let dir = format!("{}/", home.join("app").to_string_lossy());
    assert_shows_app_only(&home, &home, &["recent", "10", "--dir", &dir]);
}

#[test]
fn recent_dir_naming_a_deleted_directory_still_matches() {
    let home = seeded("deleted");
    std::fs::remove_dir_all(home.join("app")).unwrap();
    assert_shows_app_only(&home, &home, &["recent", "10", "--dir", "app"]);
}

#[test]
fn top_dir_relative_name_resolves_against_cwd() {
    let home = seeded("top");
    assert_shows_app_only(&home, &home, &["top", "10", "--dir", "app"]);
}

#[test]
fn category_dir_relative_name_resolves_against_cwd() {
    let home = seeded("category");
    assert_shows_app_only(&home, &home, &["category", "git", "--dir", "app"]);
}

#[test]
fn search_dir_relative_name_resolves_against_cwd() {
    let home = seeded("search");
    assert_shows_app_only(&home, &home, &["search", "git", "--dir", "app"]);
}

#[test]
fn here_dir_relative_name_resolves_against_cwd() {
    let home = seeded("here");
    assert_shows_app_only(&home, &home, &["here", "--dir", "app"]);
}
