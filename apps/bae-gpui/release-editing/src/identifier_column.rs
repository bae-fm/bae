//! A column of the pressing table for one kind of identifier that the run found.

use bae_gpui_bae_kit::{strings::Strings, text, BridgeAgreements, BridgeIdentifierKind};
use bae_gpui_search_signals::Signal;

/// What a column of one identifier kind says.
pub trait IdentifierColumn {
    /// The kind's name, as the band's chip and the column's heading say it.
    fn title(self, strings: &Strings) -> String;

    /// Whether the run's own text agrees with the pressing through this kind.
    fn names(self, agreements: &BridgeAgreements) -> bool;
}

impl IdentifierColumn for BridgeIdentifierKind {
    fn title(self, strings: &Strings) -> String {
        match self {
            Self::DiscId => Signal::DiscId.label(strings),
            Self::Barcode => Signal::Barcode.label(strings),
            Self::Catalog => text!(strings, Localizable, "Catalog #").into_owned(),
        }
    }

    fn names(self, agreements: &BridgeAgreements) -> bool {
        match self {
            Self::DiscId => agreements.disc_id,
            Self::Barcode => agreements.barcode,
            Self::Catalog => agreements.catalog,
        }
    }
}
