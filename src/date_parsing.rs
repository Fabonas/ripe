use chrono::NaiveDate;

use crate::error::{InputError, InputResult};

// Parse and check date (YYYY-MM-DD format)
pub fn parse_date(date: &str) -> InputResult<NaiveDate> {
  match NaiveDate::parse_from_str(date, "%Y-%m-%d") {
    Ok(date) => Ok(date),
    Err(e) => Err(InputError::InvalidDate(e)),
  }
}
