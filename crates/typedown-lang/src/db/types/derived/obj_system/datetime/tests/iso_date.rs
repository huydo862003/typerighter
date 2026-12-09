use crate::db::types::derived::obj_system::datetime::utils::is_valid_iso_date;

/* valid dates */

#[test]
// canonical YYYY-MM-DD format
fn iso_date_should_accept_yyyy_mm_dd() {
  let input = "2024-01-15";
  let output = is_valid_iso_date(input);
  assert!(output);
}

#[test]
// year 0001 is accepted (early boundary)
fn iso_date_should_accept_year_boundaries() {
  let input = "0001-01-01";
  let output = is_valid_iso_date(input);
  assert!(output);
}

/* invalid month values */

#[test]
// month 13 is out of range
fn iso_date_should_reject_month_out_of_range() {
  let input = "2024-13-01";
  let output = is_valid_iso_date(input);
  assert!(!output);
}

#[test]
// month 00 is not a valid month
fn iso_date_should_reject_month_zero() {
  let input = "2024-00-01";
  let output = is_valid_iso_date(input);
  assert!(!output);
}

/* invalid day values */

#[test]
// day 32 is out of range
fn iso_date_should_reject_day_out_of_range() {
  let input = "2024-01-32";
  let output = is_valid_iso_date(input);
  assert!(!output);
}

#[test]
// day 00 is not a valid day
fn iso_date_should_reject_day_zero() {
  let input = "2024-01-00";
  let output = is_valid_iso_date(input);
  assert!(!output);
}

/* invalid formats */

#[test]
// single-digit month is not padded correctly
fn iso_date_should_reject_non_padded_month() {
  let input = "2024-1-15";
  let output = is_valid_iso_date(input);
  assert!(!output);
}

#[test]
// two-digit year is not ISO 8601
fn iso_date_should_reject_two_digit_year() {
  let input = "24-01-15";
  let output = is_valid_iso_date(input);
  assert!(!output);
}

#[test]
// slash-delimited format is not supported
fn iso_date_should_reject_slash_format() {
  let input = "2024/01/15";
  let output = is_valid_iso_date(input);
  assert!(!output);
}

#[test]
// missing day component
fn iso_date_should_reject_missing_day() {
  let input = "2024-01";
  let output = is_valid_iso_date(input);
  assert!(!output);
}

#[test]
// completely invalid string
fn iso_date_should_reject_non_date_string() {
  let input = "not-a-date";
  let output = is_valid_iso_date(input);
  assert!(!output);
}
