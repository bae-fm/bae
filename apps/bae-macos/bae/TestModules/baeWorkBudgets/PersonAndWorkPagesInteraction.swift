/// What the person does on the pages of artists, composers and works, and in
/// their lists.
enum PersonAndWorkPagesInteraction: Hashable, Sendable {
    /// A click on an artist's heading in the grid opens the artist.
    case openArtistFromGridHeading
    /// A click on the pinned strip opens its artist.
    case openArtistFromPinnedStrip
    /// A click on the artist's name on the album's page opens the artist's
    /// page.
    case openArtistFromAlbum
    /// A click on an artist's row in the artists list shows their page beside
    /// the list.
    case pickArtistInList
    /// A click on a composer's row in the composers list shows their page
    /// beside the list.
    case pickComposerInList
    /// A click on Back over an artist's page beside the list clears the pick.
    case goBackToArtistList
    /// A click on See all in a section's heading shows the section's whole
    /// list in the page's place.
    case openSeeAll
    /// A click on Back over a section's whole list shows the person's page.
    case goBackFromSeeAll
    /// A click on Back over a person's page opened in place shows what the
    /// Library showed before.
    case goBackFromPersonPage
    /// A click on an album of an artist's Albums section opens the album.
    case openAlbumFromPersonPage
    /// Retry on a tile of a person's page whose cover failed reads it again.
    case retryTileCover
    /// A turn of the wheel scrolls the artists list beside an open page.
    case scrollPeopleList
    /// Retry under *Could not read your library* reads the artists again.
    case retryFailedArtists
    /// A step of a window resize keeps a person's page's column count.
    case resizePersonPage
    /// A step of a window resize crosses a column count of a person's page.
    case resizePersonPageAcrossColumns
    /// A click on a work in the Works section of a composer's page opens the
    /// work's page.
    case openWorkFromComposerPage
    /// A click on a part in the Works section of a composer's page opens the
    /// page of the work it is part of.
    case openPartFromComposerPage
    /// A click on a part in the Works section of a work's page opens the
    /// part's page.
    case openPartFromWorkPage
    /// A click on a release in the Releases section of a work's page opens its
    /// album in the grid.
    case openReleaseFromWorkPage
    /// A double click on a recording on a work's page opens its album at the
    /// track.
    case openAlbumFromRecording
    /// Credits in a recording's menu opens the track's credits.
    case showRecordingCredits
    /// A click on Back on a work's page shows the page it was opened from.
    case backFromWorkPage
}
