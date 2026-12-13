import BaeKitViews

/// The exceptions to the default budgets as an album's detail opens.
extension WorkBudgets {
    /// The detail's opening lays the window out in more turns than the
    /// default.
    static let openAlbumDetailTurns = TurnException(
        interaction: .openAlbumDetail,
        turns: 6,
        reason:
            "the click, core's answer of where the open card stands, the read of the album's page and the detail's height each lay the window out in a turn of their own, and AppKit lays it out in one or two more turns in which no view runs its body"
    )

    /// Each view type over its default as the detail opens, by why.
    static let openAlbumDetailExceptions = exceptions(
        of: .openAlbumDetail,
        [
            (
                "the detail runs its body before its read answers and again with the answer",
                [
                    "AlbumDetailView": [.body: 2]
                ]
            ),
            (
                "the slot's frames and the detail's alerts ask the detail its size and its alignment several times in each layout",
                [
                    "AlbumDetailView": [
                        .size: 14, .placement: 7, .alignment: 28,
                    ],
                    "MacAlbumPanel": [.alignment: 24],
                ]
            ),
            (
                "the cover shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 2]
                ]
            ),
            (
                "the window's hosting view asks its root its size and places it two times in each turn, and the alerts and backgrounds between them ask for alignment guides",
                [
                    "LibraryView": [.size: 13, .placement: 13, .alignment: 26],
                    "MacAlbumGrid": [
                        .size: 13, .placement: 13, .alignment: 26,
                    ],
                    "MacMainWindow": [
                        .size: 26, .placement: 13, .alignment: 39,
                    ],
                    "MacMainWindowContainer": [
                        .size: 13, .placement: 13, .alignment: 26,
                    ],
                    "MainWindowChrome": [
                        .size: 13, .placement: 13, .alignment: 26,
                    ],
                    "MainWindowRoot": [
                        .size: 13, .placement: 13, .alignment: 13,
                    ],
                ]
            ),
            (
                "the grid draws again for the click, for core's place of the card and for the detail's height",
                [
                    "MacAlbumGrid": [.body: 3]
                ]
            ),
        ]
    )

    /// An exception for each number of `numbers`, which give each view
    /// type's numbers in `interaction` with why it needs them.
    private static func exceptions(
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
