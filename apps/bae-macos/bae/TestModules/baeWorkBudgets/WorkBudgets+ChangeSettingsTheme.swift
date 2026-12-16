import BaeKitViews

extension WorkBudgets {
    static let changeSettingsThemeTurns = TurnException(
        interaction: .changeSettingsTheme,
        turns: 4,
        reason:
            "The pop-up opens before the new color scheme makes the Settings window lay out its controls again."
    )
}
