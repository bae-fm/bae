import BaeKitViews

extension WorkBudgets {
    static let retryFailedAlbumsExceptions = exceptions(
        of: .retryFailedAlbums,
        [
            (
                "the new grid draws as it takes the failure's place, again as the list's count answers and again as its rows answer",
                ["MacAlbumGrid": [.body: 3]]
            )
        ]
    )
}
