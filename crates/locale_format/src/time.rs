use icu_datetime::{DateTimeFormatter, options::TimePrecision};
use icu_locale::Locale;
use jiff::ZonedDateTime;
use jiff_icu::ConvertFrom;
use std::sync::LazyLock;

use crate::{GLOBAL_LOCALE_FALLBACK, GLOBAL_LOCALE_OVERRIDE, GLOBAL_LOCALE_UNKNOWN};

static TIME_LOCALE: LazyLock<Locale> = LazyLock::new(|| {
    GLOBAL_LOCALE_OVERRIDE
        .clone()
        .or_else(|| std::env::var("LC_TIME").ok()?.parse::<Locale>().ok())
        .or_else(|| GLOBAL_LOCALE_FALLBACK.clone())
        .unwrap_or(GLOBAL_LOCALE_UNKNOWN.clone())
});

/// The formatting style for a timestamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimestampDisplayFormat {
    /// Formats the timestamp as an absolute time, e.g. "2021/12/31, 3:00 AM".
    FullShort,

    /// Formats the timestamp as a full datetime, e.g. "Dec. 31, 2021, 3:00 AM".
    FullMedium,

    // TODO: Enable this with i18n support.
    // /// Formats the timestamp as an absolute time.
    // /// If the message is from today or yesterday the date will be replaced with "Today at <TIME>" or "Yesterday at <TIME>" respectively.
    // /// E.g. "Today at 12:00 PM", "Yesterday at 11:00 AM", "2021/12/31, 3:00 AM".
    // FullEnhanced,
    /// Formats the timestamp as an absolute time, using month name, day of month, year. e.g. "Feb. 24, 2024".
    DateMedium,
    // TODO: Enable this with i18n support.
    // /// Formats the timestamp as a relative time, e.g. "just now", "1 minute ago", "2 hours ago", "2 months ago".
    // Relative,
}

pub fn format_zoned_datetime(datetime: ZonedDateTime, display_format: TimestampDisplayFormat) -> String {
    let localizable_datetime = icu_time::ZonedDateTime::<
        icu_calendar::Iso,
        icu_time::TimeZoneInfo<icu_time::zone::models::AtTime>,
    >::convert_from(&datetime);

    match display_format {
        TimestampDisplayFormat::FullShort => DateTimeFormatter::try_new(
            TIME_LOCALE.as_ref().into(),
            icu_datetime::fieldsets::YMDT::short().with_time_precision(TimePrecision::MinuteOptional),
        )
        .unwrap()
        .format(&localizable_datetime)
        .to_string(),

        TimestampDisplayFormat::FullMedium => DateTimeFormatter::try_new(
            TIME_LOCALE.as_ref().into(),
            icu_datetime::fieldsets::YMDT::medium().with_time_precision(TimePrecision::MinuteOptional),
        )
        .unwrap()
        .format(&localizable_datetime)
        .to_string(),

        TimestampDisplayFormat::DateMedium => {
            DateTimeFormatter::try_new(TIME_LOCALE.as_ref().into(), icu_datetime::fieldsets::YMD::medium())
                .unwrap()
                .format(&localizable_datetime)
                .to_string()
        }
    }
}
