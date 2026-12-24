import WorkBudgetTable

/// What the person does on the welcome's scanner and code screens.
enum WelcomeCodeInteraction: Hashable, Sendable {
    /// OK on a join that ended shows Enter code again, with no code in it.
    case acknowledgeEndedInvite
    /// Cancel on a running restore stops it and shows Enter code again.
    case cancelRestore
    case openScanner
    case cancelScanner
    case scanRestoreCode
    /// Escape on the S3 key goes back to the code.
    case leaveS3Key
}

extension WorkBudgets {
    static let openScannerTurns = TurnException(
        interaction: .welcomeCode(.openScanner),
        turns: 3,
        reason:
            "the chooser lays out under the sheet, and the scanner lays out first while starting and again when it reports no camera"
    )

    static let scanRestoreCodeTurns = TurnException(
        interaction: .welcomeCode(.scanRestoreCode),
        turns: 3,
        reason:
            "the sheet closes, the running restore takes the window, and the step core reports lays out"
    )

    static let welcomeCodeExceptions: [[Exception]] = [
        exceptions(
            of: .welcomeCode(.openScanner),
            [
                (
                    "the scanner replaces Starting camera with the unavailable message",
                    ["MacQRScanner": [.body: 2]]
                )
            ]
        ),
        exceptions(
            of: .welcomeCode(.acknowledgeEndedInvite),
            [
                (
                    // Three repeats of the case give this count each time.
                    "the code field draws again as it takes the keyboard and shows it has it",
                    ["CodeField": [.body: 3]]
                )
            ]
        ),
        exceptions(
            of: .welcomeCode(.cancelRestore),
            [
                (
                    // Three repeats of the case give this count each time.
                    "the code field draws again as it takes the keyboard and shows it has it",
                    ["CodeField": [.body: 2]]
                )
            ]
        ),
        exceptions(
            of: .welcomeCode(.leaveS3Key),
            [
                (
                    // Eight repeats of the case give this count each time.
                    "the code field draws again as it takes the keyboard and shows it has it",
                    ["CodeField": [.body: 2]]
                )
            ]
        ),
        exceptions(
            of: .welcomeCode(.scanRestoreCode),
            [
                (
                    "the scanner closes and the restore takes the window, then core's connecting step adds Cancel and the two progress containers",
                    [
                        "MacProgressContainer": [.body: 4],
                        "MacWelcomeAddCodeAdding": [.body: 3],
                        "MacWelcomeAddCodeRunning": [.body: 3],
                    ]
                )
            ]
        ),
    ]
}
