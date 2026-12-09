use chrono::{DateTime, FixedOffset, NaiveDate, NaiveDateTime, NaiveTime};

pub(crate) fn is_valid_iso_date(string: &str) -> bool {
  normalize_to_iso_date(string).is_some()
}

// Parses a date string and returns the canonical ISO 8601 form (YYYY-MM-DD), or None if the input is not a valid ISO date
// Requires strict YYYY-MM-DD format (4-digit year, 2-digit month, 2-digit day)
pub(crate) fn normalize_to_iso_date(string: &str) -> Option<String> {
  // chrono's %Y-%m-%d accepts non-padded values, so check structure first
  let bytes = string.as_bytes();
  if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
    return None;
  }
  NaiveDate::parse_from_str(string, "%Y-%m-%d")
    .ok()
    .map(|date| date.format("%Y-%m-%d").to_string())
}

pub(crate) fn is_valid_iso_time(string: &str) -> bool {
  const NAIVE_FORMATS: &[&str] = &["%H:%M", "%H:%M:%S", "%H:%M:%S%.f"];

  if NAIVE_FORMATS
    .iter()
    .any(|format| NaiveTime::parse_from_str(string, format).is_ok())
  {
    return true;
  }

  // Time with timezone offset (+HH:MM / -HH:MM): prepend a fake date to use DateTime parsing
  let with_date = format!("1970-01-01T{string}");
  const TZ_FORMATS: &[&str] = &[
    "%Y-%m-%dT%H:%M%:z",
    "%Y-%m-%dT%H:%M:%S%:z",
    "%Y-%m-%dT%H:%M:%S%.f%:z",
  ];
  if TZ_FORMATS
    .iter()
    .any(|format| DateTime::<FixedOffset>::parse_from_str(&with_date, format).is_ok())
  {
    return true;
  }

  // Time with Z (UTC) suffix
  if let Some(without_z) = string.strip_suffix('Z') {
    return NAIVE_FORMATS
      .iter()
      .any(|format| NaiveTime::parse_from_str(without_z, format).is_ok());
  }

  false
}

pub(crate) fn is_valid_iso_datetime(string: &str) -> bool {
  const NAIVE_FORMATS: &[&str] = &[
    "%Y-%m-%dT%H:%M",
    "%Y-%m-%dT%H:%M:%S",
    "%Y-%m-%dT%H:%M:%S%.f",
    "%Y-%m-%d %H:%M",
    "%Y-%m-%d %H:%M:%S",
    "%Y-%m-%d %H:%M:%S%.f",
  ];

  if NAIVE_FORMATS
    .iter()
    .any(|format| NaiveDateTime::parse_from_str(string, format).is_ok())
  {
    return true;
  }

  const TZ_FORMATS: &[&str] = &[
    "%Y-%m-%dT%H:%M%:z",
    "%Y-%m-%dT%H:%M:%S%:z",
    "%Y-%m-%dT%H:%M:%S%.f%:z",
  ];
  if TZ_FORMATS
    .iter()
    .any(|format| DateTime::<FixedOffset>::parse_from_str(string, format).is_ok())
  {
    return true;
  }

  // Datetime with Z (UTC) suffix
  if let Some(without_z) = string.strip_suffix('Z') {
    return NAIVE_FORMATS
      .iter()
      .any(|format| NaiveDateTime::parse_from_str(without_z, format).is_ok());
  }

  false
}
