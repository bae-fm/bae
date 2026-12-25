import BaeKitViews

extension WorkBudgets {
    static let scrollEndsRevealExceptions = exceptions(
        of: .scrollEndsReveal,
        [
            (
                "the grid draws as it opens the album's detail and again as the album's page reaches the detail's slot",
                [
                    "MacAlbumGrid": [.body: 2]
                ]
            )
        ]
    )
}
