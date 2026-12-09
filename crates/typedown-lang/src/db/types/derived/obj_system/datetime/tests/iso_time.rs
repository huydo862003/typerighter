use crate::db::types::derived::obj_system::datetime::utils::is_valid_iso_time;

/* valid naive times */

#[test]
// HH:MM without seconds
fn iso_time_should_accept_hh_mm() {
  let input = "14:30";
  let output = is_valid_iso_time(input);
  assert!(output);
}

#[test]
// HH:MM:SS
fn iso_time_should_accept_hh_mm_ss() {
  let input = "14:30:00";
  let output = is_valid_iso_time(input);
  assert!(output);
}

#[test]
// fractional seconds
fn iso_time_should_accept_fractional_seconds() {
  let input = "14:30:59.999";
  let output = is_valid_iso_time(input);
  assert!(output);
}

#[test]
// midnight boundary
fn iso_time_should_accept_midnight() {
  let input = "00:00:00";
  let output = is_valid_iso_time(input);
  assert!(output);
}

/* valid times with timezone */

#[test]
// Z suffix for UTC
fn iso_time_should_accept_utc_suffix() {
  let input = "14:30:00Z";
  let output = is_valid_iso_time(input);
  assert!(output);
}

#[test]
// positive UTC offset
fn iso_time_should_accept_positive_offset() {
  let input = "14:30:00+05:30";
  let output = is_valid_iso_time(input);
  assert!(output);
}

#[test]
// negative UTC offset
fn iso_time_should_accept_negative_offset() {
  let input = "14:30:00-08:00";
  let output = is_valid_iso_time(input);
  assert!(output);
}

/* invalid values */

#[test]
// hour 24 is out of range
fn iso_time_should_reject_hour_out_of_range() {
  let input = "24:00";
  let output = is_valid_iso_time(input);
  assert!(!output);
}

#[test]
// minute 60 is out of range
fn iso_time_should_reject_minute_out_of_range() {
  let input = "14:60";
  let output = is_valid_iso_time(input);
  assert!(!output);
}

#[test]
// completely invalid string
fn iso_time_should_reject_non_time_string() {
  let input = "not-a-time";
  let output = is_valid_iso_time(input);
  assert!(!output);
}
