import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.openLibraryPage`.
extension WorkBudgets {
    /// Each view type over its default in this interaction.
    static let openLibraryPageExceptions: [Exception] = exceptions(
        of: .openLibraryPage,
        [
            (
                "the push makes the page's views as it opens, and the environment the push gives them and the answers of the page's reads run them again",
                [
                    "IosList": [.body: 5],
                    "IosNavBar": [.body: 3],
                    "IosRow": [.body: 16],
                    "IosScreen": [.body: 4],
                    "IosSection": [.body: 5],
                    "IosSwipeBack": [.body: 3],
                    "LibrarySettingsScreen": [.body: 3],
                ]
            )
        ]
    )
}
