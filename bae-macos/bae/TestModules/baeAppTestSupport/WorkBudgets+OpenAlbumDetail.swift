import BaeKitViews

/// The exceptions to the default budgets as an album's detail opens.
extension WorkBudgets {
    static let openAlbumDetailTurns = TurnException(
        interaction: .openAlbumDetail,
        turns: 3,
        reason:
            "the click, the first layout of the full detail and the decoded cover each lay out in a turn of their own"
    )

    /// Each view type over its default as the detail opens, by why.
    static let openAlbumDetailExceptions = exceptions(
        of: .openAlbumDetail,
        [
            (
                "the click changes selection and the detail's first answers change which rows the grid draws",
                [
                    "MacAlbumGrid": [.body: 2]
                ]
            ),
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
                "SwiftUI's hosting transactions size and place the same window roots and ask for their guides without rerunning their bodies. The library's stack asks for sizes again as it places its children.",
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
