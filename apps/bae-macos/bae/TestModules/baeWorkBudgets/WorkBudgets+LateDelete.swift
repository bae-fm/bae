import WorkBudgetTable

/// A delete asked from an album's page that core answers after the person
/// moved on.
enum LateDeleteInteraction: Hashable, Sendable {
    /// Delete release, then Close: core refuses the delete, and the app's
    /// alert says so.
    case refuseReleaseAfterClose
    /// Delete album…, then Close: core refuses the delete, and the app's
    /// alert says so.
    case refuseAlbumAfterClose
    /// Delete release, then a click on another album's card: the release is
    /// deleted, and the other album's page stays open.
    case finishReleaseOverAnotherAlbum
}

extension WorkBudgets {
    static let lateDeleteExceptions: [[Exception]] = [
        refusedAfterCloseExceptions(of: .refuseReleaseAfterClose),
        refusedAfterCloseExceptions(of: .refuseAlbumAfterClose),
        exceptions(
            of: .lateDelete(.finishReleaseOverAnotherAlbum),
            [
                (
                    "the grid draws as the selection moves to the other album, and again as that album's detail settles into its row",
                    [
                        "MacAlbumGrid": [.body: 2]
                    ]
                )
            ]
        ),
    ]

    /// A refused delete's page is closed by its Close button before the
    /// alert shows.
    private static func refusedAfterCloseExceptions(
        of interaction: LateDeleteInteraction
    ) -> [Exception] {
        exceptions(
            of: .lateDelete(interaction),
            [
                (
                    "the grid draws as the album stops being open, and again as the closing spring ends and the detail leaves it",
                    [
                        "MacAlbumGrid": [.body: 2]
                    ]
                )
            ]
        )
    }
}
