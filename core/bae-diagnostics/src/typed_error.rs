//! What a bug's report says of its error: typed fields, none of which can
//! hold the error's text. The text stays in the device's log.

use std::fmt;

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
    ($error:expr, $type:ty { $($(#[$only:meta])* $variant:ident),+ $(,)? }) => {{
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
        }
    }};
    ($error:expr, $type:ty { $($(#[$only:meta])* $variant:ident),+ $(,)? } else unlisted) => {{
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
            _ => $crate::ErrorKind::from_code(concat!(stringify!($type), "::unlisted")),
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
    kinds: Vec<ErrorKind>,
    values: Vec<(&'static str, String)>,
}

impl ErrorFields {
    /// The fields that `error` gives.
    pub fn of<E: TypedError + ?Sized>(error: &E) -> Self {
        let mut fields = Self::default();
        error.record(&mut fields);
        fields
    }

    /// Add the next kind of the chain: the error's own, then its causes'.
    pub fn kind(&mut self, kind: ErrorKind) {
        self.kinds.push(kind);
    }

    /// Record a field. A name that has a value keeps it, so the outermost
    /// error's value wins. Only a [`TelemetryValue`] can be a field.
    pub fn set(&mut self, name: &'static str, value: &impl TelemetryValue) {
        if self.values.iter().any(|(recorded, _)| *recorded == name) {
            return;
        }
        let value = match value.record() {
            serde_json::Value::String(text) => text,
            other => other.to_string(),
        };
        self.values.push((name, value));
    }

    /// Each field's name and value as text: `kind`, the chain of kinds, then
    /// the others as they were recorded.
    pub fn iter(&self) -> impl Iterator<Item = (&'static str, String)> + '_ {
        let kind = (!self.kinds.is_empty()).then(|| {
            let names: Vec<_> = self.kinds.iter().map(|kind| kind.0).collect();
            ("kind", names.join(" > "))
        });
        kind.into_iter().chain(self.values.iter().cloned())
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
