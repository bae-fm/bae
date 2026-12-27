//! What a bug's report says of its error: typed fields, none of which can
//! hold the error's text. The text stays in the device's log.

use std::{borrow::Cow, fmt};

use crate::TelemetryValue;

/// An error that a bug's report describes in typed fields.
pub trait TypedError: fmt::Display {
    /// Add this error's kind and codes to `fields`, then its cause's.
    fn record(&self, fields: &mut ErrorFields);
}

/// The name of an error's type, and of its variant when it is an enum, which
/// [`error_kind!`](crate::error_kind) reads from the code. The name doesn't
/// come from `Debug`, which prints a variant's values with its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ErrorKind(&'static str);

impl ErrorKind {
    /// What [`error_kind!`](crate::error_kind) makes its names with.
    #[doc(hidden)]
    pub const fn from_code(name: &'static str) -> Self {
        Self(name)
    }
}

/// The [`ErrorKind`] of an error.
///
/// A variant that only some builds have takes the same `#[cfg(...)]` here.
///
/// `error_kind!(error, Type { A, B })` matches every variant by name, so a
/// variant the list lacks fails the build. For an enum of another library
/// marked non-exhaustive, `error_kind!(error, Type { A, B } else unlisted)`
/// names a variant the list lacks `Type::unlisted`. `error_kind!(name Type)`
/// names a type that is no enum, or `error_kind!(name Type::Variant)` one
/// variant of an enum with type parameters, in a match that lists them all.
#[macro_export]
macro_rules! error_kind {
    (name $type:ty) => {
        $crate::ErrorKind::from_code(stringify!($type))
    };
    (
        $error:expr,
        $type:ty { $($(#[$only:meta])* $variant:ident),+ $(,)? } $(else $unlisted:ident)?
    ) => {{
        type Kinds = $type;
        match $error {
            $(
                $(#[$only])*
                Kinds::$variant { .. } => $crate::ErrorKind::from_code(concat!(
                    stringify!($type),
                    "::",
                    stringify!($variant)
                )),
            )+
            $(_ => $crate::ErrorKind::from_code(concat!(
                stringify!($type),
                "::",
                stringify!($unlisted)
            )),)?
        }
    }};
}

/// [`TypedError`] for an error that has no code and no cause, so its kind is
/// all a report says of it: `kind_only_error!(Type { A, B })` for an enum, and
/// `kind_only_error!(name Type)` for a type that is no enum.
#[macro_export]
macro_rules! kind_only_error {
    (name $type:ty) => {
        impl $crate::TypedError for $type {
            fn record(&self, fields: &mut $crate::ErrorFields) {
                fields.kind($crate::error_kind!(name $type));
            }
        }
    };
    ($type:ty { $($variant:ident),+ $(,)? }) => {
        impl $crate::TypedError for $type {
            fn record(&self, fields: &mut $crate::ErrorFields) {
                fields.kind($crate::error_kind!(self, $type { $($variant),+ }));
            }
        }
    };
}

/// The fields of one bug's report.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ErrorFields {
    /// The error and each typed cause, outermost first.
    kinds: Vec<Cow<'static, str>>,
    values: Vec<(Cow<'static, str>, String)>,
    /// Whether the error, or a cause of it, is a full disk. No field of the
    /// report says so: a full disk sends none.
    full_disk: bool,
}

impl ErrorFields {
    /// The fields that `error` gives.
    pub fn of<E: TypedError + ?Sized>(error: &E) -> Self {
        let mut fields = Self::default();
        error.record(&mut fields);
        fields
    }

    /// Whether the failure is a full disk: the error, or a cause of it, is a
    /// write that found no space left.
    pub fn is_full_disk(&self) -> bool {
        self.full_disk
    }

    /// Record that the error being recorded is a full disk.
    pub(crate) fn mark_full_disk(&mut self) {
        self.full_disk = true;
    }

    /// Add the next kind of the chain: the error's own, then its causes'.
    pub fn kind(&mut self, kind: ErrorKind) {
        self.kinds.push(Cow::Borrowed(kind.0));
    }

    /// Record a field. A name that has a value keeps it, so the outermost
    /// error's value wins. Only a [`TelemetryValue`] can be a field.
    pub fn set(&mut self, name: &'static str, value: &impl TelemetryValue) {
        let value = match value.record() {
            serde_json::Value::String(text) => text,
            other => other.to_string(),
        };
        self.keep(Cow::Borrowed(name), value);
    }

    /// Add one field that core recorded and handed an app as text, which the
    /// app reports back: `kind` adds its chain of kinds, and another name
    /// keeps its value as [`Self::set`] does. Text from anywhere else is no
    /// field.
    pub fn carry(&mut self, name: &str, value: &str) {
        if name == "kind" {
            self.kinds.push(Cow::Owned(value.to_string()));
        } else {
            self.keep(Cow::Owned(name.to_string()), value.to_string());
        }
    }

    fn keep(&mut self, name: Cow<'static, str>, value: String) {
        if !self.values.iter().any(|(recorded, _)| *recorded == name) {
            self.values.push((name, value));
        }
    }

    /// Each field's name and value as text: `kind`, the chain of kinds, then
    /// the others as they were recorded.
    pub fn iter(&self) -> impl Iterator<Item = (&str, String)> + '_ {
        let kind = (!self.kinds.is_empty()).then(|| ("kind", self.kinds.join(" > ")));
        let values = self.values.iter().map(|(name, value)| (name.as_ref(), value.clone()));
        kind.into_iter().chain(values)
    }

    /// The fields that core's code recorded, under the names its code gave
    /// them, for a test that keeps them past the report. A field carried back
    /// from an app has no such name.
    #[cfg(any(test, feature = "recording-bug-reporter"))]
    pub fn recorded(&self) -> Vec<(&'static str, String)> {
        let name = |name: &str| match self.values.iter().find(|(kept, _)| kept == name) {
            Some((Cow::Borrowed(name), _)) => *name,
            None if name == "kind" => "kind",
            _ => panic!("a test reads a carried field: {name}"),
        };
        self.iter().map(|(field, value)| (name(field), value)).collect()
    }
}

/// The system error number that says a disk is full: ERROR_DISK_FULL on
/// Windows and ENOSPC elsewhere, for a test that makes such an error.
#[cfg(any(test, feature = "test-utils"))]
pub const FULL_DISK_SYSTEM_ERROR: i32 = if cfg!(windows) { 112 } else { 28 };

/// An error of a type with no [`TypedError`], such as one of coven's: a report
/// of it has the fields of the first error in its chain that has them.
pub struct ByCause<T>(pub T);

impl<T: fmt::Display> fmt::Display for ByCause<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl<T: std::error::Error + 'static> TypedError for ByCause<&T> {
    fn record(&self, fields: &mut ErrorFields) {
        fields.cause(self.0);
    }
}

/// Text that stays on the device, such as bae's own account of what broke: a
/// report of it has no field.
pub struct LocalDetail<T>(pub T);

impl<T: fmt::Display> fmt::Display for LocalDetail<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl<T: fmt::Display> TypedError for LocalDetail<T> {
    fn record(&self, _fields: &mut ErrorFields) {}
}
