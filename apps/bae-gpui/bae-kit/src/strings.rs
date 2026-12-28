//! Localized display text for the desktop UI.

mod direction;
mod duration_clock;
mod locales;
mod prefix;
mod system;

pub use dates::{DesktopTimeZone, HistoryWords};
pub use locales::{DesktopLocales, LocalePreferences};
pub use system::{system_locale_preferences, LocaleReadError};

use std::borrow::Cow;
use std::cell::{OnceCell, RefCell};
#[cfg(test)]
use std::collections::BTreeSet;
use std::collections::HashSet;
use std::fmt::Write;
use std::ops::Range;
use std::rc::Rc;

use bae_bridge_shared::{BridgeCountLabel, BridgeMessage};
use gpui::{App, AppContext as _, Entity};
use icu_collator::CollatorBorrowed;
use icu_decimal::{input::Decimal, options::GroupingStrategy, DecimalFormatter};
use icu_experimental::{
    dimension::percent::formatter::PercentFormatter,
    displaynames::multi::RegionDisplayNames,
    duration::{
        options::{BaseStyle, DurationFormatterOptions, FieldDisplay},
        Duration, DurationFormatter, ValidatedDurationFormatterOptions,
    },
};
use icu_list::ListFormatter;
use icu_locale::subtags::Region;
use icu_plurals::{PluralCategory, PluralRules};

use crate::diagnostics::AppBug;
use crate::text_direction::TextDirection;

#[macro_use]
mod catalog {
    include!(concat!(env!("OUT_DIR"), "/strings.rs"));
}

mod dates;

#[cfg(test)]
mod desktop_strings_tests;
#[cfg(test)]
mod text_direction_tests;

/// One argument supplied by the generated catalog macro.
#[doc(hidden)]
#[derive(Clone, Copy)]
pub enum Argument<'a> {
    Text(&'a str),
    Number(i128),
}

impl<'a> Argument<'a> {
    pub fn text(value: &'a impl AsRef<str>) -> Self {
        Self::Text(value.as_ref())
    }

    pub fn integer<T: Copy + Into<i128>>(value: &T) -> Self {
        Self::Number((*value).into())
    }

    pub fn signed<T: Copy + Into<i64>>(value: &T) -> Self {
        Self::Number(i128::from((*value).into()))
    }

    pub fn unsigned<T: Copy + Into<u64>>(value: &T) -> Self {
        Self::Number(i128::from((*value).into()))
    }

    fn from_bridge(kind: ArgumentKind, value: &'a str) -> Option<Self> {
        match kind {
            ArgumentKind::Text => Some(Self::Text(value)),
            ArgumentKind::Integer => value
                .parse::<i128>()
                .ok()
                .filter(|value| (i128::from(i64::MIN)..=i128::from(u64::MAX)).contains(value))
                .map(Self::Number),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ArgumentKind {
    Text,
    Integer,
}

enum Op {
    Text(Range<usize>),
    Slot(usize),
    Plural { slot: usize, cases: Range<usize> },
}

struct Case {
    category: PluralCategory,
    ops: Range<usize>,
}

type Signature = &'static [(&'static str, ArgumentKind)];
type CoreMessage = (&'static str, usize, Signature);

/// Reports a bad dynamic catalog lookup once even if a view renders it again.
#[derive(Clone)]
pub struct MessageBugs(Rc<MessageBugReports>);

struct MessageBugReports {
    report: Box<dyn Fn(AppBug)>,
    reported: RefCell<HashSet<(String, DynamicMessageBug)>>,
}

impl MessageBugs {
    pub fn new(report: impl Fn(AppBug) + 'static) -> Self {
        Self(Rc::new(MessageBugReports { report: Box::new(report), reported: RefCell::default() }))
    }

    fn report(&self, key: &str, bug: DynamicMessageBug) {
        if self.0.reported.borrow_mut().insert((key.to_owned(), bug.clone())) {
            let (detail, local_detail) = match bug {
                DynamicMessageBug::UnknownKey => {
                    ("The catalog has no message for a key", format!("{key:?}"))
                }
                DynamicMessageBug::Signature => {
                    ("The arguments for a message do not match the catalog", format!("{key:?}"))
                }
                DynamicMessageBug::Argument(name) => (
                    "A message's argument is absent or invalid",
                    format!("the argument {name:?} for {key:?}"),
                ),
                DynamicMessageBug::InvalidDate => {
                    ("A date is outside the supported dates", key.to_owned())
                }
                DynamicMessageBug::InvalidRegion(cause) => {
                    ("The app could not parse a country code", format!("{key:?} ({cause})"))
                }
                DynamicMessageBug::MissingRegionName => {
                    ("The locale has no name for a country code", format!("{key:?}"))
                }
            };
            (self.0.report)(AppBug::with_local_detail(detail, local_detail));
        }
    }
}

#[derive(Clone, PartialEq, Eq, Hash)]
enum DynamicMessageBug {
    UnknownKey,
    Signature,
    Argument(&'static str),
    InvalidDate,
    InvalidRegion(String),
    MissingRegionName,
}

pub struct Strings {
    locales: DesktopLocales,
    /// The direction the translation reads in.
    direction: TextDirection,
    numbers: DecimalFormatter,
    ungrouped: DecimalFormatter,
    percent: PercentFormatter<DecimalFormatter>,
    plurals: PluralRules,
    list: ListFormatter,
    list_or: ListFormatter,
    names: OnceCell<CollatorBorrowed<'static>>,
    regions: RegionDisplayNames,
    long_duration: DurationFormatter,
    duration_clock: duration_clock::DurationClock,
    zero_wait: String,
    dates: dates::DateFormats,
    bugs: MessageBugs,
}

impl Strings {
    pub fn new(locales: DesktopLocales, bugs: MessageBugs) -> Self {
        let translation = locales
            .translation()
            .parse::<icu_locale::Locale>()
            .expect("catalog translation tags are valid locales");
        let plurals = PluralRules::try_new_cardinal(translation.clone().into())
            .expect("ICU compiled data covers catalog plural rules");
        let list = ListFormatter::try_new_and(translation.clone().into(), Default::default())
            .expect("ICU compiled data covers list formatting");
        let list_or = ListFormatter::try_new_or(translation.clone().into(), Default::default())
            .expect("ICU compiled data covers disjunction formatting");
        let regions = RegionDisplayNames::try_new(translation.into(), Default::default())
            .expect("ICU compiled data covers region names");
        let numbers = DecimalFormatter::try_new(locales.numbers.clone().into(), Default::default())
            .expect("ICU compiled data covers decimal formatting");
        let ungrouped = DecimalFormatter::try_new(
            locales.numbers.clone().into(),
            GroupingStrategy::Never.into(),
        )
        .expect("ICU compiled data covers ungrouped decimals");
        let percent = PercentFormatter::try_new(locales.numbers.clone().into(), Default::default())
            .expect("ICU compiled data covers percent formatting");
        let mut duration_options = DurationFormatterOptions::default();
        duration_options.base = BaseStyle::Long;
        let duration_formatter = |options| {
            let options = ValidatedDurationFormatterOptions::validate(options)
                .expect("the wait uses valid duration options");
            DurationFormatter::try_new(locales.time.clone().into(), options)
                .expect("ICU compiled data covers duration formatting")
        };
        let long_duration = duration_formatter(duration_options);
        duration_options.second_visibility = Some(FieldDisplay::Always);
        let zero_wait =
            duration_formatter(duration_options).format(&Duration::default()).to_string();
        let dates = dates::DateFormats::new(locales.time.clone());
        let duration_clock = duration_clock::DurationClock::new(&locales.time);
        let direction = TextDirection::of_language(locales.translation());
        Self {
            locales,
            direction,
            numbers,
            ungrouped,
            percent,
            plurals,
            list,
            list_or,
            names: OnceCell::new(),
            regions,
            long_duration,
            duration_clock,
            zero_wait,
            dates,
            bugs,
        }
    }

    pub fn locales(&self) -> &DesktopLocales {
        &self.locales
    }

    /// Lays the app's windows out from the side that the translation reads from.
    pub fn set_layout_direction(&self, cx: &mut App) {
        cx.set_layout_direction(TextDirection::translated(self).layout_direction());
    }

    /// The strings as the entity that the app's views read, with the app's windows laid out
    /// from the side that the translation reads from.
    pub fn into_entity(self, cx: &mut App) -> Entity<Self> {
        self.set_layout_direction(cx);
        cx.new(|_| self)
    }

    /// Compares names in the system's collation order.
    pub fn compare_names(&self, left: &str, right: &str) -> std::cmp::Ordering {
        self.names
            .get_or_init(|| {
                CollatorBorrowed::try_new(
                    self.locales.name_order.clone().into(),
                    Default::default(),
                )
                .expect("ICU compiled data covers collation")
            })
            .compare(left, right)
    }

    /// The direction the translation reads in.
    pub(crate) fn direction(&self) -> TextDirection {
        self.direction
    }

    /// The formatter of a list whose names are written apart, as a run each.
    pub(crate) fn list(&self) -> &ListFormatter {
        &self.list
    }

    pub(crate) fn tenths(&self, value: i128) -> String {
        let mut value = Decimal::from(value);
        value.multiply_pow10(-1);
        value.trim_end();
        self.numbers.format(&value).to_string()
    }

    /// A count as the language writes it, its thousands grouped.
    pub fn integer(&self, value: i128) -> String {
        self.numbers.format(&Decimal::from(value)).to_string()
    }

    pub fn ungrouped_integer(&self, value: i128) -> String {
        self.ungrouped.format(&Decimal::from(value)).to_string()
    }

    /// Numbers from 0 to `up_to` that measure for the rest of them in a tabular font: one for
    /// each plural form that the numbers of each count of digits take.
    pub(crate) fn numbers_to_measure(&self, up_to: u64) -> Vec<u64> {
        let mut numbers = Vec::new();
        for zeros in 0..=up_to.checked_ilog10().unwrap_or(0) {
            let first = if zeros == 0 { 0 } else { 10_u64.pow(zeros) };
            let last = first.max(1).saturating_mul(10) - 1;
            let mut forms = Vec::new();
            // A whole number's plural form depends on its last two digits, apart from the
            // smallest numbers and round millions, so the first 100 of a count of digits take
            // each of its forms.
            for number in first..=up_to.min(last).min(first + 99) {
                let form = self.plurals.category_for(&Decimal::from(number));
                if !forms.contains(&form) {
                    forms.push(form);
                    numbers.push(number);
                }
            }
        }
        numbers
    }

    pub fn zero_digit(&self) -> String {
        self.ungrouped_integer(0)
    }

    pub(crate) fn percent(&self, points: &Decimal) -> String {
        self.percent.format(points).to_string()
    }

    pub(crate) fn region(&self, code: &str) -> Cow<'_, str> {
        let region = code
            .parse::<Region>()
            .map_err(|error| DynamicMessageBug::InvalidRegion(error.to_string()))
            .and_then(|region| self.regions.of(region).ok_or(DynamicMessageBug::MissingRegionName));
        match region {
            Ok(name) => Cow::Borrowed(name),
            Err(bug) => {
                self.bugs.report(code, bug);
                text!(self, Core, "core.error.category.internal")
            }
        }
    }

    pub(crate) fn wait_duration(&self, seconds: u64) -> String {
        if seconds == 0 {
            return self.zero_wait.clone();
        }
        self.long_duration
            .format(&Duration {
                hours: seconds / 3_600,
                minutes: seconds / 60 % 60,
                seconds: seconds % 60,
                ..Duration::default()
            })
            .to_string()
    }

    pub(crate) fn core(&self, key: &str, args: &[(&str, Argument<'_>)]) -> Cow<'static, str> {
        self.dynamic(key, |signature| {
            if signature.len() != args.len() {
                return Err(DynamicMessageBug::Signature);
            }
            signature
                .iter()
                .map(|&(name, kind)| {
                    let (_, value) = args
                        .iter()
                        .find(|(argument, _)| *argument == name)
                        .ok_or(DynamicMessageBug::Argument(name))?;
                    match (kind, value) {
                        (ArgumentKind::Text, Argument::Text(_))
                        | (ArgumentKind::Integer, Argument::Number(_)) => Ok(*value),
                        _ => Err(DynamicMessageBug::Argument(name)),
                    }
                })
                .collect::<Result<Vec<_>, _>>()
        })
    }

    fn core_message(key: &str) -> Option<CoreMessage> {
        let index = catalog::CORE_IDS.binary_search_by_key(&key, |entry| entry.0).ok()?;
        Some(catalog::CORE_IDS[index])
    }

    pub(crate) fn credit_join(&self, key: &str) -> Option<Vec<CreditJoinPart>> {
        let Some((_, message, signature)) = Self::core_message(key) else {
            self.bugs.report(key, DynamicMessageBug::UnknownKey);
            return None;
        };
        let ops = &catalog::OPS[catalog::MESSAGES[message][self.locales.translation].clone()];
        let parts = ops
            .iter()
            .map(|op| match op {
                Op::Text(span) => Some(CreditJoinPart::Literal(&catalog::TEXT[span.clone()])),
                Op::Slot(slot) => match signature[*slot] {
                    ("before", ArgumentKind::Text) => Some(CreditJoinPart::Before),
                    ("after", ArgumentKind::Text) => Some(CreditJoinPart::After),
                    _ => None,
                },
                Op::Plural { .. } => None,
            })
            .collect::<Option<Vec<_>>>();
        match parts {
            Some(parts)
                if parts.iter().filter(|part| matches!(part, CreditJoinPart::Before)).count()
                    == 1
                    && parts
                        .iter()
                        .filter(|part| matches!(part, CreditJoinPart::After))
                        .count()
                        == 1 =>
            {
                Some(parts)
            }
            _ => {
                self.bugs.report(key, DynamicMessageBug::Signature);
                None
            }
        }
    }

    pub fn refresh(&mut self, locales: DesktopLocales, cx: &mut gpui::Context<Self>) {
        if self.locales != locales {
            *self = Self::new(locales, self.bugs.clone());
            self.set_layout_direction(cx);
            cx.notify();
        }
    }

    pub fn message(&self, message: &BridgeMessage) -> Cow<'static, str> {
        self.dynamic(&message.key, |signature| {
            if signature.len() != message.args.len() {
                return Err(DynamicMessageBug::Signature);
            }
            signature
                .iter()
                .map(|&(name, kind)| {
                    message
                        .args
                        .iter()
                        .find(|arg| arg.name == name)
                        .and_then(|arg| Argument::from_bridge(kind, &arg.value))
                        .ok_or(DynamicMessageBug::Argument(name))
                })
                .collect::<Result<Vec<_>, _>>()
        })
    }

    pub fn count_label(&self, label: &BridgeCountLabel) -> Cow<'static, str> {
        self.dynamic(&label.key, |signature| {
            if signature == [("count", ArgumentKind::Integer)] {
                Ok([Argument::Number(label.count.into())])
            } else {
                Err(DynamicMessageBug::Signature)
            }
        })
    }

    fn dynamic<'a, Args: AsRef<[Argument<'a>]>>(
        &self,
        key: &str,
        bind: impl FnOnce(Signature) -> Result<Args, DynamicMessageBug>,
    ) -> Cow<'static, str> {
        let resolved = match Self::core_message(key) {
            Some((_, message, signature)) => {
                bind(signature).map(|args| self.render(message, args.as_ref()))
            }
            None => Err(DynamicMessageBug::UnknownKey),
        };
        match resolved {
            Ok(text) => text,
            Err(bug) => {
                self.bugs.report(key, bug);
                text!(self, Core, "core.error.category.internal")
            }
        }
    }

    /// The plural categories `message` has a form for in the current translation.
    #[cfg(test)]
    pub(crate) fn plural_categories(&self, message: usize) -> BTreeSet<PluralCategory> {
        catalog::OPS[catalog::MESSAGES[message][self.locales.translation].clone()]
            .iter()
            .filter_map(|op| match op {
                Op::Plural { cases, .. } => Some(&catalog::CASES[cases.clone()]),
                Op::Text(_) | Op::Slot(_) => None,
            })
            .flatten()
            .map(|case| case.category)
            .collect()
    }

    #[doc(hidden)]
    pub fn render(&self, message: usize, args: &[Argument<'_>]) -> Cow<'static, str> {
        let ops = &catalog::OPS[catalog::MESSAGES[message][self.locales.translation].clone()];
        if let [Op::Text(text)] = ops {
            return self.directed(Cow::Borrowed(&catalog::TEXT[text.clone()]), false);
        }
        let mut result = String::new();
        let isolates = self.append(&mut result, ops, args);
        self.directed(Cow::Owned(result), isolates)
    }

    /// Writes `ops` to `result` and says whether an argument among them is isolated.
    fn append(&self, result: &mut String, ops: &[Op], args: &[Argument<'_>]) -> bool {
        let mut isolates = false;
        for op in ops {
            match op {
                Op::Text(text) => result.push_str(&catalog::TEXT[text.clone()]),
                Op::Slot(slot) => match args[*slot] {
                    Argument::Text(text) => {
                        let argument = self.argument(text);
                        isolates |= matches!(argument, Cow::Owned(_));
                        result.push_str(&argument);
                    }
                    Argument::Number(number) => {
                        write!(result, "{}", self.numbers.format(&Decimal::from(number)))
                            .expect("writing to a String cannot fail")
                    }
                },
                Op::Plural { slot, cases } => {
                    let Argument::Number(number) = args[*slot] else {
                        unreachable!("the catalog validates plural operands");
                    };
                    let category = self.plurals.category_for(&Decimal::from(number));
                    let cases = &catalog::CASES[cases.clone()];
                    let case = cases
                        .iter()
                        .find(|case| case.category == category)
                        .or_else(|| {
                            cases.iter().find(|case| case.category == PluralCategory::Other)
                        })
                        .expect("the catalog validates the other plural case");
                    isolates |= self.append(result, &catalog::OPS[case.ops.clone()], args);
                }
            }
        }
        isolates
    }
}

pub(crate) enum CreditJoinPart {
    Before,
    After,
    Literal(&'static str),
}

#[cfg(any(test, debug_assertions))]
pub fn shipped_locales() -> &'static [&'static str] {
    &catalog::LOCALES
}

/// Gives `$each` each shipped locale as `test_name: "locale"`, for the tests it makes of each,
/// and adds the test that fails when this table and the shipped locales differ. As
/// `shipped_locale_tests!(check name)`, makes one test for each locale, named after it, that
/// calls `name` with the locale.
#[cfg(any(test, feature = "test-utils"))]
#[macro_export]
macro_rules! shipped_locale_tests {
    (check $check:ident) => {
        $crate::shipped_locale_tests! { @with (check $check) }
    };
    ($each:ident) => {
        $crate::shipped_locale_tests! { @with $each }
    };
    (@with $each:tt) => {
        $crate::shipped_locale_tests! { @table $each,
            ar: "ar", bg: "bg", cs: "cs", da: "da", de: "de", el: "el", en: "en",
            es: "es", fi: "fi", fr: "fr", he: "he", hr: "hr", hu: "hu", it: "it",
            ja: "ja", ko: "ko", nb: "nb", nl: "nl", pl: "pl", pt_br: "pt-BR",
            pt_pt: "pt-PT", ro: "ro", sk: "sk", sv: "sv", tr: "tr", uk: "uk",
            zh_hans: "zh-Hans", zh_hant: "zh-Hant"
        }
    };
    (@table $each:tt, $($test:ident: $locale:literal),+) => {
        $crate::shipped_locale_tests! { @each $each, $($test: $locale),+ }

        #[test]
        fn covers_shipped_locales() {
            let mut tested = [$($locale),+];
            tested.sort_unstable();
            let mut shipped = $crate::strings::shipped_locales().to_vec();
            shipped.sort_unstable();
            assert_eq!(tested.as_slice(), shipped.as_slice());
        }
    };
    (@each (check $check:ident), $($test:ident: $locale:literal),+) => {
        $(
            #[test]
            fn $test() {
                $check($locale);
            }
        )+
    };
    (@each $each:ident, $($test:ident: $locale:literal),+) => {
        $each! { $($test: $locale),+ }
    };
}
