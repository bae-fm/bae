import BaeKitViews

extension WorkBudgets {
    static let openPlayOnExceptions = exceptions(
        of: .openPlayOn,
        [
            (
                "The pointer press dims the button before the picker opens.",
                ["IconHoverButtonStyle.Hovering": [.body: 2]]
            )
        ]
    )

    static let pairAirPlayPinThenPasswordExceptions = exceptions(
        of: .pairAirPlayPinThenPassword,
        [
            (
                "The window's sheet turns its field off to show Pairing…, then shows the password the receiver asks for, with a field of its own.",
                [
                    "MacButton": [.body: 6],
                    "MacMainWindow": [.body: 2],
                    "MacMainWindowContainer": [.body: 2],
                    "MacPlaybackCastCodeEntry": [.body: 3],
                    "MacPlaybackCastPin": [.body: 2],
                    "MacSheet": [.body: 3],
                    "MacSheetFooter": [.body: 3],
                    "ModalHosted": [.body: 6],
                    "PlaybackFailureAlert": [.body: 2],
                ]
            ),
            (
                "The PIN field turns off, then drops its focus ring.",
                ["MacPinField": [.body: 2]]
            ),
        ]
    )

    static let pairAirPlayRefusedPinExceptions = exceptions(
        of: .pairAirPlayRefusedPin,
        [
            (
                "The window's sheet turns its field off to show Pairing…, then turns it back on with the line about the refused PIN.",
                [
                    "MacButton": [.body: 6],
                    "MacMainWindow": [.body: 2],
                    "MacMainWindowContainer": [.body: 2],
                    "MacPlaybackCastCodeEntry": [.body: 3],
                    "MacPlaybackCastPin": [.body: 2],
                    "MacSheet": [.body: 3],
                    "MacSheetFooter": [.body: 3],
                    "ModalHosted": [.body: 6],
                    "PlaybackFailureAlert": [.body: 2],
                ]
            ),
            (
                "The PIN field turns off and drops its focus ring, then turns on and rings a box as it takes the keyboard back.",
                ["MacPinField": [.body: 4]]
            ),
        ]
    )

    static let pairAirPlayRefusedPasswordExceptions = exceptions(
        of: .pairAirPlayRefusedPassword,
        [
            (
                "The window's sheet turns its field off to show Pairing…, then turns it back on with the line about the refused password.",
                [
                    "FieldColumn": [.body: 2],
                    "MacButton": [.body: 6],
                    "MacMainWindow": [.body: 2],
                    "MacMainWindowContainer": [.body: 2],
                    "MacPlaybackCastCodeEntry": [.body: 3],
                    "MacPlaybackCastPin": [.body: 2],
                    "MacSheet": [.body: 3],
                    "MacSheetFooter": [.body: 3],
                    "MacTextField": [.body: 2],
                    "ModalHosted": [.body: 6],
                    "PlaybackFailureAlert": [.body: 2],
                ]
            )
        ]
    )
}
