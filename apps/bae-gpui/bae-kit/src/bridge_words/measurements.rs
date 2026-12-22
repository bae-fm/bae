use std::borrow::Cow;

use bae_bridge_shared::{BridgeCountLabel, BridgeDurationUnits, BridgeMessage};
use icu_decimal::input::Decimal;

use super::BridgeText;
use crate::strings::{DesktopLocales, Strings};

/// Cache one label by its displayed value and the active locales.
pub struct ShownText<T> {
    rendered: Option<(T, DesktopLocales, String)>,
}

impl<T> Default for ShownText<T> {
    fn default() -> Self {
        Self { rendered: None }
    }
}

impl<T: PartialEq> ShownText<T> {
    pub fn text(
        &mut self,
        shown: Option<T>,
        strings: &Strings,
        render: impl FnOnce(&T, &Strings) -> String,
    ) -> &str {
        let Some(shown) = shown else { return "" };
        if !self
            .rendered
            .as_ref()
            .is_some_and(|(value, locales, _)| *value == shown && locales == strings.locales())
        {
            let text = render(&shown, strings);
            self.rendered = Some((shown, strings.locales().clone(), text));
        }
        &self.rendered.as_ref().expect("the shown value has text").2
    }
}

/// The rounded decimal size a file label shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShownFileSize {
    unit: FileSizeUnit,
    tenths: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FileSizeUnit {
    Bytes,
    Kilobytes,
    Megabytes,
    Gigabytes,
    Terabytes,
}

impl ShownFileSize {
    pub fn new(bytes: u64) -> Self {
        let bytes = u128::from(bytes);
        let mut divisor = 1;
        for unit in [
            FileSizeUnit::Bytes,
            FileSizeUnit::Kilobytes,
            FileSizeUnit::Megabytes,
            FileSizeUnit::Gigabytes,
            FileSizeUnit::Terabytes,
        ] {
            let tenths = (10 * bytes + divisor / 2) / divisor;
            if tenths < 10_000 || unit == FileSizeUnit::Terabytes {
                return Self {
                    unit,
                    tenths: u64::try_from(tenths).expect("the rounded size fits its unit"),
                };
            }
            divisor *= 1_000;
        }
        unreachable!("a size at the largest unit does not promote")
    }
}

impl BridgeText for ShownFileSize {
    fn text(&self, strings: &Strings) -> String {
        if self.unit == FileSizeUnit::Bytes {
            let bytes = i64::try_from(self.tenths / 10).expect("the bytes label shows below 1000");
            return text!(strings, Localizable, "%lld B", bytes).into_owned();
        }
        let number = strings.tenths(i128::from(self.tenths));
        match self.unit {
            FileSizeUnit::Bytes => unreachable!("bytes use the integer label"),
            FileSizeUnit::Kilobytes => text!(strings, Localizable, "%@ KB", number),
            FileSizeUnit::Megabytes => text!(strings, Localizable, "%@ MB", number),
            FileSizeUnit::Gigabytes => text!(strings, Localizable, "%@ GB", number),
            FileSizeUnit::Terabytes => text!(strings, Localizable, "%@ TB", number),
        }
        .into_owned()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShownBytesProgress {
    pub done: ShownFileSize,
    pub total: ShownFileSize,
}

impl ShownBytesProgress {
    pub fn new(done: u64, total: u64) -> Self {
        Self { done: ShownFileSize::new(done), total: ShownFileSize::new(total) }
    }
}

impl BridgeText for ShownBytesProgress {
    fn text(&self, strings: &Strings) -> String {
        text!(
            strings,
            Core,
            "core.download.bytes_progress",
            self.done.text(strings),
            self.total.text(strings)
        )
        .into_owned()
    }
}

pub fn transfer_throughput(bytes_per_second: Option<u64>, strings: &Strings) -> Option<String> {
    let rate = ShownFileSize::new(bytes_per_second.filter(|&rate| rate > 0)?).text(strings);
    Some(text!(strings, Core, "core.outbox.throughput", rate).into_owned())
}

pub fn percent_points(points: Option<u64>, strings: &Strings) -> String {
    points.map_or_else(String::new, |points| strings.percent(&Decimal::from(points)))
}

impl BridgeText for BridgeDurationUnits {
    fn text(&self, strings: &Strings) -> String {
        let hours_text = |hours| text!(strings, Core, "core.duration.hours", hours);
        let minutes_text = |minutes| text!(strings, Core, "core.duration.minutes", minutes);
        match *self {
            Self::HoursOnly { hours } => hours_text(hours),
            Self::MinutesOnly { minutes } => minutes_text(minutes),
            Self::HoursAndMinutes { hours, minutes } => text!(
                strings,
                Core,
                "core.duration.hours_minutes",
                hours_text(hours),
                minutes_text(minutes)
            ),
        }
        .into_owned()
    }
}

pub trait LocalizedLine {
    fn localized_line(&self, strings: &Strings) -> Cow<'static, str>;
}

impl LocalizedLine for BridgeMessage {
    fn localized_line(&self, strings: &Strings) -> Cow<'static, str> {
        strings.message(self)
    }
}

impl LocalizedLine for BridgeCountLabel {
    fn localized_line(&self, strings: &Strings) -> Cow<'static, str> {
        strings.count_label(self)
    }
}
