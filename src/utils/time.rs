use std::time::SystemTime;

use time::{
    OffsetDateTime, format_description::StaticFormatDescription, macros::format_description,
};

pub const TIME_FORMAT: StaticFormatDescription =
    format_description!("[year]-[month]-[day] [hour]:[minute]:[second]");

pub fn format_systemtime(time: SystemTime) -> String {
    let offset_time = OffsetDateTime::from(time);

    match offset_time.format(crate::utils::time::TIME_FORMAT) {
        Ok(s) => s,
        Err(err) => {
            eprintln!(
                "WARN: format_systemtime: failed to format time value {}: {}",
                offset_time, err
            );
            format!("<raw time: {}>", offset_time)
        }
    }
}
