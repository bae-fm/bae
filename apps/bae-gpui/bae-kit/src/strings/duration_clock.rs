use bae_bridge_shared::BridgeDurationClock;
use icu_decimal::{input::Decimal, DecimalFormatter};
use icu_experimental::duration::{
    options::{BaseStyle, DurationFormatterOptions, FieldDisplay, HourStyle, MinuteStyle},
    Duration, DurationFormatter, DurationSign, ValidatedDurationFormatterOptions,
};
use icu_locale::Locale;

use super::Strings;

pub(super) struct DurationClock {
    with_hours: DurationFormatter,
    without_hours: DurationFormatter,
    negative_zero: String,
}

impl DurationClock {
    pub(super) fn new(locale: &Locale) -> Self {
        let mut options = DurationFormatterOptions::default();
        options.base = BaseStyle::Digital;
        options.minute_visibility = Some(FieldDisplay::Always);
        options.second_visibility = Some(FieldDisplay::Always);
        let formatter = |options| {
            DurationFormatter::try_new(
                locale.clone().into(),
                ValidatedDurationFormatterOptions::validate(options)
                    .expect("clock fields have valid styles"),
            )
            .expect("ICU compiled data covers digital durations")
        };
        options.hour_visibility = Some(FieldDisplay::Always);
        let with_hours = formatter(options);
        options.hour = Some(HourStyle::Short);
        options.hour_visibility = Some(FieldDisplay::Auto);
        options.minute = Some(MinuteStyle::Numeric);
        let without_hours = formatter(options);
        // ICU duration formatting removes the sign at zero. The bridge keeps it for countdowns.
        let digits = DecimalFormatter::try_new(locale.clone().into(), Default::default())
            .expect("ICU compiled data covers clock digits");
        let zero = Decimal::from(0);
        let unsigned = digits.format(&zero).to_string();
        let signed_zero = "-0".parse::<Decimal>().expect("a signed zero");
        let signed = digits.format(&signed_zero).to_string();
        let negative_zero =
            without_hours.format(&Duration::default()).to_string().replacen(&unsigned, &signed, 1);
        Self { with_hours, without_hours, negative_zero }
    }
}

impl Strings {
    pub fn widest_duration_clock(&self, counts_down: bool) -> String {
        self.desktop_duration(BridgeDurationClock {
            negative: counts_down,
            hours: Some(999),
            minutes: 59,
            seconds: 59,
        })
    }

    pub fn desktop_duration(&self, clock: BridgeDurationClock) -> String {
        if clock.negative && clock.hours.is_none() && clock.minutes == 0 && clock.seconds == 0 {
            return self.duration_clock.negative_zero.clone();
        }
        let formatter = if clock.hours.is_some() {
            &self.duration_clock.with_hours
        } else {
            &self.duration_clock.without_hours
        };
        let duration = Duration {
            sign: if clock.negative { DurationSign::Negative } else { DurationSign::Positive },
            hours: clock.hours.unwrap_or(0),
            minutes: clock.minutes.into(),
            seconds: clock.seconds.into(),
            ..Duration::default()
        };
        formatter.format(&duration).to_string()
    }
}
