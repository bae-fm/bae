//! The text pools extracted from one candidate's files, which feed the search form's
//! autocomplete.

use bae_gpui_bae_kit::{BridgeInternalFailure, BridgeSignals, BridgeTextSignal};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Signals {
    /// The catalog numbers, for the catalog-search autocomplete.
    pub catalog_values: Vec<String>,
    /// The other text, which Artist and Album both complete from, since text recognition often
    /// runs adjacent cover lines together.
    pub free_text: Vec<String>,
    /// How bae broke reading the text off the folder, where it did.
    pub failure: Option<BridgeInternalFailure>,
    /// Whether the artwork is still being read, which can add suggestions.
    pub is_scanning: bool,
}

impl From<BridgeSignals> for Signals {
    fn from(signals: BridgeSignals) -> Self {
        match signals.text {
            BridgeTextSignal::Scanning { catalogs, free_text } => {
                Self { catalog_values: catalogs, free_text, failure: None, is_scanning: true }
            }
            BridgeTextSignal::Settled { catalogs, free_text } => {
                Self { catalog_values: catalogs, free_text, failure: None, is_scanning: false }
            }
            BridgeTextSignal::Failed { failure } => {
                Self { failure: Some(failure), ..Self::default() }
            }
        }
    }
}
