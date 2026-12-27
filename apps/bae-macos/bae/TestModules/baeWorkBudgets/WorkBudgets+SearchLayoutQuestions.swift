/// The layout question totals (`layoutQuestionTotals`) of library search's
/// interactions: its field, its results card and what a result opens.
extension WorkBudgets {
    static let librarySearchLayoutQuestionTotals: [Interaction: Int] = [
        .search(.focusSearchFromViewMenu): 0,
        .search(.focusSearchByClick): 0,
        // SwiftUI repeats layout as the results card measures its content.
        .search(.typeSearch): 102,
        .search(.typeSearchOverPickedTrack): 58,
        .search(.typeSearchWithNoMatches): 16,
        .search(.typeSearchAfterWheel): 68,
        .search(.replaceSearchWithSpace): 0,
        // The card shows a track's row beside the album's.
        .search(.deleteTypedSearchAfterWheel): 102,
        .search(.focusSearchWithResults): 68,
        .search(.clickInSearchResults): 0,
        .search(.typeFailingSearch): 0,
        .search(.closeSearchAlert): 0,
        .search(.hideSearchByEscape): 0,
        .search(.showSearchByClick): 102,
        .search(.pickSearchTrack): 0,
        .search(.extendSearchPicks): 0,
        .search(.addSearchPicksToQueue): 39,
        .search(.closeSearchTrackMenu): 0,
        .search(.answerSearchAfterPick): 14,
        .search(.clickSearchFieldWithResults): 0,
        .search(.clickBesideSearchResults): 0,
        .search(.openSearchAlbum): 1052,
        // SwiftUI repeats layout as the grid replaces Import.
        .search(.openSearchAlbumFromImport): 448,
        // The picked album's track columns build the rows that the scroll to
        // the picked track's row shows, and each row lays out in a hosting view
        // of its own (MacTrackColumns.swift). Three repeats give 1562 each.
        .search(.openSearchTrack): 1562,
        // The artist's page lays the window out again as each read and cover
        // answers. Repeats give the same count.
        .search(.openSearchArtist): 164,
        // As for an artist.
        .search(.openSearchComposer): 173,
        .search(.openSearchWork): 37,
    ]
}
