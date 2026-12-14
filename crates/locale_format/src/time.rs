///! This module should mostly avoid importing `jiff` types, to maintain
///! a clean separation between where `jiff` is used (in the app generally)
///! and where `icu_*` is used (within this crate, only).
use crate::locales::SYSTEM_LOCALE_TIME;
use icu_calendar::Iso;
use icu_datetime::{
    DateTimeFormatter,
    fieldsets::{YMD, YMDT},
    options::TimePrecision,
};
use icu_locale::Locale;
use icu_time::{TimeZoneInfo, ZonedDateTime, zone::models::AtTime};

/// The formatting style for a timestamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimestampDisplayFormat {
    /// Formats the timestamp as a short datetime, e.g. "12/31/2021, 3:32 AM".
    DateTimeShort,

    /// Formats the timestamp as a medium datetime, e.g. "Dec 31, 2021, 3:32 AM".
    DateTimeMedium,

    /// Formats the timestamp as a long datetime, e.g. "December 31, 2021, 3:32 AM".
    DateTimeLong,

    /// Formats the timestamp as a short date, e.g. "02/24/2024".
    DateShort,

    /// Formats the timestamp as a medium date, e.g. "Feb. 24, 2024".
    DateMedium,

    /// Formats the timestamp as a long date, e.g. "February 24th, 2024".
    DateLong,
}

pub fn format_zoned_datetime(datetime: jiff::ZonedDateTime, display_format: TimestampDisplayFormat) -> String {
    format_zoned_datetime_with_locale(datetime, display_format, &SYSTEM_LOCALE_TIME)
}

fn format_zoned_datetime_with_locale(
    datetime: jiff::ZonedDateTime,
    display_format: TimestampDisplayFormat,
    locale: &Locale,
) -> String {
    let datetime = datetime.timestamp().to_zoned_datetime(jiff::tz::TimeZone::system());
    let localizable_datetime =
        <ZonedDateTime<Iso, TimeZoneInfo<AtTime>> as jiff_icu::ConvertFrom<_>>::convert_from(&datetime);

    match display_format {
        TimestampDisplayFormat::DateTimeShort => DateTimeFormatter::try_new(
            locale.into(),
            YMDT::short().with_time_precision(TimePrecision::MinuteOptional),
        )
        .unwrap()
        .format(&localizable_datetime)
        .to_string(),

        TimestampDisplayFormat::DateTimeMedium => DateTimeFormatter::try_new(
            locale.into(),
            YMDT::medium().with_time_precision(TimePrecision::MinuteOptional),
        )
        .unwrap()
        .format(&localizable_datetime)
        .to_string(),

        TimestampDisplayFormat::DateTimeLong => DateTimeFormatter::try_new(
            locale.into(),
            YMDT::long().with_time_precision(TimePrecision::MinuteOptional),
        )
        .unwrap()
        .format(&localizable_datetime)
        .to_string(),

        TimestampDisplayFormat::DateShort => DateTimeFormatter::try_new(locale.into(), YMD::short())
            .unwrap()
            .format(&localizable_datetime)
            .to_string(),

        TimestampDisplayFormat::DateMedium => DateTimeFormatter::try_new(locale.into(), YMD::medium())
            .unwrap()
            .format(&localizable_datetime)
            .to_string(),

        TimestampDisplayFormat::DateLong => DateTimeFormatter::try_new(locale.into(), YMD::long())
            .unwrap()
            .format(&localizable_datetime)
            .to_string(),
    }
}
