import BaeKitViews

extension WorkBudgets {
    static let playOnSettingsReceiverTurns = TurnException(
        interaction: .playOnSettingsReceiver,
        turns: 6,
        reason:
            "The receiver row lays out for Connecting, its new Playing label and the end of the pending connection."
    )
    static let playOnSettingsReceiverExceptions = exceptions(
        of: .playOnSettingsReceiver,
        [
            (
                "The playback form redraws around its receiver row while it shows Connecting, then the receiver and playback reads mark it Playing.",
                [
                    "CastReceiversSection": [.body: 3],
                    "MacBoxRows": [.body: 15],
                    "MacButton": [.body: 3],
                    "MacCastRow": [.body: 3],
                    "MacCastRows": [.body: 3],
                    "MacIconButton": [.body: 3],
                    "MacItem": [.body: 3],
                    "MacMenuOpener": [.body: 3],
                    "MacMoreMenu": [.body: 3],
                    "MacSection": [.body: 3],
                    "SettingsFormSection": [.body: 15],
                ]
            )
        ]
    )
}
