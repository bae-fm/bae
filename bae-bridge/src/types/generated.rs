//! The records that the screens' reads generate, declared for uniffi. Each
//! crate whose reads declare records passes them here through its records
//! macro, and `remote_records!` declares each one remote under its own name,
//! so nobody writes a record's bridge copy by hand.

/// Declares each record that a crate's records macro passes as a uniffi
/// remote record, and brings its name into this module. The macro gets each
/// record's path, such as `$crate::album::detail::BridgeAlbumReleaseChoices`,
/// and splits off its last segment, which uniffi's declaration needs.
macro_rules! remote_records {
    ($($root:tt $(:: $segment:ident)+ { $($field:ident: $ty:ty),* $(,)? })*) => {
        $(remote_records!(@split [$root] [$($segment)+] { $($field: $ty),* });)*
    };
    (@split [$($path:tt)*] [$name:ident] $fields:tt) => {
        remote_records!(@declare [$($path)*] $name $fields);
    };
    (@split [$($path:tt)*] [$module:ident $($rest:ident)+] $fields:tt) => {
        remote_records!(@split [$($path)* :: $module] [$($rest)+] $fields);
    };
    (@declare [$($path:tt)*] $name:ident { $($field:ident: $ty:ty),* }) => {
        pub use $($path)* :: $name;

        #[uniffi::remote(Record)]
        pub struct $name {
            $(pub $field: $ty,)*
        }
    };
}

bae_views::bae_views_records!(remote_records);
bae_bridge_records!(remote_records);
