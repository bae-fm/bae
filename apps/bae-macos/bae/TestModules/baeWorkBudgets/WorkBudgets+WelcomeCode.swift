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
    static let welcomeCodeExceptions: [[Exception]] = [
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
    ]
}
