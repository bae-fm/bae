//! The person's choices for how this computer serves a library that it keeps.

/// The networks devices connect on.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeServedNetwork {
    /// Every network the computer is on.
    Every,
    /// One network, by its interface's BSD name, such as `en0`.
    Interface { interface: String },
}

mirror_enum! {
    BridgeServedNetwork = bae_own_computer::ServedNetwork,
    into_core: pub(crate) fn,
    variants: { Every, Interface(interface) },
}

/// What came of an address typed as the computer's external one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeExternalAddressOutcome {
    Saved,
    /// The text is no address, and nothing was saved.
    NotAnAddress,
}
