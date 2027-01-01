//! Issue #18: a command used once reads "1 time", not "1 times", in every
//! reporting subcommand; counts of two or more keep the plural wording.

use std::path::PathBuf;
use std::process::Command;

fn sandbox(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "omniscient-usage-wording-{name}-{}-{}",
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
    let out = Command::new(PathBuf::from(env!("CARGO_BIN_EXE_omniscient")))
        .args(args)
        .env("HOME", home)
        .env("NO_COLOR", "1")
        .env_remove("ZDOTDIR")
        .current_dir(home)
        .output()
        .expect("running omniscient");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.code(), text)
}

fn capture_times(home: &PathBuf, command: &str, times: usize) {
    for _ in 0..times {
        let (code, out) = run(
            home,
            &["capture", "--exit-code", "0", "--duration", "5", command],
        );
        assert_eq!(code, Some(0), "capture of {command:?} failed: {out}");
    }
}

/// Run a subcommand, require exit 0, and check it contains `want` but none of `forbidden`.
fn check(home: &PathBuf, args: &[&str], want: &[&str], forbidden: &[&str]) {
    let (code, out) = run(home, args);
    assert_eq!(code, Some(0), "{args:?}: {out}");
    for w in want {
        assert!(out.contains(w), "{args:?} should contain {w:?}: {out}");
    }
    for f in forbidden {
        assert!(!out.contains(f), "{args:?} should not contain {f:?}: {out}");
    }
}

#[test]
fn recent_shows_singular_usage_for_a_command_recorded_once() {
    let home = sandbox("recent-one");
    capture_times(&home, "ls -la", 1);
    check(&home, &["recent", "5"], &["Usage: 1 time"], &["1 times"]);
}

#[test]
fn here_shows_singular_usage_for_a_command_recorded_once() {
    let home = sandbox("here-one");
    capture_times(&home, "npm install", 1);
    check(&home, &["here"], &["Usage: 1 time"], &["1 times"]);
}

#[test]
fn search_shows_singular_usage_for_a_command_recorded_once() {
    let home = sandbox("search-one");
    capture_times(&home, "git commit -m test", 1);
    check(
        &home,
        &["search", "git"],
        &["git commit -m test", "Usage: 1 time"],
        &["1 times"],
    );
}

#[test]
fn top_shows_singular_usage_for_a_command_recorded_once() {
    let home = sandbox("top-one");
    capture_times(&home, "cargo build", 1);
    check(&home, &["top", "5"], &["(used 1 time)"], &["1 times"]);
}

#[test]
fn category_shows_singular_usage_for_a_command_recorded_once() {
    let home = sandbox("category-one");
    capture_times(&home, "git push", 1);
    check(
        &home,
        &["category", "git"],
        &["Used 1 time |"],
        &["1 times"],
    );
}

#[test]
fn singular_and_plural_rows_coexist_in_one_listing() {
    let home = sandbox("mixed");
    capture_times(&home, "git status", 2);
    capture_times(&home, "git push", 1);
    check(
        &home,
        &["recent", "5"],
        &["Usage: 2 times", "Usage: 1 time"],
        &["1 times", "2 time\n"],
    );
    check(
        &home,
        &["top", "5"],
        &["(used 2 times)", "(used 1 time)"],
        &["1 times", "2 time)"],
    );
    check(
        &home,
        &["category", "git"],
        &["Used 2 times |", "Used 1 time |"],
        &["1 times", "2 time |"],
    );
}

#[test]
fn a_count_of_two_keeps_plural_wording_in_all_five_subcommands() {
    let home = sandbox("plural-two");
    capture_times(&home, "git status", 2);
    check(&home, &["recent", "5"], &["Usage: 2 times"], &["2 time\n"]);
    check(&home, &["here"], &["Usage: 2 times"], &["2 time\n"]);
    check(
        &home,
        &["search", "git"],
        &["Usage: 2 times"],
        &["2 time |"],
    );
    check(&home, &["top", "5"], &["(used 2 times)"], &["2 time)"]);
    check(
        &home,
        &["category", "git"],
        &["Used 2 times |"],
        &["2 time |"],
    );
}

#[test]
fn a_count_of_eleven_keeps_plural_wording_in_all_five_subcommands() {
    let home = sandbox("plural-eleven");
    capture_times(&home, "git status", 11);
    check(
        &home,
        &["recent", "5"],
        &["Usage: 11 times"],
        &["11 time |", "11 time)", "11 time\n"],
    );
    check(
        &home,
        &["here"],
        &["Usage: 11 times"],
        &["11 time |", "11 time)", "11 time\n"],
    );
    check(
        &home,
        &["search", "git"],
        &["Usage: 11 times"],
        &["11 time |", "11 time)"],
    );
    check(
        &home,
        &["top", "5"],
        &["(used 11 times)"],
        &["11 time |", "11 time)"],
    );
    check(
        &home,
        &["category", "git"],
        &["Used 11 times |"],
        &["11 time |", "11 time)"],
    );
}
