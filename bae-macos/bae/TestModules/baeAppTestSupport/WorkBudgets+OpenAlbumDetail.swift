import BaeKitViews

/// The exceptions to the default budgets as an album's detail opens.
extension WorkBudgets {
    static let openAlbumDetailTurns = TurnException(
        interaction: .openAlbumDetail,
        turns: 4,
        reason:
            "the library lays out after selection and again when the page is ready. The grid then measures and places the detail, and the decoded cover updates its layout."
    )

    /// Each view type over its default as the detail opens, by why.
    static let openAlbumDetailExceptions = exceptions(
        of: .openAlbumDetail,
        [
            (
                "the detail host measures and places the panel at the opening and updates its layout when the decoded cover arrives",
                [
                    "AlbumDetailView": [.placement: 4],
                    "AlbumExpansionSlot": [.placement: 4, .alignment: 8],
                    "MacAlbumPanel": [.placement: 4],
                ]
            ),
            (
                "the header measures the linked artist names at their natural width before placing their line",
                [
                    "LinkedNamesText": [.size: 8],
                    "MacHeadArtists": [.size: 8],
                ]
            ),
            (
                "the cover shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 2]
                ]
            ),
            (
                "the library's SwiftUI stack asks for sizes as it lays out the grid",
                [
                    "LibraryView": [.placement: 7, .alignment: 14],
                    "MacAlbumGrid": [
                        .placement: 7, .alignment: 14,
                    ],
                ]
            ),
            (
                "the window's display-cycle observer and the SwiftUI hosts flush layout transactions. The existing window roots answer size and guide requests and are placed during those transactions.",
                [
                    "MacMainWindow": [
                        .size: 18, .placement: 9, .alignment: 27,
                    ],
                    "MacMainWindowContainer": [
                        .size: 9, .placement: 9, .alignment: 18,
                    ],
                    "MainWindowChrome": [
                        .size: 9, .placement: 9, .alignment: 18,
                    ],
                    "MainWindowRoot": [.size: 9, .placement: 9],
                ]
            ),
        ]
    )

    /// An exception for each number of `numbers`, which give each view
    /// type's numbers in `interaction` with why it needs them.
    static func exceptions(
        of interaction: Interaction,
        _ numbers: [(reason: String, views: [String: [ViewWork: Int]])]
    ) -> [Exception] {
        numbers.flatMap { reason, views in
            views.flatMap { view, works in
                works.map { work, number in
                    Exception(
                        view: view,
                        interaction: interaction,
                        work: work,
                        number: number,
                        reason: reason
                    )
                }
            }
        }
    }
}
