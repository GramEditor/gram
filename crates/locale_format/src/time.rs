//! This module should mostly avoid importing `jiff` types, to maintain
//! a clean separation between where `jiff` is used (in the app generally)
//! and where `icu_*` is used (within this crate, only).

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
#[allow(clippy::enum_variant_names)]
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

/// Formats a [`jiff::ZonedDateTime`] using a provided display format and the user's auto-detected locale.
pub fn format_zoned_datetime(datetime: jiff::ZonedDateTime, display_format: TimestampDisplayFormat) -> String {
    format_zoned_datetime_with_locale(datetime, display_format, &SYSTEM_LOCALE_TIME, true)
}

/// Formats a [`jiff::ZonedDateTime`] using a provided display format and the provided locale.
fn format_zoned_datetime_with_locale(
    datetime: jiff::ZonedDateTime,
    display_format: TimestampDisplayFormat,
    locale: &Locale,
    to_system_timezone: bool,
) -> String {
    let datetime = if to_system_timezone {
        datetime.timestamp().to_zoned_datetime(jiff::tz::TimeZone::system())
    } else {
        datetime
    };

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

#[cfg(test)]
mod tests {
    use super::format_zoned_datetime_with_locale;
    use crate::time::TimestampDisplayFormat;
    use icu_locale::locale;
    use jiff::ZonedDateTime;
    use std::str::FromStr;

    static REFERENCE_TIME: &str = "2026-12-14T03:54:06.380873601-09:30[Pacific/Marquesas]";

    //
    // Test formatting dateimes
    //

    //
    // Test `TimestampDisplayFormat::FullShort`
    //

    #[test]
    fn test_format_datetime_short_en_us() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateTimeShort,
                &locale!("en-US"),
                false
            ),
            "12/14/26, 3:54\u{202f}AM"
        );
    }

    #[test]
    fn test_format_datetime_short_en_gb() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateTimeShort,
                &locale!("en-GB"),
                false
            ),
            "14/12/2026, 03:54"
        );
    }

    #[test]
    fn test_format_datetime_short_ja_jp() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateTimeShort,
                &locale!("ja-JP"),
                false
            ),
            "2026/12/14 3:54"
        );
    }

    //
    // Test `TimestampDisplayFormat::FullMedium`
    //

    #[test]
    fn test_format_datetime_medium_en_us() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateTimeMedium,
                &locale!("en-US"),
                false
            ),
            "Dec 14, 2026, 3:54\u{202f}AM"
        );
    }

    #[test]
    fn test_format_datetime_medium_en_gb() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateTimeMedium,
                &locale!("en-GB"),
                false
            ),
            "14 Dec 2026, 03:54"
        );
    }

    #[test]
    fn test_format_datetime_medium_ja_jp() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateTimeMedium,
                &locale!("ja-JP"),
                false
            ),
            "2026/12/14 3:54"
        );
    }

    //
    // Test `TimestampDisplayFormat::FullLong`
    //

    #[test]
    fn test_format_datetime_long_en_us() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateTimeLong,
                &locale!("en-US"),
                false
            ),
            "December 14, 2026 at 3:54\u{202f}AM"
        );
    }

    #[test]
    fn test_format_datetime_long_en_gb() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateTimeLong,
                &locale!("en-GB"),
                false
            ),
            "14 December 2026 at 03:54"
        );
    }

    #[test]
    fn test_format_datetime_long_ja_jp() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateTimeLong,
                &locale!("ja-JP"),
                false
            ),
            "2026年12月14日 3:54"
        );
    }

    //
    // Test formatting dates
    //

    //
    // Test `TimestampDisplayFormat::FullShort`
    //

    #[test]
    fn test_format_date_short_en_us() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateShort,
                &locale!("en-US"),
                false
            ),
            "12/14/26"
        );
    }

    #[test]
    fn test_format_date_short_en_gb() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateShort,
                &locale!("en-GB"),
                false
            ),
            "14/12/2026"
        );
    }

    #[test]
    fn test_format_date_short_ja_jp() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateShort,
                &locale!("ja-JP"),
                false
            ),
            "2026/12/14"
        );
    }

    //
    // Test `TimestampDisplayFormat::FullMedium`
    //

    #[test]
    fn test_format_date_medium_en_us() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateMedium,
                &locale!("en-US"),
                false
            ),
            "Dec 14, 2026"
        );
    }

    #[test]
    fn test_format_date_medium_en_gb() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateMedium,
                &locale!("en-GB"),
                false
            ),
            "14 Dec 2026"
        );
    }

    #[test]
    fn test_format_date_medium_ja_jp() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateMedium,
                &locale!("ja-JP"),
                false
            ),
            "2026/12/14"
        );
    }

    //
    // Test `TimestampDisplayFormat::FullLong`
    //

    #[test]
    fn test_format_date_long_en_us() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateLong,
                &locale!("en-US"),
                false
            ),
            "December 14, 2026"
        );
    }

    #[test]
    fn test_format_date_long_en_gb() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateLong,
                &locale!("en-GB"),
                false
            ),
            "14 December 2026"
        );
    }

    #[test]
    fn test_format_date_long_ja_jp() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateLong,
                &locale!("ja-JP"),
                false
            ),
            "2026年12月14日"
        );
    }
}
