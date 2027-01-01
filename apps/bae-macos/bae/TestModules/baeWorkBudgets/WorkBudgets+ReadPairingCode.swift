import BaeKitViews

extension WorkBudgets {
    static let readPairingCodeTurns = TurnException(
        interaction: .welcome(.readPairingCode),
        turns: 5,
        reason:
            "the sheet closes, the pairing's step takes the window, and each state core reports lays out"
    )

    static let readPairingCodeExceptions = exceptions(
        of: .welcome(.readPairingCode),
        [
            (
                "The pairing's screens run again as the code is read, the pairing starts and each state core reports for it arrives.",
                [
                    "MacWelcomeAddCodeAdding": [.body: 2],
                    "MacWelcomeAddCodeRunning": [.body: 3],
                    "MacWelcomeAddThisDeviceWaiting": [.body: 3],
                ]
            ),
            (
                "the sheet's button reads whether the keeping computer answers, which core's first report says, while the sheet closes",
                ["CodePrimaryAction": [.body: 2]]
            ),
        ]
    )
}
