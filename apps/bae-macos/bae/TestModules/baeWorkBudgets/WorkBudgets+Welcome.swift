import WorkBudgetTable

/// The exceptions of the welcome screen's interactions.
extension WorkBudgets {
    static let welcomeTurnExceptions: [TurnException] = [
        startNewLibraryTurns,
        showWelcomeLibraryDetailsTurns,
        cancelWelcomeCodeEntryTurns,
        cancelLibraryCreationTurns,
        createWelcomeLibraryTurns,
        openWelcomeLibraryTurns,
        askToRemoveWelcomeLibraryTurns,
        removeWelcomeLibraryTurns,
        askToDeleteWelcomeLibraryTurns,
        deleteWelcomeLibraryTurns,
        removeUnopenableWelcomeLibraryTurns,
        openWelcomeCodeEntryTurns,
        retryLockedWelcomeLibraryTurns,
        retryBusyWelcomeLibraryTurns,
        addS3KeyTurns,
        joinLibraryTurns,
        readInviteTurns,
        readPairingCodeTurns,
        restoreFromCodeTurns,
        restoreSavedCodeTurns,
    ]

    static let welcomeExceptions: [[Exception]] = [
        startNewLibraryExceptions,
        showWelcomeLibraryDetailsExceptions,
        cancelWelcomeCodeEntryExceptions,
        cancelLibraryCreationExceptions,
        createWelcomeLibraryExceptions,
        openWelcomeLibraryExceptions,
        askToRemoveWelcomeLibraryExceptions,
        removeWelcomeLibraryExceptions,
        askToDeleteWelcomeLibraryExceptions,
        deleteWelcomeLibraryExceptions,
        removeUnopenableWelcomeLibraryExceptions,
        openWelcomeCodeEntryExceptions,
        typeWelcomeCodeExceptions,
        retryLockedWelcomeLibraryExceptions,
        retryBusyWelcomeLibraryExceptions,
        showWelcomeOpenFailureDetailsExceptions,
        addS3KeyExceptions,
        confirmDeleteSavedCodeExceptions,
        joinLibraryExceptions,
        readInviteExceptions,
        readPairingCodeExceptions,
        readRestoreCodeWithoutKeyExceptions,
        restoreFromCodeExceptions,
        restoreSavedCodeExceptions,
    ]
}
