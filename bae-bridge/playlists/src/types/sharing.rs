//! Who a playlist is shared with.

/// Who sees a playlist: its owner alone, or everyone in the library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSharing {
    Private,
    Household,
}
mirror_enum! { BridgeSharing = bae_members::profiles::Sharing,
    from_core: pub(crate) fn, into_core: pub(crate) fn,
    variants: { Private, Household },
}
