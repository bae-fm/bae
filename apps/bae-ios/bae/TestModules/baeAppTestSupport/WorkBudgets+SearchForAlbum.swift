extension WorkBudgets {
    static let searchForAlbumExceptions = exceptions(
        of: .searchForAlbum,
        [
            (
                "IosSearchResults starts its read and builds results when the read answers",
                ["IosSearchResults": [.body: 2]]
            )
        ]
    )
}
