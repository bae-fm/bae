import BaeKitViews

extension WorkBudgets {
    static let chooseSettingsPaneByArrowKeyTurns = TurnException(
        interaction: .settings(.chooseSettingsPaneByArrowKey),
        turns: 3,
        reason:
            "The window lays out as the Library pane opens and again as its reads answer."
    )

    static let chooseSettingsPaneByArrowKeyExceptions = exceptions(
        of: .settings(.chooseSettingsPaneByArrowKey),
        [
            (
                "The Library pane draws its rows again as its reads of the library's name and rating systems answer.",
                [
                    "LibraryNameValue": [.body: 2],
                    "MacBoxRows": [.body: 5],
                    "RatingSystemsSection": [.body: 2],
                    "SettingsFormSection": [.body: 5],
                ]
            )
        ]
    )
}
