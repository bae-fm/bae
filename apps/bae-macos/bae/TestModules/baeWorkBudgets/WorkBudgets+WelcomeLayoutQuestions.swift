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
        .startNewLibrary: 215,
        .typeCreatorName: 90,
        .askToDeleteBeforeReset: 0,
        .cancelDeleteBeforeReset: 0,
        .confirmDeleteBeforeReset: 3,
        .restoreFromCode: 258,
        .readRestoreCodeWithoutKey: 397,
        .addS3Key: 309,
        .readInvite: 252,
        .joinLibrary: 306,
        .joinLeavingNoJoinUnderWay: 160,
        .readPairingCode: 377,
        .openSavedCodeRestore: 57,
        .restoreSavedCode: 205,
        .askToDeleteSavedCode: 0,
        .confirmDeleteSavedCode: 260,
        .cancelLibraryCreation: 314,
        .createWelcomeLibrary: 1433,
        .escapeLibraryCreation: 0,
        .escapeNewLibrarySheet: 0,
        .addLibrary(.cancelSheet): 0,
        .addLibrary(.openCodeEntryOverLibrary): 352,
        .addLibrary(.openCodeEntryFromMenu): 237,
        .addLibrary(.openCodeEntryWithWindowClosed): 269,
        .addLibrary(.createFromSheet): 810,
        .addLibrary(.openLibraryMenuInSheet): 29,
        .showAddLibraryMenu: 48,
        // The library window lays out the title bar and its search field together.
        .openWelcomeLibrary: 1254,
        .showWelcomeLibraryDetails: 233,
        .askToRemoveWelcomeLibrary: 1077,
        .stopWelcomeRemovalCount: 47,
        .cancelWelcomeRemoval: 0,
        // The row lays out its reported step before the refreshed list lays out.
        .removeWelcomeLibrary: 2059,
        .askToDeleteWelcomeLibrary: 1077,
        .deleteWelcomeLibrary: 1320,
        .askToRemoveUnopenableWelcomeLibrary: 0,
        // The row lays out both reported steps before the refreshed list lays
        // out.
        .removeUnopenableWelcomeLibrary: 2243,
        .openWelcomeCodeEntry: 682,
        // The field lays out the edited text and the formatted code.
        .typeWelcomeCode: 146,
        // AppKit can lay out the outgoing sheet as the chooser reloads.
        .cancelWelcomeCodeEntry: 345,
        // AppKit places the title-bar controls as the library window opens.
        .retryLockedWelcomeLibrary: 1253,
        .retryBusyWelcomeLibrary: 1253,
        .showWelcomeOpenFailureDetails: 12,
        .cancelSignInOnResetScreen: 74,
        // The welcome comes back with its library list in its first draw, and
        // lays out the whole first screen at once.
        .cancelSignInOnWelcome: 233,
        .cancelSignInOnUnfinishedReset: 80,
        .welcomeRecovery(.failCreation): 96,
        .welcomeRecovery(.retryRemoval): 233,
        .welcomeRecovery(.finishRemoval): 215,
        .welcomeRecovery(.reset): 719,
        .welcomeRecovery(.cancelReset): 128,
        .welcomeRecovery(.retryReset): 719,
        .welcomeRecovery(.signInAgain): 780,
        .welcomeRecovery(.finishReset): 719,
        .welcomeRecovery(.finishRestore): 180,
        .welcomeRecovery(.leaveRestore): 218,
        .welcomeRecovery(.openStoppedReset): 176,
        .welcomeRecovery(.closeStoppedReset): 128,
        // The bar is a native view that takes each count itself.
        .welcomeCode(.showRestoreCount): 0,
        .welcomeCode(.discardUnreadableInstallation): 323,
        .welcomeCode(.leaveEndedResumedJoin): 176,
        // AppKit places the title-bar controls as the library window opens.
        // The title bar also asks how narrow its search field can get (5
        // questions), because the field narrows where the window is short of
        // room. The library's heading counts its controls as a view of their
        // own (MacLibraryHeadingControls), which asks 15 of these questions.
        .signInAgainOnResetScreen: 780,
        .signInAgainOnWelcome: 774,
    ]
}
