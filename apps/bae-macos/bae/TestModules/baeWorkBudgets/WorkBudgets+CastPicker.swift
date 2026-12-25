import BaeKitViews

/// What the person does in the Play on popover, besides opening it.
enum CastPickerInteraction: Hashable, Sendable {
    /// A click on a receiver plays on it, and the popover closes once it
    /// connects.
    case playOnReceiver
    /// Disconnect stops playing on the receiver and closes the popover.
    case disconnect
    /// Escape closes the popover while its cast connects.
    case pressEscape
    /// Details, under why the last receiver stopped, opens the causes.
    case openFailureDetails
}

extension WorkBudgets {
    /// The totals of `layoutQuestionTotals` for the interactions of the Play
    /// on popover.
    static let castPickerQuestionTotals: [Interaction: Int] = [
        // The row's line and spinner answer as it says Connecting…, then the
        // rows and Disconnect as the receiver plays.
        .castPicker(.playOnReceiver): 99,
        .castPicker(.disconnect): 0,
        .castPicker(.pressEscape): 0,
        // The alert's panel of causes answers as the alert opens.
        .castPicker(.openFailureDetails): 8,
    ]

    static let castPickerTurnExceptions = [
        TurnException(
            interaction: .castPicker(.playOnReceiver),
            turns: 4,
            reason:
                "The press dims the row, the row says Connecting…, the receiver plays and the popover closes."
        )
    ]

    static let castPickerExceptions: [[Exception]] = [
        exceptions(
            of: .castPicker(.playOnReceiver),
            [
                (
                    "The row says Connecting… with a spinner, then Playing with Disconnect as the receiver answers, and the popover closes.",
                    [
                        "MacCastPopover": [.body: 2],
                        "MacCastRow": [.body: 3],
                        "MacCastRows": [.body: 2],
                        "MacItem": [.body: 3],
                    ]
                ),
                (
                    "The Play on button's tooltip says bae is connecting, its glyph turns to the accent as playback moves, its tooltip says Playing, and its popover closes.",
                    ["CastButton": [.body: 4], "MacIconButton": [.body: 5]]
                ),
                (
                    "The popover's face draws again as its rows change and as it closes.",
                    ["MacPopoverFace": [.body: 4]]
                ),
            ]
        ),
        exceptions(
            of: .castPicker(.disconnect),
            [
                (
                    "The press dims Disconnect before the popover closes.",
                    ["MacBorderlessButtonStyle.Face": [.body: 2]]
                )
            ]
        ),
        exceptions(
            of: .castPicker(.openFailureDetails),
            [
                (
                    "The press dims Details before the alert opens.",
                    ["MacBorderlessButtonStyle.Face": [.body: 2]]
                )
            ]
        ),
    ]
}
