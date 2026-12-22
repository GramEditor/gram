//! This module should mostly avoid importing `jiff` types, to maintain
//! a clean separation between where `jiff` is used (in the app generally)
//! and where `icu_*` is used (within this crate, only).

use crate::locales::SYSTEM_LOCALE_TIME;
use icu_calendar::Iso;
use icu_datetime::{DateTimeFormatter, DateTimeFormatterPreferences, fieldsets, options, preferences::HourCycle};
use icu_locale::Locale;
use icu_time::{TimeZoneInfo, ZonedDateTime, zone::models::AtTime};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimeCycle {
    /// 12-hou time
    Half,

    /// 24-hour time
    Full,
}

impl From<TimeCycle> for HourCycle {
    fn from(time_cycle: TimeCycle) -> Self {
        match time_cycle {
            TimeCycle::Half => HourCycle::Clock12,
            TimeCycle::Full => HourCycle::Clock24,
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimePrecision {
    Hour,
    Minute,
    Second,

    #[default]
    MinuteOptional,
}

impl From<TimePrecision> for options::TimePrecision {
    fn from(time_precision: TimePrecision) -> Self {
        match time_precision {
            TimePrecision::Hour => options::TimePrecision::Hour,
            TimePrecision::Minute => options::TimePrecision::Minute,
            TimePrecision::Second => options::TimePrecision::Second,
            TimePrecision::MinuteOptional => options::TimePrecision::MinuteOptional,
        }
    }
}

/// The formatting style for a timestamp.
#[allow(clippy::enum_variant_names)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimestampDisplayFormat {
    /// Formats the timestamp as a short datetime, e.g. "12/31/2021, 3:32 AM".
    DateTimeShort {
        time_cycle: Option<TimeCycle>,
        time_precision: TimePrecision,
    },

    /// Formats the timestamp as a medium datetime, e.g. "Dec 31, 2021, 3:32 AM".
    DateTimeMedium {
        time_cycle: Option<TimeCycle>,
        time_precision: TimePrecision,
    },

    /// Formats the timestamp as a long datetime, e.g. "December 31, 2021, 3:32 AM".
    DateTimeLong {
        time_cycle: Option<TimeCycle>,
        time_precision: TimePrecision,
    },

    /// Formats the timestamp as a short date, e.g. "02/24/2024".
    DateShort,

    /// Formats the timestamp as a medium date, e.g. "Feb. 24, 2024".
    DateMedium,

    /// Formats the timestamp as a long date, e.g. "February 24th, 2024".
    DateLong,

    /// Formats the timestamp as a time only, e.g. "3:32 PM".
    TimeOnly {
        time_cycle: Option<TimeCycle>,
        time_precision: TimePrecision,
    },
}

/// Formats a [`jiff::ZonedDateTime`] using a provided display format and the user's auto-detected
/// locale, converting `datetime` to the system's local time zone.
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
    let mut datetime_formatter_preferences = DateTimeFormatterPreferences::from(locale);

    match display_format {
        TimestampDisplayFormat::DateTimeShort {
            time_cycle,
            time_precision,
        } => {
            datetime_formatter_preferences.hour_cycle = time_cycle.map(HourCycle::from);

            DateTimeFormatter::try_new(
                datetime_formatter_preferences,
                fieldsets::YMDT::short().with_time_precision(options::TimePrecision::from(time_precision)),
            )
            .unwrap()
            .format(&localizable_datetime)
            .to_string()
        }

        TimestampDisplayFormat::DateTimeMedium {
            time_cycle,
            time_precision,
        } => {
            datetime_formatter_preferences.hour_cycle = time_cycle.map(HourCycle::from);

            DateTimeFormatter::try_new(
                datetime_formatter_preferences,
                fieldsets::YMDT::medium().with_time_precision(options::TimePrecision::from(time_precision)),
            )
            .unwrap()
            .format(&localizable_datetime)
            .to_string()
        }

        TimestampDisplayFormat::DateTimeLong {
            time_cycle,
            time_precision,
        } => {
            datetime_formatter_preferences.hour_cycle = time_cycle.map(HourCycle::from);

            DateTimeFormatter::try_new(
                datetime_formatter_preferences,
                fieldsets::YMDT::long().with_time_precision(options::TimePrecision::from(time_precision)),
            )
            .unwrap()
            .format(&localizable_datetime)
            .to_string()
        }

        TimestampDisplayFormat::DateShort => DateTimeFormatter::try_new(locale.into(), fieldsets::YMD::short())
            .unwrap()
            .format(&localizable_datetime)
            .to_string(),

        TimestampDisplayFormat::DateMedium => DateTimeFormatter::try_new(locale.into(), fieldsets::YMD::medium())
            .unwrap()
            .format(&localizable_datetime)
            .to_string(),

        TimestampDisplayFormat::DateLong => DateTimeFormatter::try_new(locale.into(), fieldsets::YMD::long())
            .unwrap()
            .format(&localizable_datetime)
            .to_string(),

        TimestampDisplayFormat::TimeOnly {
            time_cycle,
            time_precision,
        } => {
            datetime_formatter_preferences.hour_cycle = time_cycle.map(HourCycle::from);

            DateTimeFormatter::try_new(
                datetime_formatter_preferences,
                fieldsets::T::short().with_time_precision(options::TimePrecision::from(time_precision)),
            )
            .unwrap()
            .format(&localizable_datetime)
            .to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::time::{TimeCycle, TimePrecision, TimestampDisplayFormat, format_zoned_datetime_with_locale};
    use icu_locale::locale;
    use jiff::ZonedDateTime;
    use std::str::FromStr;

    static REFERENCE_TIME: &str = "2026-12-14T15:00:06.380873601-09:30[Pacific/Marquesas]";

    //
    // Test formatting datetimes
    //

    //
    // Test `TimestampDisplayFormat::DateTimeShort`
    //

    #[test]
    fn test_format_datetime_short_en_us() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateTimeShort {
                    time_cycle: None,
                    time_precision: TimePrecision::default()
                },
                &locale!("en-US"),
                false
            ),
            "12/14/26, 3\u{202f}PM"
        );
    }

    #[test]
    fn test_format_datetime_short_en_gb() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateTimeShort {
                    time_cycle: None,
                    time_precision: TimePrecision::default()
                },
                &locale!("en-GB"),
                false
            ),
            "14/12/2026, 15:00"
        );
    }

    #[test]
    fn test_format_datetime_short_ja_jp() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateTimeShort {
                    time_cycle: None,
                    time_precision: TimePrecision::default()
                },
                &locale!("ja-JP"),
                false
            ),
            "2026/12/14 15:00"
        );
    }

    //
    // Test `TimestampDisplayFormat::DateTimeMedium`
    //

    #[test]
    fn test_format_datetime_medium_en_us() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateTimeMedium {
                    time_cycle: None,
                    time_precision: TimePrecision::default()
                },
                &locale!("en-US"),
                false
            ),
            "Dec 14, 2026, 3\u{202f}PM"
        );
    }

    #[test]
    fn test_format_datetime_medium_en_gb() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateTimeMedium {
                    time_cycle: None,
                    time_precision: TimePrecision::default()
                },
                &locale!("en-GB"),
                false
            ),
            "14 Dec 2026, 15:00"
        );
    }

    #[test]
    fn test_format_datetime_medium_ja_jp() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateTimeMedium {
                    time_cycle: None,
                    time_precision: TimePrecision::default()
                },
                &locale!("ja-JP"),
                false
            ),
            "2026/12/14 15:00"
        );
    }

    //
    // Test `TimestampDisplayFormat::DateTimeLong`
    //

    #[test]
    fn test_format_datetime_long_en_us() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateTimeLong {
                    time_cycle: None,
                    time_precision: TimePrecision::default()
                },
                &locale!("en-US"),
                false
            ),
            "December 14, 2026 at 3\u{202f}PM"
        );
    }

    #[test]
    fn test_format_datetime_long_en_gb() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateTimeLong {
                    time_cycle: None,
                    time_precision: TimePrecision::default()
                },
                &locale!("en-GB"),
                false
            ),
            "14 December 2026 at 15:00"
        );
    }

    #[test]
    fn test_format_datetime_long_ja_jp() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::DateTimeLong {
                    time_cycle: None,
                    time_precision: TimePrecision::default()
                },
                &locale!("ja-JP"),
                false
            ),
            "2026年12月14日 15:00"
        );
    }

    //
    // Test formatting dates
    //

    //
    // Test `TimestampDisplayFormat::DateShort`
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
    // Test `TimestampDisplayFormat::DateMedium`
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
    // Test `TimestampDisplayFormat::DateLong`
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

    //
    // Test `TimestampDisplayFormat::TimeOnly { time_cycle: None }`
    //

    #[test]
    fn test_format_time_only_en_us() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::TimeOnly {
                    time_cycle: None,
                    time_precision: TimePrecision::default()
                },
                &locale!("en-US"),
                false
            ),
            "3\u{202f}PM"
        );
    }

    #[test]
    fn test_format_time_only_en_gb() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::TimeOnly {
                    time_cycle: None,
                    time_precision: TimePrecision::default()
                },
                &locale!("en-GB"),
                false
            ),
            "15:00"
        );
    }

    #[test]
    fn test_format_time_only_ja_jp() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::TimeOnly {
                    time_cycle: None,
                    time_precision: TimePrecision::default()
                },
                &locale!("ja-JP"),
                false
            ),
            "15:00"
        );
    }

    //
    // Test `TimestampDisplayFormat::TimeOnly { time_cycle: Some(TimeCycle::Half) }`
    //

    #[test]
    fn test_format_time_only_half_cycle_en_us() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::TimeOnly {
                    time_cycle: Some(TimeCycle::Half),
                    time_precision: TimePrecision::default()
                },
                &locale!("en-US"),
                false
            ),
            "3\u{202f}PM"
        );
    }

    #[test]
    fn test_format_time_only_half_cycle_en_gb() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::TimeOnly {
                    time_cycle: Some(TimeCycle::Half),
                    time_precision: TimePrecision::default()
                },
                &locale!("en-GB"),
                false
            ),
            "3\u{202f}pm"
        );
    }

    #[test]
    fn test_format_time_only_half_cycle_ja_jp() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::TimeOnly {
                    time_cycle: Some(TimeCycle::Half),
                    time_precision: TimePrecision::default()
                },
                &locale!("ja-JP"),
                false
            ),
            "午後3時"
        );
    }

    //
    // Test `TimestampDisplayFormat::TimeOnly { time_cycle: Some(TimeCycle::Full)  }`
    //

    #[test]
    fn test_format_time_only_full_cycle_en_us() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::TimeOnly {
                    time_cycle: Some(TimeCycle::Full),
                    time_precision: TimePrecision::default()
                },
                &locale!("en-US"),
                false
            ),
            "15:00"
        );
    }

    #[test]
    fn test_format_time_only_full_cycle_en_gb() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::TimeOnly {
                    time_cycle: Some(TimeCycle::Full),
                    time_precision: TimePrecision::default()
                },
                &locale!("en-GB"),
                false
            ),
            "15:00"
        );
    }

    #[test]
    fn test_format_time_only_full_cycle_ja_jp() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::TimeOnly {
                    time_cycle: Some(TimeCycle::Full),
                    time_precision: TimePrecision::default()
                },
                &locale!("ja-JP"),
                false
            ),
            "15:00"
        );
    }

    //
    // Test `TimestampDisplayFormat::TimeOnly { time_cycle: None, TimePrecision: TimePrecision::Second }`
    //

    #[test]
    fn test_format_time_only_precision_second_en_us() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::TimeOnly {
                    time_cycle: None,
                    time_precision: TimePrecision::Second
                },
                &locale!("en-US"),
                false
            ),
            "3:00:06\u{202f}PM"
        );
    }

    #[test]
    fn test_format_time_only_precision_second_en_gb() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::TimeOnly {
                    time_cycle: None,
                    time_precision: TimePrecision::Second
                },
                &locale!("en-GB"),
                false
            ),
            "15:00:06"
        );
    }

    #[test]
    fn test_format_time_only_precision_second_ja_jp() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::TimeOnly {
                    time_cycle: None,
                    time_precision: TimePrecision::Second
                },
                &locale!("ja-JP"),
                false
            ),
            "15:00:06"
        );
    }

    //
    // Test `TimestampDisplayFormat::TimeOnly { time_cycle: None, TimePrecision: TimePrecision::Minute }`
    //

    #[test]
    fn test_format_time_only_precision_minute_en_us() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::TimeOnly {
                    time_cycle: None,
                    time_precision: TimePrecision::Minute
                },
                &locale!("en-US"),
                false
            ),
            "3:00\u{202f}PM"
        );
    }

    #[test]
    fn test_format_time_only_precision_minute_en_gb() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::TimeOnly {
                    time_cycle: None,
                    time_precision: TimePrecision::Minute
                },
                &locale!("en-GB"),
                false
            ),
            "15:00"
        );
    }

    #[test]
    fn test_format_time_only_precision_minute_ja_jp() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::TimeOnly {
                    time_cycle: None,
                    time_precision: TimePrecision::Minute
                },
                &locale!("ja-JP"),
                false
            ),
            "15:00"
        );
    }

    //
    // Test `TimestampDisplayFormat::TimeOnly { time_cycle: None, TimePrecision: TimePrecision::Hour }`
    //

    #[test]
    fn test_format_time_only_precision_hour_en_us() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::TimeOnly {
                    time_cycle: None,
                    time_precision: TimePrecision::Hour
                },
                &locale!("en-US"),
                false
            ),
            "3\u{202f}PM"
        );
    }

    #[test]
    fn test_format_time_only_precision_hour_en_gb() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::TimeOnly {
                    time_cycle: None,
                    time_precision: TimePrecision::Hour
                },
                &locale!("en-GB"),
                false
            ),
            "15"
        );
    }

    #[test]
    fn test_format_time_only_precision_hour_ja_jp() {
        assert_eq!(
            format_zoned_datetime_with_locale(
                ZonedDateTime::from_str(REFERENCE_TIME).unwrap(),
                TimestampDisplayFormat::TimeOnly {
                    time_cycle: None,
                    time_precision: TimePrecision::Hour
                },
                &locale!("ja-JP"),
                false
            ),
            "15時"
        );
    }
}
