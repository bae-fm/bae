import BaeKitViews

extension WorkBudgets {
    static let startNewLibraryTurns = TurnException(
        interaction: .welcome(.startNewLibrary),
        turns: 3,
        reason:
            "the name step replaces the chooser and lays out as the name field takes focus"
    )
}
