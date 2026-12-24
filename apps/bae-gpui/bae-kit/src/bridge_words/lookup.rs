use bae_bridge_import::{
    bridge_catalog_failure_key, bridge_lookup_failure_key, bridge_unusable_barcode_key,
    BridgeCatalogFailure, BridgeLookupFailure, BridgeUnusableBarcode,
};
use bae_bridge_shared::bridge_catalog_name;

use super::BridgeText;
use crate::strings::{Argument, Strings};

/// Why a barcode names no product.
impl BridgeText for BridgeUnusableBarcode {
    fn text(&self, strings: &Strings) -> String {
        strings.core(&bridge_unusable_barcode_key(*self), &[]).into_owned()
    }
}

/// The words for a lookup that failed.
pub trait LookupFailureWords {
    /// The reason on one line, with the HTTP status where one was seen.
    fn badge_line(&self, strings: &Strings) -> String;

    /// The line a pressing row shows when its release document could not be
    /// read.
    fn unread_document_line(&self, strings: &Strings) -> String;
}

impl LookupFailureWords for BridgeLookupFailure {
    fn badge_line(&self, strings: &Strings) -> String {
        let key = bridge_lookup_failure_key(self.clone());
        match self {
            Self::Provider { status: Some(status) } => {
                strings.core(&key, &[("status", Argument::integer(status))])
            }
            Self::Provider { status: None } | Self::Network | Self::Timeout => {
                strings.core(&key, &[])
            }
        }
        .into_owned()
    }

    fn unread_document_line(&self, strings: &Strings) -> String {
        let reason = self.badge_line(strings);
        text!(strings, Localizable, "Failed to load release details: %@", &reason).into_owned()
    }
}

/// The sentence that names a catalog that did not answer and says how it failed.
pub trait CatalogFailureWords {
    fn line(&self, strings: &Strings) -> String;
}

impl CatalogFailureWords for BridgeCatalogFailure {
    fn line(&self, strings: &Strings) -> String {
        let catalog = bridge_catalog_name(self.source);
        strings
            .core(
                &bridge_catalog_failure_key(self.failure.clone()),
                &[("catalog", Argument::Text(&catalog))],
            )
            .into_owned()
    }
}
