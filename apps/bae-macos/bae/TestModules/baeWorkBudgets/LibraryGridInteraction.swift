/// What the person does in the library's grid and lists, and what reaches
/// them.
enum LibraryGridInteraction: Hashable, Sendable {
    /// Artists in the menu of the library's view name shows the artists.
    case showArtists
    /// Composers in the menu of the library's view name shows the composers.
    case showComposers
    /// Albums in the menu of the library's view name shows the album grid.
    case showAlbums
    case showAlbumsAfterArtistScroll
    case returnToArtistsFromAlbums
    case returnToArtistsFromComposers
    case showComposersAfterArtistScroll
    case showEmptyComposers
    case showUnreadableComposers
    case showEmptyAlbums, showUnreadableAlbums
    /// A click on a sort criterion's direction button reverses the albums.
    case reverseAlbumSort
    /// A field of *Add sort criterion* adds a criterion to the albums' sort.
    case addAlbumSortCriterion
    /// A field of a criterion's menu re-points the albums' criterion.
    case changeAlbumSortField
    /// A click on *Remove sort criterion* drops it from the albums' sort.
    case removeAlbumSortCriterion
    /// A click on a sort criterion's direction button reverses the artists.
    case reverseArtistSort
    /// A field of a criterion's menu re-points the artists' criterion.
    case changeArtistSortField
    /// A click on a sort criterion's direction button reverses the composers.
    case reverseComposerSort
    /// The composers' list under a new sort arrives after the person moved to
    /// the artists, whose list draws nothing again.
    case readComposerSortOverArtists
    /// A click on *Group by artist* groups the album grid.
    case groupAlbumsByArtist
    /// A click on *Group by artist* shows the flat grid again.
    case ungroupAlbums
    /// A turn of the wheel scrolls the album grid and collapses the heading.
    case scrollAlbumGrid
    /// The wheel scrolls the album grid to rows the list has yet to read.
    case scrollAlbumGridToUnreadRows
    /// A turn of the wheel scrolls the album grid far down its list while the
    /// side pane opens.
    case scrollAlbumGridFarAsSidePaneOpens
    /// A turn of the wheel scrolls the grouped grid and pins a heading.
    case scrollGroupedAlbumGrid
    /// Retry under *Could not read your library* reads the albums again.
    case retryFailedAlbums
    /// A cmd-click on a card picks its album.
    case pickAlbumCard
    /// A cmd-click on a picked card unpicks its album.
    case unpickAlbumCard
    /// A shift-click on a card picks the albums from the last pick to it.
    case pickAlbumCardRange
    /// A press of a card's options button opens the card's menu.
    case openCardOptionsMenu
    /// A reveal scrolls to an album that a write moved, once its rows come.
    case revealMovedAlbum
    /// Albums that a write adds come to a grid at its top, before the open
    /// album.
    case albumsArriveAtTheTop
    /// The window narrows across a column count, then narrows again as the
    /// cards move, and a scroll brings a card into view.
    case scrollDuringColumnChange
    /// The window narrows across a column count.
    case resizeGridColumns
    /// The window gets shorter over the album grid.
    case resizeGridHeight
    /// A scroll ends a reveal whose track's page still reads.
    case scrollEndsReveal
    /// A reveal scrolls to a track's album, opens it and flashes the track.
    case revealTrack
    /// A write takes an album off the grouped grid.
    case groupedAlbumLeaves
    /// Play on a card's menu plays the album.
    case playAlbumFromCardMenu
    /// Add to queue on a card's menu queues the album.
    case addAlbumToQueueFromCardMenu
    /// Add next on a card's menu queues the album next.
    case addAlbumNextFromCardMenu
    /// *Delete album…* on a card's menu asks before it deletes.
    case askToDeleteAlbumFromCardMenu
    /// Delete on that question deletes the album.
    case deleteAlbum
    /// Full-Width Library in the View menu lets the albums take the width.
    case fullWidthFromViewMenu
    /// Artists in the View menu shows the library's artists.
    case artistsFromViewMenu
}
