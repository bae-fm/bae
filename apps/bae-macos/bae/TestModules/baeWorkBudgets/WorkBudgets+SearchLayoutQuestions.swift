/// The layout question totals (`layoutQuestionTotals`) of library search's
/// interactions: its field, its results card and what a result opens.
extension WorkBudgets {
    static let librarySearchLayoutQuestionTotals: [Interaction: Int] = [
        .focusSearchFromViewMenu: 0,
        .focusSearchByClick: 0,
        // SwiftUI repeats layout as the results card measures its content.
        .typeSearch: 102,
        .typeSearchOverPickedTrack: 58,
        .typeSearchWithNoMatches: 16,
        .typeSearchAfterWheel: 68,
        .replaceSearchWithSpace: 0,
        // The card shows a track's row beside the album's.
        .deleteTypedSearchAfterWheel: 102,
        .focusSearchWithResults: 68,
        .clickInSearchResults: 0,
        .typeFailingSearch: 0,
        .closeSearchAlert: 0,
        .hideSearchByEscape: 0,
        .showSearchByClick: 102,
        .pickSearchTrack: 0,
        .extendSearchPicks: 0,
        .addSearchPicksToQueue: 39,
        .closeSearchTrackMenu: 0,
        .answerSearchAfterPick: 14,
        .clickSearchFieldWithResults: 0,
        .clickBesideSearchResults: 0,
        .openSearchAlbum: 1052,
        // SwiftUI repeats layout as the grid replaces Import.
        .openSearchAlbumFromImport: 448,
        // The picked album's track columns build the rows that the scroll to
        // the picked track's row shows, and each row lays out in a hosting view
        // of its own (MacTrackColumns.swift). Three repeats give 1562 each.
        .openSearchTrack: 1562,
        // The artist's page lays the window out again as each read and cover
        // answers. Repeats give the same count.
        .openSearchArtist: 164,
        // As for an artist.
        .openSearchComposer: 173,
        .openSearchWork: 37,
    ]
}
