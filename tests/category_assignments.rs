//! Tests for skipping leading variable assignments when categorizing commands.
use omniscient::Categorizer;

fn cat(command: &str) -> String {
    Categorizer::new().categorize(command)
}

// AC1: leading assignments are skipped

#[test]
fn single_leading_assignment_is_skipped() {
    assert_eq!(cat("RUST_LOG=debug cargo test"), "package");
}

#[test]
fn multiple_leading_assignments_are_skipped() {
    assert_eq!(cat("A=1 B=2 git status"), "git");
}

#[test]
fn assignment_with_empty_value_is_skipped_and_path_prefix_removed() {
    assert_eq!(cat("_X= /usr/bin/docker ps"), "docker");
}

#[test]
fn assignment_value_containing_slashes_and_colons_is_skipped() {
    assert_eq!(cat("PATH=/a/b:/c make all"), "build");
}

#[test]
fn assignment_value_containing_equals_is_skipped() {
    assert_eq!(cat("A=b=c git status"), "git");
}

#[test]
fn assignment_name_with_digits_after_first_char_is_skipped() {
    assert_eq!(cat("a1_B2=x kubectl get pods"), "kubernetes");
}

#[test]
fn single_letter_lowercase_assignment_is_skipped() {
    assert_eq!(cat("x=1 ls -la"), "file");
}

#[test]
fn extra_whitespace_around_assignments_is_handled() {
    assert_eq!(cat("  A=1\t  B=2   git status "), "git");
}

#[test]
fn skipped_assignments_followed_by_unknown_command_is_other() {
    assert_eq!(cat("A=1 my-custom-script"), "other");
}

#[test]
fn next_word_after_assignment_remains_case_sensitive() {
    assert_eq!(cat("A=1 GIT status"), "other");
}

// AC2: only assignments

#[test]
fn single_assignment_only_is_other() {
    assert_eq!(cat("FOO=1"), "other");
}

#[test]
fn multiple_assignments_only_is_other() {
    assert_eq!(cat("A=1 B=2"), "other");
}

#[test]
fn assignments_only_with_trailing_whitespace_is_other() {
    assert_eq!(cat("A=1   "), "other");
}

// AC3: invalid names are not assignments

#[test]
fn name_starting_with_digit_is_not_assignment() {
    assert_eq!(cat("1A=1 git status"), "other");
}

#[test]
fn name_containing_dash_is_not_assignment() {
    assert_eq!(cat("a-b=1 git status"), "other");
}

#[test]
fn empty_name_is_not_assignment() {
    assert_eq!(cat("=x git status"), "other");
}

#[test]
fn name_containing_dot_is_not_assignment() {
    assert_eq!(cat("a.b=1 git status"), "other");
}

#[test]
fn invalid_word_after_valid_assignment_stops_skipping() {
    assert_eq!(cat("A=1 =x git status"), "other");
}

// AC4: assignments after the command word

#[test]
fn trailing_assignment_after_command_does_not_change_result() {
    assert_eq!(cat("git status A=1"), "git");
}

#[test]
fn assignment_after_sudo_does_not_change_result() {
    assert_eq!(cat("sudo A=1 git"), "system");
}

// AC5: regressions

#[test]
fn empty_and_whitespace_commands_are_other() {
    assert_eq!(cat(""), "other");
    assert_eq!(cat("   "), "other");
}

#[test]
fn path_prefixed_command_without_assignment_still_works() {
    assert_eq!(cat("/usr/bin/git status"), "git");
}

#[test]
fn uppercase_command_without_assignment_is_other() {
    assert_eq!(cat("GIT status"), "other");
}
