import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.openSettingsFromMore`.
extension WorkBudgets {
    /// Each view type over its default in this interaction.
    static let openSettingsFromMoreExceptions: [Exception] = exceptions(
        of: .openSettingsFromMore,
        [
            (
                "the push makes the page's views as it opens, and the environment the push gives them and the answers of the page's reads run them again",
                [
                    "IosLibraryScreen": [.body: 3],
                    "IosNavBar": [.body: 3],
                    "IosRow": [.body: 9],
                    "IosSwipeBack": [.body: 3],
                ]
            )
        ]
    )
}
