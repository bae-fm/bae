import BaeKitViews

extension WorkBudgets {
    static let chooseStorageCacheLimitTurns = TurnException(
        interaction: .chooseStorageCacheLimit,
        turns: 3,
        reason:
            "the pop-up's menu panel lays out as it opens, the menu closes, and the storage read shows the chosen limit"
    )
}
