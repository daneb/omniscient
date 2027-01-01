//! `omniscient stats` percentages: an empty history must report 0.0% for
//! both successful and failed, while non-empty histories keep their figures.

use std::path::PathBuf;
use std::process::Command;

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_omniscient"))
}

fn sandbox(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "omniscient-stats-empty-{name}-{}-{:?}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(dir.join(".omniscient")).unwrap();
    dir
}

fn run(home: &PathBuf, args: &[&str]) -> (Option<i32>, String) {
    let out = Command::new(bin())
        .args(args)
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

fn capture(home: &PathBuf, command: &str, exit_code: i32) {
    let (code, out) = run(
        home,
        &[
            "capture",
            "--exit-code",
            &exit_code.to_string(),
            "--duration",
            "10",
            command,
        ],
    );
    assert_eq!(code, Some(0), "capture of {command:?} failed: {out}");
}

#[test]
fn empty_history_stats_exits_zero() {
    let home = sandbox("exit");
    let (code, out) = run(&home, &["stats"]);
    assert_eq!(code, Some(0), "{out}");
}

#[test]
fn empty_history_reports_zero_percent_successful() {
    let home = sandbox("succ");
    let (_, out) = run(&home, &["stats"]);
    assert!(out.contains("Successful: 0 (0.0%)"), "{out}");
}

#[test]
fn empty_history_reports_zero_percent_failed() {
    let home = sandbox("fail");
    let (_, out) = run(&home, &["stats"]);
    assert!(out.contains("Failed: 0 (0.0%)"), "{out}");
}

#[test]
fn empty_history_does_not_report_hundred_percent_failed() {
    let home = sandbox("no100");
    let (_, out) = run(&home, &["stats"]);
    assert!(!out.contains("Failed: 0 (100.0%)"), "{out}");
}

#[test]
fn single_failed_command_reports_hundred_percent_failed() {
    let home = sandbox("one-fail");
    capture(&home, "false", 1);
    let (code, out) = run(&home, &["stats"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("Successful: 0 (0.0%)"), "{out}");
    assert!(out.contains("Failed: 1 (100.0%)"), "{out}");
}

#[test]
fn two_successes_and_one_failure_report_two_thirds_split() {
    let home = sandbox("mixed");
    capture(&home, "git status", 0);
    capture(&home, "ls -la", 0);
    capture(&home, "cargo bogus", 2);
    let (code, out) = run(&home, &["stats"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("Successful: 2 (66.7%)"), "{out}");
    assert!(out.contains("Failed: 1 (33.3%)"), "{out}");
}
