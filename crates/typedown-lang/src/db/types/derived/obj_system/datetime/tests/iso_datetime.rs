use crate::db::types::derived::obj_system::datetime::utils::is_valid_iso_datetime;

/* valid datetime formats */

#[test]
// T-separator with seconds
fn iso_datetime_should_accept_t_separator() {
  let input = "2024-01-15T14:30:00";
  let output = is_valid_iso_datetime(input);
  assert!(output);
}

#[test]
// space separator instead of T
fn iso_datetime_should_accept_space_separator() {
  let input = "2024-01-15 14:30:00";
  let output = is_valid_iso_datetime(input);
  assert!(output);
}

#[test]
// Z suffix for UTC
fn iso_datetime_should_accept_utc_suffix() {
  let input = "2024-01-15T14:30:00Z";
  let output = is_valid_iso_datetime(input);
  assert!(output);
}

#[test]
// explicit timezone offset
fn iso_datetime_should_accept_timezone_offset() {
  let input = "2024-01-15T14:30:00+05:30";
  let output = is_valid_iso_datetime(input);
  assert!(output);
}

#[test]
// fractional seconds component
fn iso_datetime_should_accept_fractional_seconds() {
  let input = "2024-01-15T14:30:00.123";
  let output = is_valid_iso_datetime(input);
  assert!(output);
}

#[test]
// no seconds component
fn iso_datetime_should_accept_no_seconds() {
  let input = "2024-01-15T14:30";
  let output = is_valid_iso_datetime(input);
  assert!(output);
}

/* invalid: missing date or time component */

#[test]
// date-only string is not a datetime
fn iso_datetime_should_reject_date_only() {
  let input = "2024-01-15";
  let output = is_valid_iso_datetime(input);
  assert!(!output);
}

#[test]
// time-only string is not a datetime
fn iso_datetime_should_reject_time_only() {
  let input = "14:30:00";
  let output = is_valid_iso_datetime(input);
  assert!(!output);
}

/* invalid: out-of-range values */

#[test]
// month 13 is invalid
fn iso_datetime_should_reject_invalid_month() {
  let input = "2024-13-15T14:30:00";
  let output = is_valid_iso_datetime(input);
  assert!(!output);
}

#[test]
// hour 25 is invalid
fn iso_datetime_should_reject_invalid_hour() {
  let input = "2024-01-15T25:00:00";
  let output = is_valid_iso_datetime(input);
  assert!(!output);
}

#[test]
// completely invalid string
fn iso_datetime_should_reject_non_datetime_string() {
  let input = "not-a-datetime";
  let output = is_valid_iso_datetime(input);
  assert!(!output);
}
