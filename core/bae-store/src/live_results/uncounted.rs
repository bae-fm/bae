//! A release build's counts, which count nothing (spec §11.5): the same names
//! as the debug build's, over types that hold nothing.

/// A store's count of parts.
#[derive(Clone)]
pub(super) struct Tally;

impl Tally {
    pub(super) fn new() -> Self {
        Self
    }

    /// One change of core's own.
    pub(super) fn core_part(&self) -> TallyPart {
        TallyPart
    }

    /// The count of one live read.
    pub(super) fn read(&self, waits: Option<coven::ReaderWaits>) -> ReadTally {
        drop(waits);
        ReadTally
    }
}

/// One live read's part of the count.
pub(super) struct ReadTally;

impl ReadTally {
    /// One change's part of the read's count.
    pub(super) fn part(&self) -> TallyPart {
        TallyPart
    }

    /// From now on the read is a screen read.
    pub(super) fn hand_to_app(&self) {}

    /// A pull of the app's begins.
    pub(super) fn pull(&self) -> ScreenPull {
        ScreenPull
    }
}

/// One pull of a screen read by the app.
#[must_use = "the pull ends when the guard drops"]
pub struct ScreenPull;

/// One part as the count counts it.
#[derive(Clone)]
pub(super) struct TallyPart;
