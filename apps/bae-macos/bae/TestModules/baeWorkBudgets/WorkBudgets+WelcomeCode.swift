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
    /// Enter code on the welcome's scanner shows the Enter code sheet.
    case enterCodeFromScanner
    /// Enter code on the scanner over a restore closes it on the code field.
    case returnToCodeField
    /// Escape on the S3 key goes back to the code.
    case leaveS3Key
    /// A running restore's next count moves its bar.
    case showRestoreCount
    /// Discard on a join that can't be read lists what is under way again and
    /// goes on with the next join.
    case discardUnreadableInstallation
    /// OK on a resumed join that ended returns to the first screen.
    case leaveEndedResumedJoin
    /// Join on a resumed join that failed starts it again.
    case resumeFailedJoin
    /// Try again runs the attempt that did not reach the computer that keeps
    /// the library once more.
    case tryUnreachedCodeAgain
    /// Try again on the name step runs the join that did not reach the computer
    /// that keeps the library once more.
    case tryUnreachedJoinAgain
}

extension WorkBudgets {
    static let openScannerTurns = TurnException(
        interaction: .welcomeCode(.openScanner),
        turns: 4,
        reason:
            "the chooser lays out under the sheet, and the scanner lays out first while starting and again when it reports no camera and shows Enter code; one of six repeated runs lays that out over two turns"
    )

    static let scanRestoreCodeTurns = TurnException(
        interaction: .welcomeCode(.scanRestoreCode),
        turns: 3,
        reason:
            "the sheet closes, the running restore takes the window, and the step core reports lays out"
    )

    static let resumeFailedJoinTurns = TurnException(
        interaction: .welcomeCode(.resumeFailedJoin),
        turns: 3,
        reason:
            "the sheet closes, the running join takes the window, and the wait core reports lays out"
    )

    static let welcomeCodeExceptions: [[Exception]] = [
        exceptions(
            of: .welcomeCode(.resumeFailedJoin),
            [
                (
                    "the sheet closes and the join takes the window, then core's wait for approval shows the code to tell the inviter",
                    [
                        "MacStep": [.body: 3],
                        "MacWelcomeAddCodeRunning": [.body: 3],
                        "MacWelcomeJoinWaiting": [.body: 3],
                    ]
                ),
                (
                    "the sheet's button reads why the attempt failed, which the new attempt clears, and then whether the keeping computer answers, which core's first report says, while the sheet closes",
                    ["CodePrimaryAction": [.body: 3]]
                ),
            ]
        ),
        exceptions(
            of: .welcomeCode(.tryUnreachedCodeAgain),
            [
                (
                    "the sheet closes and the restore takes the window, then core's first report shows the step it is on",
                    [
                        "MacWelcomeAddCodeAdding": [.body: 2],
                        "MacWelcomeAddCodeRunning": [.body: 2],
                    ]
                ),
                (
                    "the sheet's button reads that the computer did not answer, which the new attempt clears, and then core's first report, while the sheet closes",
                    ["CodePrimaryAction": [.body: 2]]
                ),
            ]
        ),
        exceptions(
            of: .welcomeCode(.tryUnreachedJoinAgain),
            [
                (
                    "the running join takes the window from the name step, then core's first report shows the step it is on",
                    [
                        "MacStep": [.body: 3],
                        "MacWelcomeAddCodeRunning": [.body: 2],
                        "MacWelcomeJoinWaiting": [.body: 2],
                    ]
                )
            ]
        ),
        exceptions(
            of: .welcomeCode(.openScanner),
            [
                (
                    "the scanner replaces Starting camera with the message that says why it has no picture, and the footer adds Enter code",
                    [
                        "MacQRScanner": [.body: 2],
                        "ScannerEnterCodeButton": [.body: 2],
                    ]
                )
            ]
        ),
        exceptions(
            of: .welcomeCode(.enterCodeFromScanner),
            [
                (
                    "the code field draws again as it takes the keyboard and shows it has it",
                    ["CodeField": [.body: 2]]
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
