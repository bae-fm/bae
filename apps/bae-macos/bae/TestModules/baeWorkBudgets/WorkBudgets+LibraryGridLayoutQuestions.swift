extension WorkBudgets {
    /// The totals of `layoutQuestionTotals` for the interactions of the
    /// Library's albums, artists and composers.
    static let libraryGridLayoutQuestionTotals: [Interaction: Int] = [
        .libraryGrid(.fullWidthFromViewMenu): 66,
        // Repeats count 422 or 436.
        .libraryGrid(.artistsFromViewMenu): 436,
        .libraryGrid(.showArtists): 503,
        .libraryGrid(.showComposers): 233,
        // The grid's heading counts its controls as a view of their own
        // (MacLibraryHeadingControls).
        .libraryGrid(.showAlbums): 371,
        .libraryGrid(.showAlbumsAfterArtistScroll): 395,
        .libraryGrid(.returnToArtistsFromAlbums): 1646,
        .libraryGrid(.returnToArtistsFromComposers): 1416,
        .libraryGrid(.showComposersAfterArtistScroll): 1007,
        .libraryGrid(.showEmptyComposers): 173,
        .libraryGrid(.showUnreadableComposers): 439,
        // The empty library draws the shared placeholder, whose stacks ask
        // more layout questions than the one column it replaced.
        .libraryGrid(.showEmptyAlbums): 926,
        .libraryGrid(.showUnreadableAlbums): 1331,
        .libraryGrid(.reverseAlbumSort): 64,
        .libraryGrid(.addAlbumSortCriterion): 313,
        .libraryGrid(.changeAlbumSortField): 294,
        .libraryGrid(.removeAlbumSortCriterion): 208,
        // The rows are identified by their artists, so a new order builds the
        // rows of the artists it brings, and each asks for its own layout.
        .libraryGrid(.reverseArtistSort): 130,
        .libraryGrid(.changeArtistSortField): 351,
        .libraryGrid(.reverseComposerSort): 60,
        .libraryGrid(.readComposerSortOverArtists): 0,
        // A scrolled grid's heading is collapsed, so more artist headings
        // and cards are on screen than at the top, and the click asks 113.
        .libraryGrid(.groupAlbumsByArtist): 113,
        .libraryGrid(.ungroupAlbums): 80,
        // The albums view, a child view whose layout counts on its own, asks 4.
        .libraryGrid(.scrollAlbumGrid): 28,
        .libraryGrid(.scrollAlbumGridToUnreadRows): 12,
        .libraryGrid(.scrollAlbumGridFarAsSidePaneOpens): 12,
        .libraryGrid(.retryFailedAlbums): 234,
        // 8 of the questions are the albums view's.
        .libraryGrid(.scrollGroupedAlbumGrid): 59,
        // In the Library alone, a pick changes only the tints of AppKit's
        // cards, which asks SwiftUI no layout question.
        .libraryGrid(.pickAlbumCard): 0,
        .libraryGrid(.unpickAlbumCard): 0,
        .libraryGrid(.pickAlbumCardRange): 0,
        .libraryGrid(.playAlbumFromCardMenu): 239,
        .libraryGrid(.openCardOptionsMenu): 49,
        .libraryGrid(.revealMovedAlbum): 112,
        .libraryGrid(.albumsArriveAtTheTop): 0,
        // The window's views answer for each of the two widths, and once more
        // as the scroll brings the late card in.
        .libraryGrid(.scrollDuringColumnChange): 60,
        .libraryGrid(.resizeGridColumns): 24,
        .libraryGrid(.resizeGridHeight): 42,
        // The opening detail's track rows ask most of them.
        .libraryGrid(.scrollEndsReveal): 311,
        .libraryGrid(.revealTrack): 299,
        .libraryGrid(.groupedAlbumLeaves): 0,
        // The add badge's overlay asks the queue button for its alignment
        // guides as the window lays out once.
        .libraryGrid(.addAlbumToQueueFromCardMenu): 32,
        .libraryGrid(.addAlbumNextFromCardMenu): 32,
        // AppKit can lay out the controls again as the sheet takes focus.
        .libraryGrid(.askToDeleteAlbumFromCardMenu): 32,
        .libraryGrid(.deleteAlbum): 80,
        .libraryBrowse(.cancelAlbumDelete): 0,
    ]
}
