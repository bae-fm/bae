use std::time::SystemTime;

use bae_bridge::{BridgeDay, BridgeHistoryShown};
use icu_calendar::Iso;
use icu_datetime::{
    fieldsets::{MD, MDT, T, YMD, YMDE, YMDT},
    input::{Date, DateTime, Time},
    DateTimeFormatter, NoCalendarFormatter,
};
use icu_decimal::input::Decimal;
use icu_experimental::relativetime::RelativeTimeFormatter;
use icu_locale::Locale;
use jiff::{civil, Timestamp};

pub use jiff::tz::TimeZone as DesktopTimeZone;

use super::{DynamicMessageBug, Strings};

pub(super) struct DateFormats {
    clock: NoCalendarFormatter<T>,
    heading: DateTimeFormatter<YMDE>,
    day: DateTimeFormatter<YMD>,
    day_of_this_year: DateTimeFormatter<MD>,
    time_of_this_year: DateTimeFormatter<MDT>,
    long: DateTimeFormatter<YMD>,
    retry: DateTimeFormatter<YMDT>,
    relative: RelativeFormats,
    abbreviated_relative: RelativeFormats,
}

/// Words a span of time in the one unit that fits it.
struct RelativeFormats {
    seconds: RelativeTimeFormatter,
    minutes: RelativeTimeFormatter,
    hours: RelativeTimeFormatter,
    days: RelativeTimeFormatter,
}

impl DateFormats {
    pub(super) fn new(locale: Locale) -> Self {
        Self {
            clock: NoCalendarFormatter::try_new(locale.clone().into(), T::hm())
                .expect("ICU compiled data covers clock times"),
            heading: DateTimeFormatter::try_new(locale.clone().into(), YMDE::long())
                .expect("ICU compiled data covers weekday headings"),
            day: DateTimeFormatter::try_new(locale.clone().into(), YMD::medium())
                .expect("ICU compiled data covers dates"),
            day_of_this_year: DateTimeFormatter::try_new(locale.clone().into(), MD::medium())
                .expect("ICU compiled data covers days of a year"),
            time_of_this_year: DateTimeFormatter::try_new(
                locale.clone().into(),
                MD::medium().with_time_hm(),
            )
            .expect("ICU compiled data covers times of a year"),
            long: DateTimeFormatter::try_new(locale.clone().into(), YMD::long())
                .expect("ICU compiled data covers long dates"),
            retry: DateTimeFormatter::try_new(locale.clone().into(), YMD::medium().with_time_hm())
                .expect("ICU compiled data covers retry times"),
            relative: RelativeFormats {
                seconds: RelativeTimeFormatter::try_new_long_second(
                    locale.clone().into(),
                    Default::default(),
                )
                .expect("ICU compiled data covers relative seconds"),
                minutes: RelativeTimeFormatter::try_new_long_minute(
                    locale.clone().into(),
                    Default::default(),
                )
                .expect("ICU compiled data covers relative minutes"),
                hours: RelativeTimeFormatter::try_new_long_hour(
                    locale.clone().into(),
                    Default::default(),
                )
                .expect("ICU compiled data covers relative hours"),
                days: RelativeTimeFormatter::try_new_long_day(
                    locale.clone().into(),
                    Default::default(),
                )
                .expect("ICU compiled data covers relative days"),
            },
            abbreviated_relative: RelativeFormats {
                seconds: RelativeTimeFormatter::try_new_narrow_second(
                    locale.clone().into(),
                    Default::default(),
                )
                .expect("ICU compiled data covers abbreviated seconds"),
                minutes: RelativeTimeFormatter::try_new_narrow_minute(
                    locale.clone().into(),
                    Default::default(),
                )
                .expect("ICU compiled data covers abbreviated minutes"),
                hours: RelativeTimeFormatter::try_new_narrow_hour(
                    locale.clone().into(),
                    Default::default(),
                )
                .expect("ICU compiled data covers abbreviated hours"),
                days: RelativeTimeFormatter::try_new_narrow_day(locale.into(), Default::default())
                    .expect("ICU compiled data covers abbreviated days"),
            },
        }
    }
}

impl RelativeFormats {
    fn word(&self, instant: SystemTime, now: SystemTime) -> String {
        let (elapsed, seconds) = match now.duration_since(instant) {
            Ok(span) => (true, span.as_secs()),
            Err(error) => (false, error.duration().as_secs()),
        };
        let (divisor, formatter) = match seconds {
            0..=59 => (1, &self.seconds),
            60..=3599 => (60, &self.minutes),
            3600..=86399 => (3600, &self.hours),
            _ => (86400, &self.days),
        };
        let amount = i128::from(seconds / divisor);
        // An age under one second reads as one second.
        let value = if elapsed { -amount.max(1) } else { amount };
        formatter.format(Decimal::from(value)).to_string()
    }
}

impl Strings {
    /// How long before `now` or after it `instant` is, in the locale's words.
    pub fn relative_time(&self, instant: SystemTime, now: SystemTime) -> String {
        self.dates.relative.word(instant, now)
    }

    /// The same with the unit abbreviated, such as "1m ago".
    pub fn abbreviated_relative_time(&self, instant: SystemTime, now: SystemTime) -> String {
        self.dates.abbreviated_relative.word(instant, now)
    }

    pub fn clock_time(&self, millis: i64, zone: &DesktopTimeZone) -> Option<String> {
        self.show_date("The clock time", || {
            let instant = Timestamp::from_millisecond(millis).ok()?;
            let local = instant.to_zoned(zone.clone());
            let time = civil_time(local.time())?;
            Some(self.dates.clock.format(&time).to_string())
        })
    }

    /// The calendar date of `instant` in `zone`, such as "Oct 4, 2026".
    pub fn calendar_date(&self, instant: SystemTime, zone: &DesktopTimeZone) -> Option<String> {
        self.show_date("The calendar date", || {
            let local = Timestamp::try_from(instant).ok()?.to_zoned(zone.clone());
            Some(self.dates.day.format(&local_date(local.date())?).to_string())
        })
    }

    /// The clock time of `instant` when it is on the day of `now` in `zone`, such as "2:14 PM",
    /// and its date when it is not: "Dec 30", with the year when that is another one.
    pub fn time_or_date(
        &self,
        instant: SystemTime,
        now: SystemTime,
        zone: &DesktopTimeZone,
    ) -> Option<String> {
        self.show_date("The time or date", || {
            let local = |at| Some(Timestamp::try_from(at).ok()?.to_zoned(zone.clone()));
            let (then, today) = (local(instant)?, local(now)?);
            if then.date() == today.date() {
                return Some(self.dates.clock.format(&civil_time(then.time())?).to_string());
            }
            let date = local_date(then.date())?;
            Some(if then.year() == today.year() {
                self.dates.day_of_this_year.format(&date).to_string()
            } else {
                self.dates.day.format(&date).to_string()
            })
        })
    }

    /// The day of `instant` in `zone` with no year, such as "Jan 7".
    pub fn day_of_year(&self, instant: SystemTime, zone: &DesktopTimeZone) -> Option<String> {
        self.show_date("The day of the year", || {
            let local = Timestamp::try_from(instant).ok()?.to_zoned(zone.clone());
            Some(self.dates.day_of_this_year.format(&local_date(local.date())?).to_string())
        })
    }

    /// [`Self::day_of_year`] with the clock time, such as "Dec 31, 2:14 PM".
    pub fn time_of_year(&self, instant: SystemTime, zone: &DesktopTimeZone) -> Option<String> {
        self.show_date("The time of the year", || {
            let local = Timestamp::try_from(instant).ok()?.to_zoned(zone.clone());
            let datetime =
                DateTime { date: local_date(local.date())?, time: civil_time(local.time())? };
            Some(self.dates.time_of_this_year.format(&datetime).to_string())
        })
    }

    /// The calendar date of `instant` in `zone`, with the month written out.
    pub fn long_date(&self, instant: SystemTime, zone: &DesktopTimeZone) -> Option<String> {
        self.show_date("The printed date", || {
            let local = Timestamp::try_from(instant).ok()?.to_zoned(zone.clone());
            Some(self.dates.long.format(&local_date(local.date())?).to_string())
        })
    }

    pub fn retry_time(&self, instant: SystemTime, zone: &DesktopTimeZone) -> Option<String> {
        self.show_date("The retry time", || {
            let local = Timestamp::try_from(instant).ok()?.to_zoned(zone.clone());
            let datetime =
                DateTime { date: local_date(local.date())?, time: civil_time(local.time())? };
            Some(self.dates.retry.format(&datetime).to_string())
        })
    }

    fn show_date(
        &self,
        label: &'static str,
        format: impl FnOnce() -> Option<String>,
    ) -> Option<String> {
        let result = format();
        if result.is_none() {
            self.bugs.report(label, DynamicMessageBug::InvalidDate);
        }
        result
    }
}

pub struct HistoryWords;

impl HistoryWords {
    pub fn time(millis: i64, zone: &DesktopTimeZone, strings: &Strings) -> Option<String> {
        strings.clock_time(millis, zone)
    }

    /// Formats the recorded calendar date and uses the current zone for relative headings.
    /// Without a zone, as after the device's zone lookup fails, no date is relative.
    pub fn day(
        day: &BridgeDay,
        now: SystemTime,
        zone: Option<&DesktopTimeZone>,
        strings: &Strings,
    ) -> Option<String> {
        strings.show_date("The History day", || {
            let date = Date::try_new_iso(day.year, day.month, day.day).ok()?;
            if let Some(zone) = zone {
                let today = Timestamp::try_from(now).ok()?.to_zoned(zone.clone()).date();
                if local_date(today) == Some(date) {
                    return Some(text!(strings, History, "Today").into_owned());
                }
                if today.yesterday().ok().and_then(local_date) == Some(date) {
                    return Some(text!(strings, History, "Yesterday").into_owned());
                }
            }
            Some(strings.dates.heading.format(&date).to_string())
        })
    }

    /// When the calendar date in `zone` next changes after `now`, both as milliseconds since
    /// the Unix epoch; `None` at the end of the calendar.
    pub fn next_day_start(now_ms: i64, zone: &DesktopTimeZone) -> Option<i64> {
        let today = Timestamp::from_millisecond(now_ms).ok()?.to_zoned(zone.clone()).date();
        let tomorrow = today.tomorrow().ok()?.to_zoned(zone.clone()).ok()?;
        Some(tomorrow.timestamp().as_millisecond())
    }

    pub fn everyone(strings: &Strings) -> String {
        text!(strings, History, "Everyone").into_owned()
    }

    pub fn no_plays(strings: &Strings) -> String {
        text!(strings, History, "No plays yet").into_owned()
    }

    pub fn shown_name(shown: &BridgeHistoryShown, strings: &Strings) -> String {
        match shown {
            BridgeHistoryShown::Everyone => Self::everyone(strings),
            BridgeHistoryShown::Member { name } => name.clone(),
        }
    }

    pub fn empty_title(shown: &BridgeHistoryShown, strings: &Strings) -> String {
        match shown {
            BridgeHistoryShown::Everyone => Self::no_plays(strings),
            BridgeHistoryShown::Member { name } => {
                text!(strings, History, "No plays from %@", name).into_owned()
            }
        }
    }
}

fn local_date(date: civil::Date) -> Option<Date<Iso>> {
    Date::try_new_iso(i32::from(date.year()), date.month() as u8, date.day() as u8).ok()
}

fn civil_time(time: civil::Time) -> Option<Time> {
    Time::try_new(time.hour() as u8, time.minute() as u8, 0, 0).ok()
}
