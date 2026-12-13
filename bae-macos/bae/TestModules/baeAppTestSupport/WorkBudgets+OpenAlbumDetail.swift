import BaeKitViews

/// The exceptions to the default budgets as an album's detail opens.
extension WorkBudgets {
    /// The detail's opening lays the window out in more turns than the
    /// default.
    static let openAlbumDetailTurns = TurnException(
        interaction: .openAlbumDetail,
        turns: 5,
        reason:
            "the click, the detail's slot, the read of the album's page and the cover's picture each lay the window out in a turn of their own, and the grid lays it out again for each of core's answers of where the open card stands, which arrive in one or several deliveries"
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
                "SwiftUI's stacks in the panel ask each child its size several times, and its alignment at every level of the panel above it",
                [
                    "AlbumDetailView": [
                        .size: 14, .placement: 7, .alignment: 28,
                    ],
                    "Artwork": [.alignment: 16],
                    "BoxedIconFace": [.alignment: 25],
                    "LinkedNamesText": [.size: 22, .alignment: 62],
                    "MacAlbumActions": [.size: 16, .alignment: 42],
                    "MacAlbumHeader": [.size: 16, .alignment: 34],
                    "MacAlbumHeaderContainer": [.size: 16, .alignment: 34],
                    "MacAlbumPanel": [.alignment: 24],
                    "MacButton": [.size: 121, .alignment: 149],
                    "MacHeadArtists": [.size: 22, .alignment: 62],
                    "MacMenuOpener": [.alignment: 25],
                    "MacMoreMenu": [.size: 20, .alignment: 62],
                    "PrimaryButtonStyle.Face": [.size: 20, .alignment: 62],
                    "SecondaryButtonStyle.Face": [.size: 20, .alignment: 62],
                ]
            ),
            (
                "the cover shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 2]
                ]
            ),
            (
                "the main window lays out again in each turn in which the grid or the detail's slot changes, and its stacks ask each child several times",
                [
                    "LibraryView": [.size: 12, .placement: 12, .alignment: 24],
                    "MacAlbumGrid": [
                        .size: 12, .placement: 12, .alignment: 24,
                    ],
                    "MacMainWindow": [
                        .size: 24, .placement: 12, .alignment: 36,
                    ],
                    "MacMainWindowContainer": [
                        .size: 12, .placement: 12, .alignment: 24,
                    ],
                    "MainWindowChrome": [
                        .size: 12, .placement: 12, .alignment: 24,
                    ],
                    "MainWindowRoot": [
                        .size: 12, .placement: 12, .alignment: 12,
                    ],
                ]
            ),
            (
                "the grid draws again for the click, for core's place of the card and for the detail's height",
                [
                    "MacAlbumGrid": [.body: 3]
                ]
            ),
            (
                "the library heading gives each of its hosted views a new root each time the grid draws",
                [
                    "ModalHosted": [.body: 10]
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
