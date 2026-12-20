import WorkBudgetTable

/// What the person does on the welcome's code screens after a code starts a
/// restore or a join.
enum WelcomeCodeInteraction: Hashable, Sendable {
    /// OK on a join that ended shows Enter code again, with no code in it.
    case acknowledgeEndedInvite
    /// Cancel on a running restore stops it and shows Enter code again.
    case cancelRestore
}

extension WorkBudgets {
    static let welcomeCodeTurnExceptions: [TurnException] =
        [.acknowledgeEndedInvite, .cancelRestore]
        .map { interaction in
            TurnException(
                interaction: .welcomeCode(interaction),
                turns: 3,
                reason:
                    "the first screen comes back in place of the step, then the Enter code sheet attaches over it and takes the keyboard"
            )
        }

    static let welcomeCodeExceptions: [[Exception]] = [
        exceptions(
            of: .welcomeCode(.acknowledgeEndedInvite),
            [
                (
                    "the first screen comes back behind the Enter code sheet and draws again as the sheet attaches; the code field draws as the sheet opens and again as it takes the keyboard",
                    [
                        "MacWelcomeHome": [.body: 3],
                        "Logo": [.body: 2],
                        "CodeField": [.body: 3],
                    ]
                )
            ]
        ),
        exceptions(
            of: .welcomeCode(.cancelRestore),
            [
                (
                    "the first screen comes back behind the Enter code sheet and draws again as the sheet attaches; the code field draws as the sheet opens and again as it takes the keyboard",
                    [
                        "MacWelcomeHome": [.body: 3],
                        "Logo": [.body: 2],
                        "CodeField": [.body: 2],
                    ]
                )
            ]
        ),
    ]
}
