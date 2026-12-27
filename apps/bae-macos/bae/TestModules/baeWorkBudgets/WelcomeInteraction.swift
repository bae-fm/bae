/// What the person does on the welcome screens and the sheets that make or
/// open a library.
enum WelcomeInteraction: Hashable, Sendable {
    /// Create new library opens the creator's name step.
    case startNewLibrary
    /// Typing the creator's name enables Create.
    case typeCreatorName
    /// Cancel closes the new library's name step.
    case cancelLibraryCreation
    /// Create makes a library and opens it.
    case createWelcomeLibrary
    /// Escape on the name step does nothing while the library is created.
    case escapeLibraryCreation
    /// Escape leaves the Add library sheet open while the library is created.
    case escapeNewLibrarySheet
    /// Add library opens the menu for creating, scanning or entering a code.
    case showAddLibraryMenu
    /// Clicking a library on the welcome list, or pressing its key in File ▸
    /// Open Library there, opens it.
    case openWelcomeLibrary
    /// Details shows a listed library's sync status and storage.
    case showWelcomeLibraryDetails
    /// Remove in the library's menu asks for confirmation.
    case askToRemoveWelcomeLibrary
    /// Create new library, chosen while Remove counts, leaves the first
    /// screen and stops the count.
    case stopWelcomeRemovalCount
    /// Cancel dismisses the warning and leaves the library on the Mac.
    case cancelWelcomeRemoval
    /// Confirming Remove takes the library out of the list.
    case removeWelcomeLibrary
    /// Delete in a local library's menu asks for confirmation.
    case askToDeleteWelcomeLibrary
    /// Confirming Delete takes a local library out of the list.
    case deleteWelcomeLibrary
    /// Remove asks for confirmation when a library cannot open.
    case askToRemoveUnopenableWelcomeLibrary
    /// Confirming Remove takes a library that cannot open out of the list.
    case removeUnopenableWelcomeLibrary
    /// Enter code opens the code entry sheet.
    case openWelcomeCodeEntry
    /// Typing a code groups its characters and enables Continue.
    case typeWelcomeCode
    /// Cancel dismisses the code entry sheet.
    case cancelWelcomeCodeEntry
    /// Try again opens the library once the keychain answers.
    case retryLockedWelcomeLibrary
    /// Retry opens a library whose database was busy.
    case retryBusyWelcomeLibrary
    /// Details shows why a library's data kept it from opening.
    case showWelcomeOpenFailureDetails
    /// Sign in again on the reset screen signs in, then resets the library.
    case signInAgainOnResetScreen
    /// Sign in again on the welcome screen signs in, then resets the library.
    case signInAgainOnWelcome
    /// Cancel while a sign-in started on the reset screen waits shows that
    /// screen again with its failure.
    case cancelSignInOnResetScreen
    /// Cancel while a sign-in started on the welcome screen waits shows the
    /// welcome's notice again.
    case cancelSignInOnWelcome
    /// Cancel while the sign-in of an unfinished reset waits shows that reset's
    /// screen again.
    case cancelSignInOnUnfinishedReset
    /// Continue on a restore code restores its library.
    case restoreFromCode
    /// Continue on a restore code without an S3 key asks for the key.
    case readRestoreCodeWithoutKey
    /// Add on the S3 key restores with it.
    case addS3Key
    /// Continue on an invite asks the person's name.
    case readInvite
    /// Join asks the inviter to let this Mac in.
    case joinLibrary
    /// Join whose request leaves no join under way says that something went
    /// wrong.
    case joinLeavingNoJoinUnderWay
    /// Continue on a pairing code shows the code to check.
    case readPairingCode
    /// Restore on a saved code opens its restore step.
    case openSavedCodeRestore
    /// Restore on the saved code's step restores its library.
    case restoreSavedCode
    /// Delete… on a saved code asks first.
    case askToDeleteSavedCode
    /// Delete in the question removes the saved code.
    case confirmDeleteSavedCode
    /// Delete… beside Old library asks before it deletes.
    case askToDeleteBeforeReset
    /// Cancel in the question keeps the old library.
    case cancelDeleteBeforeReset
    /// Delete in the question deletes the old library.
    case confirmDeleteBeforeReset
}
