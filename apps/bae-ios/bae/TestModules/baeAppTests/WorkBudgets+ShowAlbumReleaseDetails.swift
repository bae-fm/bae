extension WorkBudgets {
    static let showAlbumReleaseDetailsExceptions = exceptions(
        of: .showAlbumReleaseDetails,
        [
            (
                "The details read draws its wait as the details scroll in, then its answer.",
                ["DetailReadContainer": [.body: 2]]
            )
        ]
    )
}
