//! Whose read a row waits on.

use bae_gpui_bae_kit::{BridgeCatalogApplyStep, BridgePressing};
use bae_gpui_services::candidate_picks::LoadingPick;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickReading<'a> {
    /// The person's pick, with the network read core is at, which the row names while core
    /// waits on one.
    Followed(Option<&'a BridgeCatalogApplyStep>),
    /// The run's own pick, which core reads in full before it stores the answer.
    Unattended,
}

impl<'a> PickReading<'a> {
    /// How core reads a pick on the row of `pressing` right now. While core reads a pick of
    /// the person's, only that row waits; otherwise the row that holds the release the run
    /// picked on its own does.
    pub fn of(pressing: &BridgePressing, loading: Option<&LoadingPick<'a>>) -> Option<Self> {
        match loading {
            Some(loading) => {
                (*loading.release == pressing.pick.record).then_some(Self::Followed(loading.step))
            }
            None => pressing.pick_being_read.then_some(Self::Unattended),
        }
    }
}
