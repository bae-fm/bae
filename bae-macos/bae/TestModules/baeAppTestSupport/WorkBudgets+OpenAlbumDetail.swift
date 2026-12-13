import BaeKitViews

/// The exceptions to the default budgets as an album's detail opens.
extension WorkBudgets {
    static let openAlbumDetailTurns = TurnException(
        interaction: .openAlbumDetail,
        turns: 3,
        reason:
            "the pilot records one turn for the click, one for the first layout of the full detail and one for the decoded cover"
    )

    /// Each view type over its default as the detail opens, by why.
    static let openAlbumDetailExceptions = exceptions(
        of: .openAlbumDetail,
        [
            (
                "the grid draws when the click selects the card and again when it places the detail at its measured height",
                [
                    "MacAlbumGrid": [.body: 2]
                ]
            ),
            (
                "the pilot records four placements each for the hosted detail and its slot, and eight alignment questions for the slot, across the opening and cover update",
                [
                    "AlbumDetailView": [.placement: 4],
                    "AlbumExpansionSlot": [.placement: 4, .alignment: 8],
                ]
            ),
            (
                "the cover shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 2]
                ]
            ),
            (
                "the pilot records repeated size, placement and alignment requests in the SwiftUI hosting transactions that lay out the window and the library",
                [
                    "LibraryView": [.size: 8, .placement: 8, .alignment: 16],
                    "MacAlbumGrid": [
                        .size: 8, .placement: 8, .alignment: 16,
                    ],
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
