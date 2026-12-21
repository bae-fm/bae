//! Localized display text for the desktop UI.

mod locales;
mod system;

pub use locales::{DesktopLocales, LocalePreferences};
pub use system::{system_locale_preferences, LocaleReadError};

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashSet;
use std::fmt::Write;
use std::ops::Range;
use std::rc::Rc;

use bae_bridge_shared::{BridgeCountLabel, BridgeMessage};
use icu_decimal::{input::Decimal, DecimalFormatter};
use icu_plurals::{PluralCategory, PluralRules};

#[macro_use]
mod catalog {
    include!(concat!(env!("OUT_DIR"), "/strings.rs"));
}

#[cfg(test)]
mod desktop_strings_tests;

/// One argument supplied by the generated catalog macro.
#[doc(hidden)]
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
    report: Box<dyn Fn(&str)>,
    reported: RefCell<HashSet<(String, DynamicMessageBug)>>,
}

impl MessageBugs {
    pub fn new(report: impl Fn(&str) + 'static) -> Self {
        Self(Rc::new(MessageBugReports { report: Box::new(report), reported: RefCell::default() }))
    }

    fn report(&self, key: &str, bug: DynamicMessageBug) {
        if self.0.reported.borrow_mut().insert((key.to_owned(), bug)) {
            let detail = match bug {
                DynamicMessageBug::UnknownKey => format!("The catalog has no message for {key:?}"),
                DynamicMessageBug::Signature => {
                    format!("The arguments for {key:?} do not match the catalog")
                }
                DynamicMessageBug::Argument(name) => {
                    format!("The argument {name:?} for {key:?} is absent or invalid")
                }
            };
            (self.0.report)(&detail);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum DynamicMessageBug {
    UnknownKey,
    Signature,
    Argument(&'static str),
}

pub struct Strings {
    locales: DesktopLocales,
    numbers: DecimalFormatter,
    plurals: PluralRules,
    bugs: MessageBugs,
}

impl Strings {
    pub fn new(locales: DesktopLocales, bugs: MessageBugs) -> Self {
        let translation = locales
            .translation()
            .parse::<icu_locale::Locale>()
            .expect("catalog translation tags are valid locales");
        let plurals = PluralRules::try_new_cardinal(translation.into())
            .expect("ICU compiled data covers catalog plural rules");
        let numbers = DecimalFormatter::try_new(locales.numbers.clone().into(), Default::default())
            .expect("ICU compiled data covers decimal formatting");
        Self { locales, numbers, plurals, bugs }
    }

    pub fn refresh(&mut self, locales: DesktopLocales, cx: &mut gpui::Context<Self>) {
        if self.locales != locales {
            *self = Self::new(locales, self.bugs.clone());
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
        let resolved = match catalog::CORE_IDS.binary_search_by_key(&key, |entry| entry.0) {
            Ok(index) => {
                let (_, message, signature) = catalog::CORE_IDS[index];
                bind(signature).map(|args| self.render(message, args.as_ref()))
            }
            Err(_insertion_index) => Err(DynamicMessageBug::UnknownKey),
        };
        match resolved {
            Ok(text) => text,
            Err(bug) => {
                self.bugs.report(key, bug);
                text!(self, Core, "core.error.category.internal")
            }
        }
    }

    #[doc(hidden)]
    pub fn render(&self, message: usize, args: &[Argument<'_>]) -> Cow<'static, str> {
        let ops = &catalog::OPS[catalog::MESSAGES[message][self.locales.translation].clone()];
        if let [Op::Text(text)] = ops {
            return Cow::Borrowed(&catalog::TEXT[text.clone()]);
        }
        let mut result = String::new();
        self.append(&mut result, ops, args);
        Cow::Owned(result)
    }

    fn append(&self, result: &mut String, ops: &[Op], args: &[Argument<'_>]) {
        for op in ops {
            match op {
                Op::Text(text) => result.push_str(&catalog::TEXT[text.clone()]),
                Op::Slot(slot) => match args[*slot] {
                    Argument::Text(text) => result.push_str(text),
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
                    self.append(result, &catalog::OPS[case.ops.clone()], args);
                }
            }
        }
    }
}
