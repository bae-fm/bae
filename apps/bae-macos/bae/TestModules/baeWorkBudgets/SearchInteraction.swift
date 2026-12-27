/// What the person does with the library's search field and its results.
enum SearchInteraction: Hashable, Sendable {
    /// *Search* in the View menu gives the search field the keyboard.
    case focusSearchFromViewMenu
    /// A click on the search field gives it the keyboard.
    case focusSearchByClick
    /// Typing in the search field shows the results.
    case typeSearch
    /// Typing in the search field while a track the search finds is picked
    /// shows the results with no track picked.
    case typeSearchOverPickedTrack
    /// Typing what nothing matches shows *No matches*.
    case typeSearchWithNoMatches
    /// Typing on after a turn of the wheel hid the results shows the new
    /// text's results.
    case typeSearchAfterWheel
    /// Deleting a letter typed after a turn of the wheel hid the results, before
    /// the search's pause ends, shows the earlier text's results again.
    case deleteTypedSearchAfterWheel
    /// Replacing the search text with a space hides the results.
    case replaceSearchWithSpace
    /// *Search* takes the keyboard back to a field whose results are hidden,
    /// and shows them.
    case focusSearchWithResults
    /// A click in the results card, on no result, keeps the results.
    case clickInSearchResults
    /// A click on the search field while the card shows keeps the results.
    case clickSearchFieldWithResults
    /// A click beside the card and the field hides the results.
    case clickBesideSearchResults
    /// Typing in the search field, whose search fails, says why in an alert.
    case typeFailingSearch
    /// OK in an alert over the search closes it.
    case closeSearchAlert
    /// Escape in the search field hides the results and gives up the keys.
    case hideSearchByEscape
    /// A click on the search field whose results are hidden shows them.
    case showSearchByClick
    /// Command-click on a track the search found picks it.
    case pickSearchTrack
    /// Shift-click on a track the search found picks the tracks to it.
    case extendSearchPicks
    /// *Add to queue* in a picked search track's menu adds the picked tracks.
    case addSearchPicksToQueue
    /// A click beside a search track's menu closes the menu.
    case closeSearchTrackMenu
    /// The answer for the field's text replaces the results among which the
    /// person picked one.
    case answerSearchAfterPick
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
