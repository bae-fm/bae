import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.openSettingsFromMenu`.
extension WorkBudgets {
    /// Each view type over its default in this interaction.
    static let openSettingsFromMenuExceptions: [Exception] = exceptions(
        of: .openSettingsFromMenu,
        [
            (
                "the push makes the page's views as it opens, and the environment the push gives them and the answers of the page's reads run them again",
                [
                    "IosLibraryScreen": [.body: 2],
                    "IosNavBar": [.body: 2],
                    "IosRow": [.body: 8],
                    "IosSwipeBack": [.body: 2],
                ]
            )
        ]
    )
}
