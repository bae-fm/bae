import BaeKitViews

/// What starts finishing a reset or restore that stopped partway, and then
/// fails: the screen that finishes it says why.
extension WorkBudgets {
    static let finishStoppedRestoreTurns = TurnException(
        interaction: .welcomeRecovery(.finishRestore),
        turns: 3,
        reason:
            "the window shows the opening screen, then the finishing screen while the restore runs, then why it failed"
    )

    static let finishStoppedRestoreExceptions = exceptions(
        of: .welcomeRecovery(.finishRestore),
        [
            (
                "the screen turns its code section off and offers Cancel while the restore runs, then shows the failure with Back",
                [
                    "BootstrapCodeView": [.body: 4],
                    "CodeField": [.body: 2],
                    "MacButton": [.body: 9],
                    "MacSection": [.body: 4],
                ]
            ),
            (
                "the main window switches to opening, then to the screen that finishes the restore",
                [
                    "MainWindowRoot": [.body: 2],
                    "WelcomeListingsScope": [.body: 2],
                    "MacWelcomeWindow": [.body: 2],
                ]
            ),
        ]
    )

    static let openStoppedResetTurns = TurnException(
        interaction: .welcomeRecovery(.openStoppedReset),
        turns: 3,
        reason:
            "the window shows the opening screen, then the resetting screen, then the screen that finishes the reset"
    )

    static let openStoppedResetExceptions = exceptions(
        of: .welcomeRecovery(.openStoppedReset),
        [
            (
                "the main window switches to opening, then to resetting and to the screen that finishes the reset",
                [
                    "MainWindowRoot": [.body: 3]
                ]
            ),
            (
                "the welcome window and its progress screen change from the welcome to opening to resetting",
                [
                    "WelcomeListingsScope": [.body: 3],
                    "MacWelcomeWindow": [.body: 3],
                    "MacWelcomeOpeningContainer": [.body: 2],
                    "MacWelcomeOpening": [.body: 2],
                    "MacProgressContainer": [.body: 4],
                    "MacSpinner": [.body: 2],
                ]
            ),
        ]
    )
}
