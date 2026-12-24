import BaeKitViews

extension WorkBudgets {
    /// Why the format editor's Name field runs its body twice when the person
    /// types a name in it.
    static let typedFormatNameReason =
        "The Name field draws its focus ring as typing focuses it, then the typed name."

    static let renameSettingsSaveFormatTurns = TurnException(
        interaction: .renameSettingsSaveFormat,
        turns: 4,
        reason:
            "The field changes as the person edits it and releases focus, then the two saving reads update the list and the editor."
    )
    static let renameSettingsSaveFormatExceptions = exceptions(
        of: .renameSettingsSaveFormat,
        [
            (typedFormatNameReason, ["BoxedField": [.body: 2]]),
            (
                "The editor redraws for the draft and field focus, and the two saving reads redraw the list and editor with the stored name.",
                [
                    "MacBox": [.body: 3],
                    "MacBoxRows": [.body: 6],
                    "MacButton": [.body: 4],
                    "MacFieldRow": [.body: 3],
                    "MacPopUpButton": [.body: 6],
                    "MacRow": [.body: 4],
                    "MacSheet": [.body: 3],
                    "MacSheetFooter": [.body: 3],
                    "MacTextField": [.body: 3],
                    "SavePresetEditor": [.body: 3],
                ]
            ),
        ]
    )
}
