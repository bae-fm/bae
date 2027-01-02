extension WorkBudgets {
    /// The totals of `layoutQuestionTotals` for the interactions of the welcome
    /// window and of the screens that make, restore, join, reset and remove a
    /// library.
    static let welcomeLayoutQuestionTotals: [Interaction: Int] = [
        // Three repeats of the case give 478, 478 and 482.
        .welcomeCode(.acknowledgeEndedInvite): 482,
        // Three repeats of the case give this count each time.
        .welcomeCode(.cancelRestore): 427,
        // MacWelcomeLibraries and the sheet lay out before the unavailable
        // message, and the sheet's Enter code lays out with it.
        .welcomeCode(.openScanner): 272,
        // MacWelcomeLibraries lays out its logo and welcome actions when it
        // returns.
        .welcomeCode(.cancelScanner): 176,
        // The restore lays out, and then core's connecting step adds its
        // progress and Cancel. The running attempt is a view of its own,
        // which SwiftUI asks too.
        .welcomeCode(.scanRestoreCode): 75,
        // Eight repeats of the case give this count each time.
        .welcomeCode(.leaveS3Key): 108,
        // The Enter code sheet lays out in the scanner's place.
        .welcomeCode(.enterCodeFromScanner): 100,
        // The scanner closes, and no view of the window under it lays out.
        .welcomeCode(.returnToCodeField): 0,
        // The case runs in a launch of its own (WelcomeNameStepTests).
        .welcome(.startNewLibrary): 215,
        .welcome(.typeCreatorName): 90,
        .welcome(.askToDeleteBeforeReset): 0,
        .welcome(.cancelDeleteBeforeReset): 0,
        // The From before the reset section lays its words and its note out
        // again as its button gives way to the deletion's ring.
        .welcome(.confirmDeleteBeforeReset): 15,
        .welcome(.restoreFromCode): 258,
        .welcome(.readRestoreCodeWithoutKey): 397,
        .welcome(.addS3Key): 309,
        .welcome(.readInvite): 252,
        .welcome(.joinLibrary): 306,
        .welcome(.joinLeavingNoJoinUnderWay): 160,
        .welcome(.readPairingCode): 377,
        .welcome(.openSavedCodeRestore): 57,
        .welcome(.restoreSavedCode): 205,
        .welcome(.askToDeleteSavedCode): 0,
        .welcome(.confirmDeleteSavedCode): 260,
        .welcome(.cancelLibraryCreation): 314,
        .welcome(.createWelcomeLibrary): 1433,
        .welcome(.escapeLibraryCreation): 0,
        .welcome(.escapeNewLibrarySheet): 0,
        .addLibrary(.cancelSheet): 0,
        .addLibrary(.openCodeEntryOverLibrary): 352,
        .addLibrary(.openCodeEntryFromMenu): 237,
        .addLibrary(.openCodeEntryWithWindowClosed): 269,
        .addLibrary(.createFromSheet): 810,
        .addLibrary(.openLibraryMenuInSheet): 29,
        .welcome(.showAddLibraryMenu): 48,
        // The library window lays out the title bar and its search field together.
        .welcome(.openWelcomeLibrary): 1254,
        .welcome(.showWelcomeLibraryDetails): 233,
        .welcome(.askToRemoveWelcomeLibrary): 1077,
        .welcome(.stopWelcomeRemovalCount): 47,
        .welcome(.cancelWelcomeRemoval): 0,
        // The row lays out its reported step before the refreshed list lays out.
        .welcome(.removeWelcomeLibrary): 2059,
        .welcome(.askToDeleteWelcomeLibrary): 1077,
        .welcome(.deleteWelcomeLibrary): 1320,
        .welcome(.askToRemoveUnopenableWelcomeLibrary): 0,
        // The row lays out both reported steps before the refreshed list lays
        // out.
        .welcome(.removeUnopenableWelcomeLibrary): 2243,
        .welcome(.openWelcomeCodeEntry): 682,
        // The field lays out the edited text and the formatted code.
        .welcome(.typeWelcomeCode): 146,
        // AppKit can lay out the outgoing sheet as the chooser reloads.
        .welcome(.cancelWelcomeCodeEntry): 345,
        // AppKit places the title-bar controls as the library window opens.
        .welcome(.retryLockedWelcomeLibrary): 1253,
        .welcome(.retryBusyWelcomeLibrary): 1253,
        .welcome(.showWelcomeOpenFailureDetails): 12,
        .welcome(.cancelSignInOnResetScreen): 74,
        // The welcome comes back with its library list in its first draw, and
        // lays out the whole first screen at once.
        .welcome(.cancelSignInOnWelcome): 233,
        .welcome(.cancelSignInOnUnfinishedReset): 80,
        .welcomeRecovery(.failCreation): 96,
        .welcomeRecovery(.retryRemoval): 233,
        .welcomeRecovery(.finishRemoval): 215,
        // The notice stays while the files are deleted, with Retry off and
        // the finishing's step under it.
        .welcomeRecovery(.finishLeftFiles): 193,
        .welcomeRecovery(.reset): 719,
        .welcomeRecovery(.cancelReset): 128,
        .welcomeRecovery(.retryReset): 719,
        .welcomeRecovery(.signInAgain): 780,
        // The opening screen lays out before the resetting screen, and again
        // after it.
        .welcomeRecovery(.finishReset): 723,
        // The opening screen lays out before the screen that finishes the
        // restore.
        .welcomeRecovery(.finishRestore): 221,
        .welcomeRecovery(.leaveRestore): 218,
        .welcomeRecovery(.openStoppedReset): 176,
        .welcomeRecovery(.closeStoppedReset): 128,
        // The bar is a native view that takes each count itself.
        .welcomeCode(.showRestoreCount): 0,
        .welcomeCode(.discardUnreadableInstallation): 323,
        .welcomeCode(.leaveEndedResumedJoin): 176,
        .welcomeCode(.resumeFailedJoin): 122,
        .welcomeCode(.tryUnreachedCodeAgain): 77,
        .welcomeCode(.tryUnreachedJoinAgain): 66,
        // AppKit places the title-bar controls as the library window opens.
        // The title bar also asks how narrow its search field can get (5
        // questions), because the field narrows where the window is short of
        // room. The library's heading counts its controls as a view of their
        // own (MacLibraryHeadingControls), which asks 15 of these questions.
        .welcome(.signInAgainOnResetScreen): 780,
        .welcome(.signInAgainOnWelcome): 774,
    ]
}
