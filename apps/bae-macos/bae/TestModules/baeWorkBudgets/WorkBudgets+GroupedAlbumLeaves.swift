import BaeKitViews

extension WorkBudgets {
    static let groupedAlbumLeavesExceptions = exceptions(
        of: .groupedAlbumLeaves,
        [
            (
                "the grid draws as the list's count, its artists' groups and its rows arrive, and keeps its rows until all three have",
                [
                    "MacAlbumGrid": [.body: 3]
                ]
            )
        ]
    )
}
