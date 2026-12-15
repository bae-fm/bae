#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeDiscogsTokenStatus {
    NotConfigured,
    Valid,
    Unvalidated,
    Rejected,
}

mirror_enum! {
    BridgeDiscogsTokenStatus = bae_preferences::DiscogsTokenStatus,
    from_core: pub(crate) fn,
    variants: { NotConfigured, Valid, Unvalidated, Rejected },
}

/// What `save_discogs_token` did with a submitted key. The UI receives the
/// failure mode as a typed value, not a formatted string, so it can decide
/// whether to keep the draft (`Rejected`) or clear it. Desktop-only: the import
/// service that writes the key doesn't run on mobile.
#[cfg(desktop)]
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeDiscogsSaveOutcome {
    Valid,
    /// The key is stored but Discogs could not be reached to check it.
    Unvalidated,
    Rejected,
}

#[cfg(desktop)]
impl BridgeDiscogsSaveOutcome {
    pub(crate) fn from_core(check: bae_catalogs::providers::DiscogsCheck) -> Self {
        use bae_catalogs::providers::DiscogsCheck;
        match check {
            DiscogsCheck::Valid => Self::Valid,
            DiscogsCheck::Offline(_) => Self::Unvalidated,
            DiscogsCheck::Rejected => Self::Rejected,
        }
    }
}
