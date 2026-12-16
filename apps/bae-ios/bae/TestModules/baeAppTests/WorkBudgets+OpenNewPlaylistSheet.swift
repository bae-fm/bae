import BaeKitViews

/// The exceptions to the default budgets for `.openNewPlaylistSheet`.
extension WorkBudgets {
    static let openNewPlaylistSheetExceptions: [Exception] = exceptions(
        of: .openNewPlaylistSheet,
        [
            (
                "the page's header, its buttons and its entries run as the page is made and again as its head read and its entries read answer",
                [
                    "IosSheet": [.body: 2]
                ]
            )
        ]
    )
}
