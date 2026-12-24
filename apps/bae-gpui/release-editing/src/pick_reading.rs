//! Whose read a row waits on.

use bae_gpui_bae_kit::{BridgeLookupRef, BridgePressing};
use gpui::AnyView;

/// The person's pick a row waits on: the release the row shows first, and the line that names
/// the step core's read of it is at.
#[derive(Clone, Copy, Debug)]
pub struct RowPick<'a> {
    pub release: &'a BridgeLookupRef,
    pub step: &'a AnyView,
}

#[derive(Clone, Copy, Debug)]
pub enum PickReading<'a> {
    /// The person's pick, with the line of the network read core is at.
    Followed(&'a AnyView),
    /// The run's own pick, which core reads in full before it stores the answer.
    Unattended,
}

impl<'a> PickReading<'a> {
    /// How core reads a pick on the row of `pressing` right now. While core reads a pick of
    /// the person's, only that row waits; otherwise the row that holds the release the run
    /// picked on its own does.
    pub fn of(pressing: &BridgePressing, loading: Option<&RowPick<'a>>) -> Option<Self> {
        match loading {
            Some(loading) => {
                (*loading.release == pressing.pick.record).then_some(Self::Followed(loading.step))
            }
            None => pressing.pick_being_read.then_some(Self::Unattended),
        }
    }
}
