//! The steps of closing the open library, or removing it, which the app
//! shows while it waits instead of a bare spinner.

/// A step closing or removing the open library runs, in the order they run.
/// Each starts once the one before it has ended. A close closes the store;
/// a removal leaves the library and deletes its files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClosingStep {
    /// Stopping the desktop's servers, which the desktop root runs before it
    /// closes the library.
    #[cfg(desktop)]
    StoppingServers,
    /// Stopping playback, saving where it was.
    StoppingPlayback,
    /// Stopping identification and import, waiting for the file each is on.
    #[cfg(desktop)]
    StoppingImports,
    /// Ending the library's background work.
    FinishingWork,
    /// Closing the library's database, which stops sync and drops what waits
    /// on the provider.
    ClosingStore,
    /// Leaving the library: this device tells the library's other devices it
    /// is gone, discarding what it hasn't sent.
    LeavingLibrary,
    /// Deleting the library's files on this device: its store's, then this
    /// device's preferences and caches for it. One count covers both, `done`
    /// of `total` files, and `total` is zero when there is none to count.
    DeletingFiles { done: u64, total: u64 },
}
