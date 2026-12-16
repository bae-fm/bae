import BaeKitViews

extension WorkBudgets {
    static let disableSettingsCastExceptions = exceptions(
        of: .disableSettingsCast,
        [
            (
                "The countdown and conversion pop-ups redraw when the playback configuration changes, before the conversion pop-up disappears.",
                [
                    "MacPopUpButton": [.body: 3]
                ]
            )
        ]
    )
}
