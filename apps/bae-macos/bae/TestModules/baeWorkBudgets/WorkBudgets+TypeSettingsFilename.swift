import BaeKitViews

extension WorkBudgets {
    static let typeSettingsFilenameTurns = TurnException(
        interaction: .typeSettingsFilename,
        turns: 4,
        reason:
            "The name field takes focus and changes its contents, then the saving read supplies the pattern for the preview."
    )
    static let typeSettingsFilenameExceptions = exceptions(
        of: .typeSettingsFilename,
        [
            (
                "The field redraws when it takes focus, when the text changes and when the saving read updates the preview.",
                [
                    "MacFileNameField": [.body: 3]
                ]
            )
        ]
    )
}
