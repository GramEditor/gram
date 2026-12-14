use icu_calendar::Iso;
use icu_datetime::{DateTimeFormatter, options::TimePrecision};
use icu_locale::Locale;
use icu_time::{TimeZoneInfo, ZonedDateTime, zone::models::AtTime};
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

    /// Formats the timestamp as an absolute time.
    /// If the message is from today or yesterday the date will be replaced with "Today at <TIME>" or "Yesterday at <TIME>" respectively.
    /// E.g. "Today at 12:00 PM", "Yesterday at 11:00 AM", "2021/12/31, 3:00 AM".
    FullEnhanced,

    /// Formats the timestamp as an absolute time, using month name, day of month, year. e.g. "Feb. 24, 2024".
    DateMedium,

    /// Formats the timestamp as a relative time, e.g. "just now", "1 minute ago", "2 hours ago", "2 months ago".
    Relative,
}

pub fn format_timestamp_local_tz(timestamp: jiff::Timestamp, display_format: TimestampDisplayFormat) -> String {
    let datetime = timestamp.to_zoned_datetime(jiff::tz::TimeZone::system());
    let localizable_datetime = ZonedDateTime::<Iso, TimeZoneInfo<AtTime>>::convert_from(&datetime);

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

        TimestampDisplayFormat::FullEnhanced => {
            let reference_datetime = jiff::Timestamp::now().to_zoned_datetime(jiff::tz::TimeZone::system());

            if datetime.date() == reference_datetime.date() {
                // Dates are the same, so we format "Today at <TIME>"

                format!(
                    "Today at {}",
                    DateTimeFormatter::try_new(
                        TIME_LOCALE.as_ref().into(),
                        icu_datetime::fieldsets::T::short().with_time_precision(TimePrecision::MinuteOptional)
                    )
                    .unwrap()
                    .format(&localizable_datetime)
                )
            } else if let Ok(yesterdate) = reference_datetime.yesterday()
                && datetime.date() == yesterdate.date()
            {
                // Date was yesterday, so we format "Yesterday at <TIME>"

                format!(
                    "Yesterday at {}",
                    DateTimeFormatter::try_new(
                        TIME_LOCALE.as_ref().into(),
                        icu_datetime::fieldsets::T::short().with_time_precision(TimePrecision::MinuteOptional)
                    )
                    .unwrap()
                    .format(&localizable_datetime)
                )
            } else {
                // Date was earlier than yesterday, so just provide absolute datetime.

                DateTimeFormatter::try_new(
                    TIME_LOCALE.as_ref().into(),
                    icu_datetime::fieldsets::YMDT::short().with_time_precision(TimePrecision::MinuteOptional),
                )
                .unwrap()
                .format(&localizable_datetime)
                .to_string()
            }
        }

        TimestampDisplayFormat::DateMedium => {
            DateTimeFormatter::try_new(TIME_LOCALE.as_ref().into(), icu_datetime::fieldsets::YMD::medium())
                .unwrap()
                .format(&localizable_datetime)
                .to_string()
        }

        TimestampDisplayFormat::Relative => {
            let reference_datetime = jiff::Timestamp::now().to_zoned_datetime(jiff::tz::TimeZone::system());
            let elapsed = datetime
                .since(&reference_datetime)
                .expect("`datetime` parameter was in the future");

            match elapsed.get_minutes() {
                0 => return "Just now".to_string(),
                1 => return "1 minute ago".to_string(),
                minutes_elapsed @ 2..=59 => return format!("{minutes_elapsed} minutes ago"),
                _ => {}
            }

            match elapsed.get_days() {
                0 => return "Today".to_string(),
                1 => return "Yesterday".to_string(),
                elapsed_days @ 2..=6 => return format!("{elapsed_days} days ago"),
                _ => {}
            }

            todo!("decide whether to implement relative formatting this")

            //         if elapsed.get_months() == 0 {}

            //         match elapsed.get_weeks() {
            //             1 => return "1 week ago".to_string(),
            //             2..
            //         }

            //         let timestamp_date = timestamp.date();
            //         let reference_date = reference.date();
            //         let difference = reference_date - timestamp_date;
            //         let days = difference.whole_days();
            //         match days {
            //             0 => "Today".to_string(),
            //             1 => "Yesterday".to_string(),
            //             2..=6 => format!("{} days ago", days),
            //             _ => {
            //                 let weeks = difference.whole_weeks();
            //                 match weeks {
            //                     1 => "1 week ago".to_string(),
            //                     2..=4 => format!("{} weeks ago", weeks),
            //                     _ => {
            //                         let month_diff = calculate_month_difference(timestamp, reference);
            //                         match month_diff {
            //                             0..=1 => "1 month ago".to_string(),
            //                             2..=11 => format!("{} months ago", month_diff),
            //                             _ => {
            //                                 let timestamp_year = timestamp_date.year();
            //                                 let reference_year = reference_date.year();
            //                                 let years = reference_year - timestamp_year;
            //                                 match years {
            //                                     1 => "1 year ago".to_string(),
            //                                     _ => format!("{} years ago", years),
            //                                 }
            //                             }
            //                         }
            //                     }
            //                 }
            //             }
            //         }
        }
    }
}
