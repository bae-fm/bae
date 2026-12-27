/// What the person does on the welcome when a creation, a removal, a reset or
/// a restore failed or stopped partway.
enum WelcomeRecoveryInteraction: Hashable, Sendable {
    /// Create for a library that core can't create says why on the name step.
    case failCreation
    /// Retry on a removal that failed removes the library.
    case retryRemoval
    /// Finish removing, in the menu of a library whose removal stopped
    /// partway, takes it out of the list.
    case finishRemoval
    /// Retry on a removal that left files on this Mac deletes them.
    case finishLeftFiles
    /// Reset in the reset's warning resets the library and opens it.
    case reset
    /// Cancel on the reset screen returns to the welcome's list.
    case cancelReset
    /// Retry after a failed reset resets again, with no warning.
    case retryReset
    /// Sign in again on a reset that stopped partway signs in, then finishes
    /// it.
    case signInAgain
    /// Finish reset from cloud on a reset that stopped partway finishes it.
    case finishReset
    /// Finish restoring, in the menu of a library whose restore stopped
    /// partway, starts finishing it.
    case finishRestore
    /// Back on the screen that finishes a restore returns to the list.
    case leaveRestore
    /// Clicking a library whose reset stopped partway finishes the reset.
    case openStoppedReset
    /// Close on a reset that stopped partway returns to the list.
    case closeStoppedReset
}
