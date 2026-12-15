/// The pressing a pick links a candidate to. Mirrors
/// `bae_identify::PressingLink`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgePressingLink {
    /// The catalog's release the pick names first.
    pub record: crate::BridgeLookupRef,
    /// The same pressing in the other catalogs, which the pick also claims.
    pub partners: Vec<crate::BridgeLookupRef>,
}

#[cfg(desktop)]
impl BridgePressingLink {
    pub fn from_core(link: bae_identify::PressingLink) -> Self {
        Self {
            record: crate::BridgeLookupRef::from_core(link.record),
            partners: link.partners.into_iter().map(crate::BridgeLookupRef::from_core).collect(),
        }
    }

    pub fn into_core(self) -> bae_identify::PressingLink {
        bae_identify::PressingLink {
            record: self.record.into_core(),
            partners: self.partners.into_iter().map(crate::BridgeLookupRef::into_core).collect(),
        }
    }
}
