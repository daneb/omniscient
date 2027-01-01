//! Regression coverage for issue #17: `search` highlighting must not panic or
//! mis-highlight when a command contains letters whose byte length changes
//! when lower-cased (e.g. `İ`, `ẞ`).

use std::path::PathBuf;
use std::process::Command;

const HL_START: &str = "\x1b[1;4m";
const HL_END: &str = "\x1b[0m";

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_omniscient"))
}

fn sandbox(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "omniscient-search-hl-{name}-{}-{:?}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(dir.join(".omniscient")).unwrap();
    dir
}

fn run(home: &PathBuf, args: &[&str], force_color: bool) -> (Option<i32>, String) {
    let mut cmd = Command::new(bin());
    cmd.args(args)
        .env("HOME", home)
        .env_remove("ZDOTDIR")
        .env_remove("NO_COLOR")
        .current_dir(home);
    if force_color {
        cmd.env("CLICOLOR_FORCE", "1");
    } else {
        cmd.env_remove("CLICOLOR_FORCE");
    }
    let out = cmd.output().expect("running omniscient");
    (
        out.status.code(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

fn capture(home: &PathBuf, command: &str) {
    let (code, out) = run(
        home,
        &["capture", "--exit-code", "0", "--duration", "10", command],
        false,
    );
    assert_eq!(code, Some(0), "capture of {command:?} failed: {out}");
}

#[test]
fn search_does_not_panic_on_command_with_dotted_capital_i() {
    let home = sandbox("dotted-i");
    capture(&home, "echo İstanbul docker");

    let (code, out) = run(&home, &["search", "docker"], false);

    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("echo İstanbul docker"), "{out}");
}

#[test]
fn search_does_not_panic_on_command_with_capital_sharp_s() {
    let home = sandbox("sharp-s");
    capture(&home, "echo STRAẞE docker");

    let (code, out) = run(&home, &["search", "docker"], false);

    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("echo STRAẞE docker"), "{out}");
}

#[test]
fn search_highlights_exactly_the_match_after_dotted_capital_i() {
    let home = sandbox("dotted-i-color");
    capture(&home, "echo İstanbul docker ps");

    let (code, out) = run(&home, &["search", "docker"], true);

    assert_eq!(code, Some(0), "{out}");
    assert!(
        out.contains(&format!("{HL_START}docker{HL_END}")),
        "{out:?}"
    );
}

#[test]
fn search_highlights_exactly_the_match_after_capital_sharp_s() {
    let home = sandbox("sharp-s-color");
    capture(&home, "echo STRAẞE docker ps");

    let (code, out) = run(&home, &["search", "docker"], true);

    assert_eq!(code, Some(0), "{out}");
    assert!(
        out.contains(&format!("{HL_START}docker{HL_END}")),
        "{out:?}"
    );
}

#[test]
fn search_highlights_uppercase_ascii_match_case_insensitively() {
    let home = sandbox("ascii-upper-color");
    capture(&home, "run DOCKER ps");

    let (code, out) = run(&home, &["search", "docker"], true);

    assert_eq!(code, Some(0), "{out}");
    assert!(
        out.contains(&format!("{HL_START}DOCKER{HL_END}")),
        "{out:?}"
    );
}
