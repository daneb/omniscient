//! `CommandRecord::duration_display` formatting across ms, seconds,
//! minutes and hours.

use chrono::{TimeZone, Utc};
use omniscient::CommandRecord;

fn display(duration_ms: i64) -> String {
    CommandRecord::new(
        "sleep 1".to_string(),
        Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap(),
        0,
        duration_ms,
        "/tmp".to_string(),
        "other".to_string(),
    )
    .duration_display()
}

// AC1: durations of an hour or more include hours

#[test]
fn exactly_one_hour_shows_1h0m0s() {
    assert_eq!(display(3_600_000), "1h0m0s");
}

#[test]
fn one_hour_two_minutes_five_seconds_shows_1h2m5s() {
    assert_eq!(display(3_725_000), "1h2m5s");
}

#[test]
fn exactly_two_hours_shows_2h0m0s() {
    assert_eq!(display(7_200_000), "2h0m0s");
}

#[test]
fn more_than_a_day_keeps_counting_hours() {
    assert_eq!(display(90_061_000), "25h1m1s");
}

// AC2: just under a minute never renders as 60.0s

#[test]
fn duration_59950ms_rounds_up_to_one_minute() {
    assert_eq!(display(59_950), "1m0s");
}

#[test]
fn duration_59999ms_rounds_up_to_one_minute() {
    assert_eq!(display(59_999), "1m0s");
}

// AC3: formats below one hour are unchanged

#[test]
fn under_one_second_shows_milliseconds() {
    assert_eq!(display(999), "999ms");
}

#[test]
fn exactly_one_second_shows_1_0s() {
    assert_eq!(display(1_000), "1.0s");
}

#[test]
fn duration_59949ms_shows_59_9s() {
    assert_eq!(display(59_949), "59.9s");
}

#[test]
fn exactly_one_minute_shows_1m0s() {
    assert_eq!(display(60_000), "1m0s");
}

#[test]
fn two_minutes_five_seconds_shows_2m5s() {
    assert_eq!(display(125_000), "2m5s");
}

#[test]
fn just_under_one_hour_shows_59m59s() {
    assert_eq!(display(3_599_999), "59m59s");
}
