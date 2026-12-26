extension WorkBudgets {
    /// The totals of `layoutQuestionTotals` for the interactions of the
    /// Library's albums, artists and composers.
    static let libraryGridLayoutQuestionTotals: [Interaction: Int] = [
        .fullWidthFromViewMenu: 66,
        // Repeats count 422 or 436.
        .artistsFromViewMenu: 436,
        .showArtists: 503,
        .showComposers: 233,
        // The grid's heading counts its controls as a view of their own
        // (MacLibraryHeadingControls).
        .showAlbums: 371,
        .showAlbumsAfterArtistScroll: 395,
        .returnToArtistsFromAlbums: 1646,
        .returnToArtistsFromComposers: 1416,
        .showComposersAfterArtistScroll: 1007,
        .showEmptyComposers: 173,
        .showUnreadableComposers: 439,
        // The empty library draws the shared placeholder, whose stacks ask
        // more layout questions than the one column it replaced.
        .showEmptyAlbums: 926,
        .showUnreadableAlbums: 1331,
        .reverseAlbumSort: 64,
        .addAlbumSortCriterion: 313,
        .changeAlbumSortField: 294,
        .removeAlbumSortCriterion: 208,
        // The rows are identified by their artists, so a new order builds the
        // rows of the artists it brings, and each asks for its own layout.
        .reverseArtistSort: 130,
        .changeArtistSortField: 351,
        .reverseComposerSort: 60,
        .readComposerSortOverArtists: 0,
        // A scrolled grid's heading is collapsed, so more artist headings
        // and cards are on screen than at the top, and the click asks 113.
        .groupAlbumsByArtist: 113,
        .ungroupAlbums: 80,
        // The albums view, a child view whose layout counts on its own, asks 4.
        .scrollAlbumGrid: 28,
        .scrollAlbumGridToUnreadRows: 12,
        .scrollAlbumGridFarAsSidePaneOpens: 12,
        .retryFailedAlbums: 234,
        // 8 of the questions are the albums view's.
        .scrollGroupedAlbumGrid: 59,
        // In the Library alone, a pick changes only the tints of AppKit's
        // cards, which asks SwiftUI no layout question.
        .pickAlbumCard: 0,
        .unpickAlbumCard: 0,
        .pickAlbumCardRange: 0,
        .playAlbumFromCardMenu: 239,
        .openCardOptionsMenu: 49,
        .revealMovedAlbum: 112,
        .albumsArriveAtTheTop: 0,
        // The window's views answer for each of the two widths, and once more
        // as the scroll brings the late card in.
        .scrollDuringColumnChange: 60,
        .resizeGridColumns: 24,
        .resizeGridHeight: 42,
        // The opening detail's track rows ask most of them.
        .scrollEndsReveal: 311,
        .revealTrack: 299,
        .groupedAlbumLeaves: 0,
        // The add badge's overlay asks the queue button for its alignment
        // guides as the window lays out once.
        .addAlbumToQueueFromCardMenu: 32,
        .addAlbumNextFromCardMenu: 32,
        // AppKit can lay out the controls again as the sheet takes focus.
        .askToDeleteAlbumFromCardMenu: 32,
        .deleteAlbum: 80,
        .libraryBrowse(.cancelAlbumDelete): 0,
    ]
}
