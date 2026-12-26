import BaeKitViews

extension WorkBudgets {
    /// Each view type over its default as albums arrive above the rows on
    /// screen in the scrolled grid, by why.
    static let albumsArriveAboveExceptions: [Exception] = exceptions(
        of: .albumsArriveAbove,
        albumsArriveInFlatGridNumbers
    )

    /// Each view type over its default as an album arrives at the grid's top,
    /// by why.
    static let albumArrivesAtTopExceptions: [Exception] = exceptions(
        of: .albumArrivesAtTop,
        albumsArriveInFlatGridNumbers
    )

    /// Each view type over its default as albums arrive above the rows on
    /// screen in the scrolled grid grouped by artist, by why.
    static let albumsArriveAboveInGroupsExceptions: [Exception] = exceptions(
        of: .albumsArriveAboveInGroups,
        [
            (
                "the rows, the count and the headings are read apart: each gives the grid its own change, and a card moves to its artist's section as the headings answer",
                [
                    "AlbumGrid": [.body: 2],
                    "AlbumTiles": [.body: 3],
                    "GroupedSection": [.body: 3],
                    "IosAlbumGrid": [.body: 3],
                    "IosAlbumTile": [.body: 32],
                    "IosArtistGroupHeading": [.body: 3],
                    "KeptListRows": [.body: 5],
                ]
            )
        ]
    )

    private static let albumsArriveInFlatGridNumbers = [
        (
            "the count and the rows are read apart: the count adds places to the grid, and the rows give each place its album",
            [
                "KeptListRows": [ViewWork.body: 2]
            ]
        )
    ]
}
