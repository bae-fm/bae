import BaeKitViews

/// The exceptions to the default budgets as an album's detail opens.
extension WorkBudgets {
    /// The detail's opening lays the window out in more turns than the
    /// default.
    static let openAlbumDetailTurns = TurnException(
        interaction: .openAlbumDetail,
        turns: 8,
        reason:
            "the click, the detail's slot, the read of the album's page and the cover's picture each lay the window out in a turn of their own, and the grid lays it out again for each of core's answers of where the open card stands, which arrive in one or several deliveries"
    )

    /// Each view type over its default as the detail opens, by why.
    static let openAlbumDetailExceptions = exceptions(
        of: .openAlbumDetail,
        [
            (
                "the detail runs its body before its read answers and again with the answer, and on the first open in the app a third time as its slot changes",
                [
                    "AlbumDetailView": [.body: 3]
                ]
            ),
            (
                "SwiftUI's stacks ask each child its size several times, and its alignment at every level of the layout above it",
                [
                    "AlbumDetailView": [
                        .size: 14, .placement: 7, .alignment: 42,
                    ],
                    "Artwork": [.alignment: 46],
                    "BoxedIconFace": [.alignment: 48],
                    "ImagePlaceholderView": [.alignment: 25],
                    "LinkedNamesText": [.size: 28, .alignment: 97],
                    "MacAlbumActions": [.size: 20, .alignment: 76],
                    "MacAlbumHeader": [.size: 20, .alignment: 66],
                    "MacAlbumHeaderContainer": [.size: 20, .alignment: 66],
                    "MacAlbumPanel": [
                        .size: 10, .placement: 5, .alignment: 48,
                    ],
                    "MacButton": [.size: 151, .alignment: 250],
                    "MacCloseButton": [.alignment: 16],
                    "MacEyebrow": [.size: 240, .alignment: 792],
                    "MacHeadArtists": [.size: 28, .alignment: 97],
                    "MacMenuOpener": [.alignment: 48],
                    "MacMoreMenu": [.size: 25, .alignment: 101],
                    "MacTrackColumns": [.alignment: 66],
                    "PrimaryButtonStyle.Face": [.size: 25, .alignment: 101],
                    "SecondaryButtonStyle.Face": [
                        .size: 25, .alignment: 101,
                    ],
                ]
            ),
            (
                "the slot runs as it is made, as the detail says it has read what it shows and which album it shows, and as the detail gives its height",
                [
                    "AlbumExpansionSlot": [.body: 4]
                ]
            ),
            (
                "the cover shows its placeholder until its picture decodes, and the detail's second run on the first open builds it again",
                [
                    "Artwork": [.body: 3],
                    "ImagePlaceholderView": [.body: 2],
                ]
            ),
            (
                "the main window lays out again in each turn in which the grid or the detail's slot changes, and its stacks ask each child several times",
                [
                    "LibraryView": [
                        .size: 14, .placement: 14, .alignment: 28,
                    ],
                    "MacAlbumGrid": [
                        .size: 14, .placement: 14, .alignment: 28,
                    ],
                    "MacMainWindow": [
                        .size: 38, .placement: 15, .alignment: 45,
                    ],
                    "MacMainWindowContainer": [
                        .size: 23, .placement: 15, .alignment: 38,
                    ],
                    "MainWindowChrome": [
                        .size: 31, .placement: 15, .alignment: 46,
                    ],
                    "MainWindowRoot": [
                        .size: 31, .placement: 15, .alignment: 31,
                    ],
                ]
            ),
            (
                "on the first open in the app the album's detail runs its body a second time as its read answers, which builds this again",
                [
                    "LinkedNamesText": [.body: 2],
                    "MacAlbumActions": [.body: 2],
                    "MacAlbumHeader": [.body: 2],
                    "MacAlbumHeaderContainer": [.body: 2],
                    "MacAlbumPanel": [.body: 2],
                    "MacButton": [.body: 6],
                    "MacCloseButton": [.body: 2],
                    "MacHeadArtists": [.body: 2],
                    "MacMenuOpener": [.body: 2],
                    "MacMoreMenu": [.body: 2],
                    "MacTrackColumns": [.body: 2],
                    "PrimaryButtonStyle.Face": [.body: 2],
                    "SecondaryButtonStyle.Face": [.body: 2],
                    "ShadowedFace": [.body: 149],
                ]
            ),
            (
                "the grid draws again for the click, for core's place of the card, for the detail's slot and for the detail's height",
                [
                    "MacAlbumGrid": [.body: 4]
                ]
            ),
            (
                "the root of each hosted slot and of the heading runs again each time the grid draws and sets its root anew",
                [
                    "ModalHosted": [.body: 15]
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
