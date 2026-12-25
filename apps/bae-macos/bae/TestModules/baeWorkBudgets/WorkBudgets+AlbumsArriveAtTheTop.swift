import BaeKitViews

extension WorkBudgets {
    static let albumsArriveAtTheTopExceptions = exceptions(
        of: .albumsArriveAtTheTop,
        [
            (
                "the grid draws the list's new rows, and again as core places the open album's card among them",
                [
                    "MacAlbumGrid": [.body: 2]
                ]
            )
        ]
    )
}
