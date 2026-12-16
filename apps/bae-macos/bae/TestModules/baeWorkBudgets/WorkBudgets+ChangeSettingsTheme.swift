import BaeKitViews

extension WorkBudgets {
    static let changeSettingsThemeTurns = TurnException(
        interaction: .changeSettingsTheme,
        turns: 4,
        reason:
            "The pop-up opens before the new color scheme makes the Settings window lay out its controls again."
    )
    static let changeSettingsThemeExceptions = exceptions(
        of: .changeSettingsTheme,
        [
            (
                "The Theme pop-up redraws as the menu opens and as the window changes color scheme.",
                [
                    "MacPopUpButton": [.body: 3]
                ]
            )
        ]
    )
}
