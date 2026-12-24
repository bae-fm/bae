//! Why a catalog did not answer a lookup, and the lines that say so.

/// Why a catalog did not answer a lookup; the UI resolves its line through
/// `bridge_lookup_failure_key`. Mirrors `bae_diagnostics::LookupFailure`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeLookupFailure {
    /// No HTTP response.
    Network,
    /// An HTTP error response, with its status where one was seen.
    Provider {
        status: Option<u16>,
    },
    Timeout,
}

mirror_enum! {
    BridgeLookupFailure = bae_diagnostics::LookupFailure,
    from_core: pub fn,
    into_core: pub fn,
    variants: {
        Network,
        Provider { status },
        Timeout,
    },
}

/// Localization key for a lookup failure's line.
#[uniffi::export]
pub fn bridge_lookup_failure_key(failure: BridgeLookupFailure) -> String {
    match failure {
        BridgeLookupFailure::Network => "core.lookup.failure.network",
        BridgeLookupFailure::Provider { status: Some(_) } => "core.lookup.failure.provider",
        BridgeLookupFailure::Provider { status: None } => "core.lookup.failure.provider_unknown",
        BridgeLookupFailure::Timeout => "core.lookup.failure.timeout",
    }
    .to_string()
}

/// Localization key for the line that names a catalog (`{catalog}`) and says
/// how it failed. The line states no HTTP status.
#[uniffi::export]
pub fn bridge_catalog_failure_key(failure: BridgeLookupFailure) -> String {
    failure.catalog_key().to_string()
}

impl BridgeLookupFailure {
    pub(crate) fn catalog_key(&self) -> &'static str {
        match self {
            Self::Network => "core.lookup.catalog_failure.network",
            Self::Provider { .. } => "core.lookup.catalog_failure.provider",
            Self::Timeout => "core.lookup.catalog_failure.timeout",
        }
    }
}
