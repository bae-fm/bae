import BaeKitViews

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

extension ViewWork {
    /// The default budget of this work for a view type whose instances did
    /// `counts` in an interaction in which the window laid out in `turns`
    /// turns.
    fileprivate func defaultBudget(for counts: ViewCounts, turns: Int) -> Int {
        switch self {
        case .body: counts.instances
        case .size: 2 * counts.laidOut * turns
        case .placement: counts.laidOut * turns
        case .alignment: 2 * counts.laidOut * turns
        }
    }
}

/// The SwiftUI work each view type may do in one interaction. By default, for
/// each view type: one body run for each of its instances that ran its body,
/// and in each turn in which the window laid out, two size questions, one
/// placement and two alignment questions for each view of its bodies that
/// SwiftUI laid out. The window lays out in at most `layoutTurns` turns.
///
/// A view type or an interaction that needs more has an entry in
/// `exceptions` or `turnExceptions`, with the number it needs and why.
enum WorkBudgets {
    /// The turns of the main run loop in which the window may lay out in one
    /// interaction.
    static let layoutTurns = 2

    /// `view` may do `number` of `work` in `interaction`, for `reason`.
    struct Exception {
        let view: String
        let interaction: Interaction
        let work: ViewWork
        let number: Int
        let reason: String
    }

    /// `interaction` may lay the window out in `turns` turns, for `reason`.
    struct TurnException {
        let interaction: Interaction
        let turns: Int
        let reason: String
    }

    private static let turnExceptions = [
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

    private static let exceptions = [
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

    /// Each view type whose work in `interaction` `counter` counted over its
    /// budget, with its counts and its budget, and the window, when it laid
    /// out in more turns than its budget.
    @MainActor
    static func overBudget(
        _ interaction: Interaction,
        counter: ViewWorkCounter
    ) -> [String] {
        let turns = counter.layoutTurns
        let turnBudget =
            turnExceptions.first { $0.interaction == interaction }?.turns
            ?? layoutTurns
        var over: [String] = []
        if turns > turnBudget {
            over.append(
                "the window laid out in \(turns) turns, over its budget of \(turnBudget)"
            )
        }
        for (view, counts) in counter.allWork.sorted(by: { $0.key < $1.key }) {
            let exceeded = ViewWork.allCases.compactMap { work -> String? in
                let budget =
                    exceptions.first {
                        $0.view == view && $0.interaction == interaction
                            && $0.work == work
                    }?
                    .number ?? work.defaultBudget(for: counts, turns: turns)
                let count = counts.count(of: work)
                return count > budget
                    ? "\(work) \(count), budget \(budget)" : nil
            }
            if !exceeded.isEmpty {
                over.append(
                    "\(view) (\(counts.instances) ran their body, \(counts.laidOut) laid out): "
                        + exceeded.joined(separator: ", ")
                )
            }
        }
        return over
    }
}
