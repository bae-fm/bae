/// An interaction with the welcome while the computer that keeps the code's
/// library does not answer, which one interaction test performs.
enum UnreachedComputerInteraction: Hashable {
    /// Core's state says that the computer stopped answering a join, and the
    /// wait says so under its code.
    case followJoin
    /// A tap on Try again on the Enter code sheet restores again.
    case tryCodeAgain
    /// A tap on Try again in the alert over the welcome restores the saved
    /// code's library again.
    case trySavedCodeAgain
    /// A tap on Try again on the restore-over screen restores again.
    case tryRestoreOverAgain
    /// A tap on Open Settings on the Enter code sheet opens bae's settings.
    case openSettingsFromCode
    /// A tap on Open Settings in the alert over the welcome opens bae's
    /// settings and closes the alert.
    case openSettingsFromSavedCode
    /// A tap on Cancel in the alert over the welcome closes it.
    case cancelSavedCode
}

/// The exceptions to the default budgets for those interactions.
extension WorkBudgets {
    static let unreachedComputerExceptions: [Exception] =
        [
            UnreachedComputerInteraction.tryCodeAgain, .trySavedCodeAgain, .tryRestoreOverAgain,
        ]
        .flatMap { interaction in
            exceptions(
                of: .unreachedComputer(interaction),
                [
                    (
                        "the running step takes the screen as the restore starts again, and draws its line again as the connecting state arrives",
                        runningRestoreBodies
                    )
                ]
            )
        }
        + [
            UnreachedComputerInteraction.trySavedCodeAgain, .openSettingsFromSavedCode,
            .cancelSavedCode,
        ]
        .flatMap { interaction in
            exceptions(
                of: .unreachedComputer(interaction),
                [
                    (
                        "the alert runs its body as its button closes it, and again as the welcome takes it away",
                        ["IosAlert": [.body: 2]]
                    )
                ]
            )
        }
        + [
            UnreachedComputerInteraction.openSettingsFromSavedCode, .cancelSavedCode,
        ]
        .flatMap { interaction in
            exceptions(
                of: .unreachedComputer(interaction),
                [
                    (
                        "the welcome takes the flow's place, and lists the saved codes once it has read them",
                        [
                            "IosList": [.body: 3],
                            "IosSection": [.body: 3],
                            "SavedCodesSection": [.body: 2],
                        ]
                    )
                ]
            )
        }
}
