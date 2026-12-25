use bae_bridge_import::{BridgeTermsStatement, BridgeTextStatement, BridgeYearStatement};
use bae_bridge_shared::{bridge_lookup_catalog_name, BridgeLookupCatalog};

use super::PressingText;
use crate::strings::Strings;

/// One value the records of a pressing state for a fact, worded, and the catalogs that state
/// it. Core names the catalogs only where the records state the fact differently, so a value no
/// catalog is named for is shown as stated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatedValue {
    pub value: String,
    /// The catalogs' names as one list ("MusicBrainz and Discogs"); empty where core names
    /// none.
    pub catalogs: String,
}

impl StatedValue {
    fn new(value: String, catalogs: &[BridgeLookupCatalog], strings: &Strings) -> Self {
        let names: Vec<_> =
            catalogs.iter().map(|catalog| bridge_lookup_catalog_name(*catalog)).collect();
        Self { value, catalogs: strings.and_list(names.iter().map(String::as_str)) }
    }
}

pub trait Stated {
    fn stated(&self, strings: &Strings) -> StatedValue;
}

impl Stated for BridgeYearStatement {
    fn stated(&self, strings: &Strings) -> StatedValue {
        StatedValue::new(PressingText::year(self.year, strings), &self.catalogs, strings)
    }
}

impl Stated for BridgeTextStatement {
    fn stated(&self, strings: &Strings) -> StatedValue {
        StatedValue::new(self.text.clone(), &self.catalogs, strings)
    }
}

impl Stated for BridgeTermsStatement {
    fn stated(&self, strings: &Strings) -> StatedValue {
        StatedValue::new(PressingText::line(&self.terms, strings), &self.catalogs, strings)
    }
}
