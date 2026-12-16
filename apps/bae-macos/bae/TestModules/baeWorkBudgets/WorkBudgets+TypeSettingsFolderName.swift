import BaeKitViews

extension WorkBudgets {
    static let typeSettingsFolderNameTurns = TurnException(
        interaction: .typeSettingsFolderName,
        turns: 4,
        reason:
            "The folder name field takes focus and changes its contents, then the saving read supplies the pattern for the preview."
    )
    static let typeSettingsFolderNameExceptions = exceptions(
        of: .typeSettingsFolderName,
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
