import BaeKitViews
/// The exceptions to the default budgets of the interactions that send an
/// AirPlay receiver a code: `Interaction.pairAirPlayPinThenPassword` and
/// `Interaction.pairAirPlayRefusedPin`.
extension WorkBudgets {
    /// Each view type over its default in these interactions.
    static let pairAirPlayCodeExceptions: [Exception] =
        exceptions(
            of: .pairAirPlayPinThenPassword,
            [
                (
                    "Pair turns the PIN's boxes off while the code is out, then a field for the password replaces them and takes the keyboard",
                    [
                        "IosPinField": [.body: 3],
                        "IosPlaybackCastCodeEntry": [.body: 4],
                        "IosPlaybackCastPin": [.body: 2],
                        "IosSection": [.body: 4],
                        "IosSheet": [.body: 5],
                        "PinBoxes": [.body: 2],
                    ]
                )
            ]
        )
        + exceptions(
            of: .pairAirPlayRefusedPin,
            [
                (
                    "Pair turns the PIN's boxes off while the code is out, then the refusal turns them on again with its line and the keyboard",
                    [
                        "IosPinField": [.body: 4],
                        "IosPlaybackCastCodeEntry": [.body: 4],
                        "IosPlaybackCastPin": [.body: 2],
                        "IosSection": [.body: 4],
                        "IosSheet": [.body: 4],
                        "PinBoxes": [.body: 3],
                    ]
                )
            ]
        )
}
