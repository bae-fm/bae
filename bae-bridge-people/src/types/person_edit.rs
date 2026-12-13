//! What a person changes about an artist from its page.

/// Which artist's name a merge keeps.
#[derive(Debug, Clone, Copy, uniffi::Enum)]
pub enum BridgeKeptName {
    /// The name of the artist whose page the merge started on.
    This,
    /// The name of the artist the person picked to merge with.
    Other,
}

impl BridgeKeptName {
    pub(crate) fn into_core(self) -> bae_records::KeptName {
        match self {
            Self::This => bae_records::KeptName::This,
            Self::Other => bae_records::KeptName::Other,
        }
    }
}
