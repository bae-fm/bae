//! A run's two passes. The first asks the first source of each catalog, rounds
//! and title search included. Where it ends having found no release anywhere,
//! the second asks the next sources the same questions: the identifiers, then,
//! where those name nothing, the title, then the rounds of what came back.
//!
//! A question every source has failed already is not asked again. The second
//! pass is decided for the run as a whole and not lookup by lookup: a folder
//! that has a match gets nothing from one catalog for many of its lookups, and
//! each would then wait for the next source's rate limit.

use super::progress::ProviderLookup;
use super::{
    BarcodeProgress, CatalogProgress, DiscidProgress, Effect, IsrcProgress, LookupState,
    SearchProgress, SignalsContext,
};
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::sources::AskFrom;

/// Which pass a run is in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pass {
    #[default]
    First,
    /// The second pass, asking the identifiers.
    SecondIdentifiers,
    /// The second pass with its identifiers answered: the title, where they
    /// named nothing, and the rounds.
    SecondRest,
}

impl Pass {
    /// Where in each catalog's order the pass's lookups start.
    pub fn asks_from(self) -> AskFrom {
        match self {
            Self::First => AskFrom::First,
            Self::SecondIdentifiers | Self::SecondRest => AskFrom::Next,
        }
    }
}

/// Ask the next sources the identifiers the first pass asked: each lookup of a
/// catalog of `context.next_sources` that a source answered waits again, with
/// the effect that asks it.
pub(super) fn ask_next_identifiers(
    context: &SignalsContext,
    discid: &mut DiscidProgress,
    barcode: &mut BarcodeProgress,
    catalog: &mut CatalogProgress,
    isrc: &mut IsrcProgress,
) -> Vec<Effect> {
    let has_next = |source| context.next_sources.contains(&source);
    let mut effects = Vec::new();
    if let DiscidProgress::Lookups { discs } = discid {
        if has_next(LookupCatalog::DISC_ID) {
            for disc in discs {
                if matches!(disc.state, LookupState::Done { .. }) {
                    disc.state = LookupState::LookingUp;
                    effects.push(Effect::LookupDiscid { disc_id: disc.disc_id.clone() });
                }
            }
        }
    }
    if matches!(isrc, IsrcProgress::Done { .. }) && has_next(LookupCatalog::ISRC) {
        *isrc = IsrcProgress::LookingUp;
        effects.push(Effect::LookupIsrcs { isrcs: context.isrc.codes() });
    }
    if let BarcodeProgress::Lookups { codes } = barcode {
        for code in codes {
            ask_again(&mut code.providers, &context.next_sources, &mut effects, |source| {
                Effect::LookupBarcode { source, barcode: code.value.clone() }
            });
        }
    }
    if let CatalogProgress::Lookups { values } = catalog {
        for lookup in values {
            for search in &mut lookup.searches {
                ask_again(&mut search.providers, &context.next_sources, &mut effects, |source| {
                    Effect::LookupCatalog {
                        source,
                        catalog: lookup.value.clone(),
                        artist: search.artist.clone(),
                    }
                });
            }
        }
    }
    effects
}

/// Ask the next sources the title, as [`ask_next_identifiers`] asks them the
/// identifiers.
pub(super) fn ask_next_title(context: &SignalsContext, search: &mut SearchProgress) -> Vec<Effect> {
    let mut effects = Vec::new();
    if let (SearchProgress::Lookups { providers }, Some(query)) = (search, &context.search.query) {
        ask_again(providers, &context.next_sources, &mut effects, |source| Effect::SearchTitle {
            source,
            query: query.clone(),
        });
    }
    effects
}

/// Have each of `providers` that answered and is in `next_sources` wait again,
/// with the effect `ask` makes of it.
fn ask_again(
    providers: &mut [ProviderLookup],
    next_sources: &[LookupCatalog],
    effects: &mut Vec<Effect>,
    ask: impl Fn(LookupCatalog) -> Effect,
) {
    for provider in providers {
        if matches!(provider.state, LookupState::Done { .. })
            && next_sources.contains(&provider.source)
        {
            provider.state = LookupState::LookingUp;
            effects.push(ask(provider.source));
        }
    }
}

#[cfg(test)]
#[path = "pass_tests.rs"]
mod tests;
