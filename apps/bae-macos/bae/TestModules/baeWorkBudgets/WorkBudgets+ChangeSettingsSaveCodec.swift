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

    static let changeSettingsSaveCodecStoringNameTurns = TurnException(
        interaction: .saveFormat(.changeCodecStoringName),
        turns: 3,
        reason:
            "The menu's panel lays out as it opens, the menu dismisses, and the reads of the two writes draw the typed name and the new codec."
    )
    static let changeSettingsSaveCodecStoringNameExceptions = exceptions(
        of: .saveFormat(.changeCodecStoringName),
        [
            (
                "The name's write redraws the format list with the typed name, and the codec's write redraws it with the new codec.",
                [
                    "FormatsSection": [.body: 2],
                    "MacBoxRows": [.body: 8],
                    "MacButton": [.body: 4],
                    "MacIconButton": [.body: 2],
                    "MacMenuOpener": [.body: 2],
                    "MacMoreMenu": [.body: 2],
                    "MacSection": [.body: 2],
                    "PresetRow": [.body: 2],
                    "SavePresetSummaryRow": [.body: 2],
                    "SettingsFormSection": [.body: 6],
                ]
            ),
            (
                "The menu changes focus, the editor redraws for the stored name and for the new codec, and the quality pop-up takes no press while the codec is written.",
                [
                    "MacBox": [.body: 2],
                    "MacFieldRow": [.body: 2],
                    "MacPopUpButton": [.body: 6],
                    "MacRow": [.body: 3],
                    "MacSheet": [.body: 2],
                    "MacSheetFooter": [.body: 2],
                    "MacTextField": [.body: 2],
                    "PresetBitDepthRow": [.body: 2],
                    "SavePresetEditor": [.body: 2],
                    "SavePresetSheet": [.body: 2],
                ]
            ),
            (
                "The pop-up that was chosen from draws the choice at once, and again as its write returns.",
                ["PresetPopUpButton": [.body: 4]]
            ),
        ]
    )

    static let changeSettingsSaveCodecRefusingNameTurns = TurnException(
        interaction: .saveFormat(.changeCodecRefusingName),
        turns: 6,
        reason:
            "The menu's panel lays out as it opens, the menu dismisses, the refused write adds the error under Name, and the saving and preset reads change the format list and the editor's codec."
    )
    static let changeSettingsSaveCodecRefusingNameExceptions = exceptions(
        of: .saveFormat(.changeCodecRefusingName),
        [
            (
                "The refused write shows the error under Name and disables Done, and the codec's write changes the editor's codec.",
                [
                    "MacBox": [.body: 2],
                    "MacBoxRows": [.body: 5],
                    "MacButton": [.body: 3],
                    "MacFieldRow": [.body: 2],
                    "MacSheet": [.body: 2],
                    "MacSheetFooter": [.body: 2],
                    "MacTextField": [.body: 2],
                    "SavePresetEditor": [.body: 2],
                ]
            ),
            (
                "The pop-up that was chosen from draws the choice at once, and again as its write returns, while the quality pop-up takes no press.",
                [
                    "MacPopUpButton": [.body: 6],
                    "PresetPopUpButton": [.body: 4],
                ]
            ),
        ]
    )
}
