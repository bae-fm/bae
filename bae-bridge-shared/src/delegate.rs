//! The macros that write an area service's calls to one of the library's
//! parts: each service holds the open library as its `library` field.

// Each delegate macro takes the method's attributes, such as its `cfg`,
// first: rustc keeps no trace of a `cfg` on a macro's call, and the typed
// lints tell test code by the `cfg` on the method.
#[macro_export]
macro_rules! delegate_sync {
    ($(#[$meta:meta])* $field:ident, $name:ident => $target:ident($($arg:ident: $ty:ty),* $(,)?) -> $ret:ty) => {
        $(#[$meta])*
        pub fn $name(&self, $($arg: $ty),*) -> $ret {
            self.library.$field().$target($($arg),*)
        }
    };
}

/// A live query of one of the library's parts, as a surface pulls its values.
#[macro_export]
macro_rules! delegate_values_of {
    ($(#[$meta:meta])* $field:ident, $name:ident => $target:ident($($arg:ident: $ty:ty),* $(,)?) -> $value:ty) => {
        $(#[$meta])*
        pub fn $name(&self, $($arg: $ty),*) -> bae_store::live_query::LiveValues<$value> {
            self.library.manager().values_until_closed(self.library.$field().$target($($arg),*))
        }
    };
}

#[macro_export]
macro_rules! delegate_async {
    ($(#[$meta:meta])* $field:ident, $name:ident => $target:ident($($arg:ident: $ty:ty),* $(,)?) -> $ret:ty) => {
        $(#[$meta])*
        pub async fn $name(&self, $($arg: $ty),*) -> $ret {
            self.library.$field().$target($($arg),*).await
        }
    };
}

/// A call to one of the library's parts, its failure told as a library error.
#[macro_export]
macro_rules! delegate_lib {
    ($(#[$meta:meta])* $field:ident, $name:ident => $target:ident($($arg:ident: $ty:ty),* $(,)?) -> $ok:ty) => {
        $(#[$meta])*
        pub async fn $name(&self, $($arg: $ty),*) -> Result<$ok, bae_app_base::LibraryError> {
            Ok(self.library.$field().$target($($arg),*).await?)
        }
    };
}
