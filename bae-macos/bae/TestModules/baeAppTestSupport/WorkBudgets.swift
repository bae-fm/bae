import WorkBudgetTable

/// An interaction the person has with the app, which one interaction test
/// performs.
enum Interaction {
    /// A click on an album's card in the grid opens the album's detail.
    case openAlbumDetail
    /// A click on Less or More changes the album header's Detail setting.
    case changeAlbumDetail
    /// Return in the release editor's typed search lists the releases the
    /// catalog answers with.
    case searchCatalog
    /// A click on the close button of an album's detail closes it.
    case closeAlbumDetailByButton
    /// A click on the open album's card closes its detail.
    case closeAlbumDetailByCard
    /// A click on another card of the open album's row shows that album in
    /// the detail.
    case switchAlbumDetailInRow
    /// A click on a card of another row moves the detail under that row.
    case switchAlbumDetailToAnotherRow
    /// Artists in the menu of the library's view name shows the artists.
    case showArtists
    /// Composers in the menu of the library's view name shows the composers.
    case showComposers
    /// Albums in the menu of the library's view name shows the album grid.
    case showAlbums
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
    /// A click on *Group by artist* groups the album grid.
    case groupAlbumsByArtist
    /// A click on *Group by artist* shows the flat grid again.
    case ungroupAlbums
    /// A turn of the wheel scrolls the album grid and collapses the heading.
    case scrollAlbumGrid
    /// A turn of the wheel scrolls the grouped grid and pins a heading.
    case scrollGroupedAlbumGrid
    /// A click on an artist's heading in the grid opens the artist.
    case openArtistFromGridHeading
    /// A click on the pinned strip opens its artist.
    case openArtistFromPinnedStrip
    /// A cmd-click on a card picks its album.
    case pickAlbumCard
    /// A cmd-click on a picked card unpicks its album.
    case unpickAlbumCard
    /// A shift-click on a card picks the albums from the last pick to it.
    case pickAlbumCardRange
    /// Add to queue on a card's menu queues the album.
    case addAlbumToQueueFromCardMenu
    /// Add next on a card's menu queues the album next.
    case addAlbumNextFromCardMenu
    /// *Delete album…* on a card's menu asks before it deletes.
    case askToDeleteAlbumFromCardMenu
    /// Delete on that question deletes the album.
    case deleteAlbum
    /// *Search* in the View menu gives the search field the keyboard.
    case focusSearchFromViewMenu
    /// A click on the search field gives it the keyboard.
    case focusSearchByClick
    /// Typing in the search field shows the results.
    case typeSearch
    /// Typing what nothing matches shows *No matches*.
    case typeSearchWithNoMatches
    /// A click on an album the search found opens it in the grid.
    case openSearchAlbum
    /// A click on an album the search found while Import shows opens it in
    /// the Library.
    case openSearchAlbumFromImport
    /// A click on a track the search found reveals it in its album.
    case openSearchTrack
    /// A click on an artist the search found opens their page.
    case openSearchArtist
    /// A click on a composer the search found opens their page.
    case openSearchComposer
    /// A click on a work the search found opens its page.
    case openSearchWork
}

/// The Mac app's budgets of SwiftUI work (`WorkBudgetTable`).
enum WorkBudgets: WorkBudgetTable {
    typealias BudgetedInteraction = Interaction

    static let turnExceptions: [TurnException] = [
        openAlbumDetailTurns,
        changeAlbumDetailTurns,
        addAlbumNextFromCardMenuTurns,
        addAlbumSortCriterionTurns,
        addAlbumToQueueFromCardMenuTurns,
        changeAlbumSortFieldTurns,
        changeArtistSortFieldTurns,
        closeAlbumDetailByButtonTurns,
        closeAlbumDetailByCardTurns,
        deleteAlbumTurns,
        focusSearchByClickTurns,
        focusSearchFromViewMenuTurns,
        groupAlbumsByArtistTurns,
        openArtistFromGridHeadingTurns,
        openArtistFromPinnedStripTurns,
        openSearchAlbumTurns,
        openSearchAlbumFromImportTurns,
        openSearchArtistTurns,
        openSearchComposerTurns,
        openSearchTrackTurns,
        openSearchWorkTurns,
        removeAlbumSortCriterionTurns,
        reverseAlbumSortTurns,
        reverseArtistSortTurns,
        reverseComposerSortTurns,
        searchCatalogTurns,
        showArtistsTurns,
        showComposersTurns,
        switchAlbumDetailInRowTurns,
        switchAlbumDetailToAnotherRowTurns,
        typeSearchTurns,
        typeSearchWithNoMatchesTurns,
        ungroupAlbumsTurns,
    ]

    static let exceptions: [Exception] = [
        openAlbumDetailExceptions,
        changeAlbumDetailExceptions,
        addAlbumNextFromCardMenuExceptions,
        addAlbumSortCriterionExceptions,
        addAlbumToQueueFromCardMenuExceptions,
        askToDeleteAlbumFromCardMenuExceptions,
        changeAlbumSortFieldExceptions,
        changeArtistSortFieldExceptions,
        closeAlbumDetailByButtonExceptions,
        closeAlbumDetailByCardExceptions,
        deleteAlbumExceptions,
        focusSearchByClickExceptions,
        focusSearchFromViewMenuExceptions,
        groupAlbumsByArtistExceptions,
        openArtistFromGridHeadingExceptions,
        openArtistFromPinnedStripExceptions,
        openSearchAlbumExceptions,
        openSearchAlbumFromImportExceptions,
        openSearchArtistExceptions,
        openSearchComposerExceptions,
        openSearchTrackExceptions,
        openSearchWorkExceptions,
        pickAlbumCardExceptions,
        pickAlbumCardRangeExceptions,
        removeAlbumSortCriterionExceptions,
        reverseAlbumSortExceptions,
        reverseArtistSortExceptions,
        reverseComposerSortExceptions,
        scrollAlbumGridExceptions,
        scrollGroupedAlbumGridExceptions,
        searchCatalogExceptions,
        showAlbumsExceptions,
        showArtistsExceptions,
        showComposersExceptions,
        switchAlbumDetailInRowExceptions,
        switchAlbumDetailToAnotherRowExceptions,
        typeSearchExceptions,
        typeSearchWithNoMatchesExceptions,
        ungroupAlbumsExceptions,
        unpickAlbumCardExceptions,
    ]
    .flatMap { $0 }
}
