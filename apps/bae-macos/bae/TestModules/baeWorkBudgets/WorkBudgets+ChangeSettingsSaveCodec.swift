import BaeKitViews

extension WorkBudgets {
    static let changeSettingsSaveCodecTurns = TurnException(
        interaction: .saveFormat(.changeCodec),
        turns: 5,
        reason:
            "The menu's panel lays out as it opens, the menu dismisses, the saving read refreshes the format list and the preset read changes the editor’s codec and name."
    )
    static let changeSettingsSaveCodecExceptions = exceptions(
        of: .saveFormat(.changeCodec),
        [
            (
                "The menu changes focus and the saving and preset reads redraw the format list, editor rows and new default name.",
                [
                    "MacBox": [.body: 2],
                    "MacBoxRows": [.body: 5],
                    "MacButton": [.body: 3],
                    "MacFieldRow": [.body: 2],
                    "MacPopUpButton": [.body: 7],
                    "MacRow": [.body: 3],
                    "MacSheet": [.body: 2],
                    "MacSheetFooter": [.body: 2],
                    "MacTextField": [.body: 2],
                    "SavePresetEditor": [.body: 2],
                ]
            ),
            (
                "The pop-up that was chosen from draws the choice at once, and again as its write returns.",
                ["PresetPopUpButton": [.body: 4]]
            ),
        ]
    )
}
