import BaeKitViews

/// The exceptions to the default budgets as an album's detail opens.
extension WorkBudgets {
    static let openAlbumDetailTurns = TurnException(
        interaction: .openAlbumDetail,
        turns: 5,
        reason:
            "the library lays out after selection and again when the page is ready. The grid then measures and places the detail, and the decoded cover updates its layout. On the first opening after launch, AppKit can lay the window out after the click in a turn of its own."
    )

    /// Each view type over its default as the detail opens, by why.
    static let openAlbumDetailExceptions = exceptions(
        of: .openAlbumDetail,
        [
            (
                "the cover shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 2]
                ]
            ),
            (
                "SwiftUI's vertical stacks place their children and ask for alignment guides while they work out their own sizes. The library and grid answer again when the stacks place their children in the window.",
                [
                    "LibraryView": [.placement: 7, .alignment: 14],
                    "MacAlbumGrid": [
                        .placement: 7, .alignment: 14,
                    ],
                ]
            ),
            (
                "SwiftUI's hosting transactions compute root geometry, and AppKit lays out the same hosts during its display cycle. Both paths measure and place the window roots and ask for their alignment guides. The first opening after launch can take two passes more than a later one.",
                [
                    "MacMainWindow": [
                        .size: 22, .placement: 11, .alignment: 33,
                    ],
                    "MacMainWindowContainer": [
                        .size: 11, .placement: 11, .alignment: 22,
                    ],
                    "MainWindowChrome": [
                        .size: 11, .placement: 11, .alignment: 22,
                    ],
                    "MainWindowRoot": [.size: 11, .placement: 11],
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
