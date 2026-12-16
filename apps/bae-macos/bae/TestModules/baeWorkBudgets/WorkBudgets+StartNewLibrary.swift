import BaeKitViews

extension WorkBudgets {
    static let startNewLibraryTurns = TurnException(
        interaction: .startNewLibrary,
        turns: 3,
        reason:
            "the name step replaces the chooser and lays out as the name field takes focus"
    )

    static let startNewLibraryExceptions = exceptions(
        of: .startNewLibrary,
        [
            (
                "the name field runs once when it appears and once when it takes focus",
                [
                    "BoxedField": [.body: 2]
                ]
            )
        ]
    )
}
