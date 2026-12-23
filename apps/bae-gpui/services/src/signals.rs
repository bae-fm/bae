//! The text pools extracted from one candidate's files, which feed the search form's
//! autocomplete.

use bae_gpui_bae_kit::{BridgeSignals, BridgeTextSignal};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signals {
    pub text: BridgeTextSignal,
}

impl From<BridgeSignals> for Signals {
    fn from(signals: BridgeSignals) -> Self {
        Self { text: signals.text }
    }
}

impl Signals {
    /// The catalog numbers, for the catalog-search autocomplete.
    pub fn catalog_values(&self) -> &[String] {
        match &self.text {
            BridgeTextSignal::Scanning { catalogs, .. }
            | BridgeTextSignal::Settled { catalogs, .. } => catalogs,
            BridgeTextSignal::Failed { .. } => &[],
        }
    }

    /// The other text, which Artist and Album both complete from, since text recognition often
    /// runs adjacent cover lines together.
    pub fn free_text(&self) -> &[String] {
        match &self.text {
            BridgeTextSignal::Scanning { free_text, .. }
            | BridgeTextSignal::Settled { free_text, .. } => free_text,
            BridgeTextSignal::Failed { .. } => &[],
        }
    }

    /// Whether the artwork is still being read, which can add suggestions.
    pub fn is_scanning(&self) -> bool {
        matches!(self.text, BridgeTextSignal::Scanning { .. })
    }
}
