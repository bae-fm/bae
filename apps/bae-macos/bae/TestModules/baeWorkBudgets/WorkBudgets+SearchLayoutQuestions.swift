/// The layout question totals (`layoutQuestionTotals`) of library search's
/// interactions: its field, its results card and what a result opens.
extension WorkBudgets {
    static let librarySearchLayoutQuestionTotals: [Interaction: Int] = [
        .focusSearchFromViewMenu: 106,
        // Repeats count 92 or 104: in some, the field lays out once more as it takes the keyboard.
        .focusSearchByClick: 104,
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
        .openSearchAlbum: 1842,
        // SwiftUI repeats layout as the grid replaces Import.
        .openSearchAlbumFromImport: 917,
        // The picked album's track columns build the rows the scroll to the
        // picked track's row shows, 60 of them, and each row lays out in a
        // hosting view of its own (MacTrackColumns.swift). Three repeats give
        // 1952 each. The most questions go to the track rows: MacTrackLead
        // 426, Stars 307, ShadowedFace 248, MacTrackRow 247.
        .openSearchTrack: 1952,
        // The artist's page lays the window out again as each read and cover
        // answers. 4 of the questions place the strip that covers the gap
        // above the page's section headings.
        .openSearchArtist: 893,
        // As for an artist.
        .openSearchComposer: 905,
        .openSearchWork: 322,
    ]
}
