pub use chrono::{Datelike, NaiveDate, Weekday};

pub fn middle_day(year: u32) -> Option<chrono::Weekday> {
    // todo!()
    let leap_year = chrono::NaiveDate::from_ymd_opt(year as i32, 2, 29).is_some();
    if leap_year {
        return None;
    }
    // mid = 365 / 2 = 182.5 ==> 183th day

    let middle = NaiveDate::from_yo_opt(year as i32, 183)?;
    Some(middle.weekday())
}