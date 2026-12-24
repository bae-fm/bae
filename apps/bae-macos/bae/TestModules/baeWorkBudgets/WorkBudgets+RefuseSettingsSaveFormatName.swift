import BaeKitViews

extension WorkBudgets {
    static let refuseSettingsSaveFormatNameTurns = TurnException(
        interaction: .refuseSettingsSaveFormatName,
        turns: 4,
        reason:
            "The sheet lays out when the field takes focus and after the write adds the error under Name."
    )
    static let refuseSettingsSaveFormatNameExceptions = exceptions(
        of: .refuseSettingsSaveFormatName,
        [
            (
                "The Name field draws its focus ring as typing focuses it, then the typed name, then the red edge of a refused name.",
                ["BoxedField": [.body: 3]]
            ),
            (
                "Focusing and editing Name redraws the sheet. The refused write redraws it again to show the error and disable Done.",
                [
                    "MacBox": [.body: 3],
                    "MacBoxRows": [.body: 3],
                    "MacButton": [.body: 3],
                    "MacFieldRow": [.body: 3],
                    "MacPopUpButton": [.body: 3],
                    "MacRow": [.body: 3],
                    "MacSheet": [.body: 3],
                    "MacSheetFooter": [.body: 3],
                    "MacTextField": [.body: 3],
                    "SavePresetEditor": [.body: 3],
                ]
            ),
        ]
    )
}
