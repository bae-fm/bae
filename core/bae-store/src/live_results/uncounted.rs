//! A release build's counts, which count nothing (spec §11.5): the same names
//! as the debug build's, over types that hold nothing.

/// A store's count of the changes on their way to a screen.
#[derive(Clone)]
pub struct UndeliveredChanges;

impl UndeliveredChanges {
    /// A count of nothing.
    #[expect(clippy::new_without_default, reason = "a store makes its count on purpose")]
    pub fn new() -> Self {
        Self
    }

    /// One change's part of the count.
    pub fn start(&self) -> Undelivered {
        Undelivered
    }

    /// The share of one live read.
    pub fn read(&self, waits: Option<coven::ReaderWaits>) -> ReadCount {
        drop(waits);
        ReadCount
    }
}

/// One live read's share of the count.
#[derive(Clone)]
pub struct ReadCount;

impl ReadCount {
    /// One change's part of the read's share.
    pub fn part(&self) -> Undelivered {
        Undelivered
    }

    /// The app pulls this read.
    pub fn hand_to_app(&self) {}

    /// A pull of the app's begins.
    pub fn pull(&self) -> ScreenPull {
        ScreenPull
    }
}

/// One pull of a screen read by the app.
#[must_use = "the pull ends when the guard drops"]
pub struct ScreenPull;

/// One change's part of the count.
#[derive(Debug, Clone)]
pub struct Undelivered;
