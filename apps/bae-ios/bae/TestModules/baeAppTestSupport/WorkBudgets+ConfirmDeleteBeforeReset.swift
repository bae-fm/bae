import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.storage(.confirmDeleteBeforeReset)`.
extension WorkBudgets {
    /// Each view type over its default in this interaction.
    static let confirmDeleteBeforeResetExceptions: [Exception] = exceptions(
        of: .storage(.confirmDeleteBeforeReset),
        [
            (
                "the page runs again as the question closes, as the row turns off, and as the measurement stops counting the old data",
                [
                    "BeforeResetSection": [.body: 3],
                    "IosList": [.body: 5],
                    "IosRow": [.body: 8],
                    "IosSection": [.body: 5],
                    "IosSwitch": [.body: 3],
                ]
            )
        ]
    )
}
