/// What the person does on an album's page, and what reaches that page.
enum AlbumDetailInteraction: Hashable, Sendable {
    /// A click on an album's card in the grid opens the album's detail.
    case openAlbumDetail
    /// A click on Less or More changes the album header's Detail setting.
    case changeAlbumDetail
    /// A click on the close button of an album's detail closes it.
    case closeAlbumDetailByButton
    /// Escape closes a menu that an album's detail opened, while that detail
    /// closes because its album left the list.
    case closeMenuOverClosingDetail
    /// A click on the open album's card closes its detail.
    case closeAlbumDetailByCard
    /// A click on another card of the open album's row shows that album in
    /// the detail.
    case switchAlbumDetailInRow
    /// A click on a card of another row moves the detail under that row.
    case switchAlbumDetailToAnotherRow
    /// A window resize across a column count moves the cards around an album's
    /// detail on top.
    case resizeWindowOverAlbumDetail
    /// A turn of the wheel scrolls past an album's detail on top, to rows the
    /// list has yet to load.
    case scrollPastAlbumDetail
    /// A click on an open detail where it covers the pinned strip opens
    /// nothing.
    case clickDetailOverPinnedStrip
    /// Delete on that question while the album's detail is open deletes the
    /// album and closes its detail.
    case deleteOpenAlbum
    /// Delete on that question, which core refuses.
    case failDeleteAlbum
    /// A click on Play on an album's page plays the album.
    case playAlbum
    /// Shuffle in the album's menu plays the album shuffled.
    case shuffleAlbum
    /// Play next in the album's menu puts the album's tracks at the front of Up
    /// next.
    case playAlbumNext
    /// Add to queue in the album's menu puts the album's tracks at the end of
    /// Up next.
    case addAlbumToQueue
    /// A double click on a track's row plays the album from the track.
    case playFromTrack
    /// Play in a track's menu plays the album from the track.
    case playTrackFromMenu
    /// Play next in a track's menu puts the track at the front of Up next.
    case playTrackNext
    /// Add to queue in a track's menu puts the track at the end of Up next.
    case addTrackToQueue
    /// Play in the menu of picked tracks plays them.
    case playPickedTracks
    /// Play next in the menu of picked tracks puts them at the front of Up
    /// next.
    case playPickedNext
    /// Add to queue in the menu of picked tracks puts them at the end of Up
    /// next.
    case addPickedToQueue
    /// A playlist in a track menu's Add to playlist adds the track to it.
    case addTrackToPlaylist
    /// A playlist in the Add to playlist of picked tracks adds them to it.
    case addPickedToPlaylist
    /// Stars chosen in the album menu's Rate rate the album.
    case rateAlbum
    /// Clear rating in the album menu's Rate clears the album's rating.
    case clearAlbumRating
    /// Add heart in the album's menu hearts the album.
    case heartAlbum
    /// Remove heart in the album's menu takes the album's heart away.
    case unheartAlbum
    /// Stars chosen in a track menu's Rate rate the track.
    case rateTrack
    /// Clear rating in a track menu's Rate clears the track's rating.
    case clearTrackRating
    /// Add heart in a track's menu hearts the track.
    case heartTrack
    /// Remove heart in a track's menu takes the track's heart away.
    case unheartTrack
    /// Add heart in a playlist row's menu asks to heart its track.
    case heartListedTrack
    /// The refusal of the heart that a listed track's menu chose shows why
    /// in an alert.
    case refuseListedTrackHeart
    /// A Command-click on a track's row picks the track.
    case pickTrack
    /// A Shift-click on a track's row picks the tracks from the last pick to
    /// it.
    case pickTrackRange
    /// A plain click on a track's row clears the picks.
    case clearPickedTracks
    /// A click on a release in the release picker shows that release.
    case chooseRelease
    /// A click on a release in the release picker whose read fails
    /// shows why, with Retry.
    case chooseReleaseThatFails
    /// Retry on an album's page whose read failed reads the page again.
    case retryAlbumPageRead
    /// A read of an album's page that answers after it failed shows the page
    /// again.
    case albumPageReadAgain
    /// Set as primary release in the album's menu makes the shown release the
    /// primary one.
    case setPrimaryRelease
    /// Delete release in the album's menu, then Delete, deletes the shown
    /// release.
    case deleteRelease
    /// Delete album… in the album's menu, then Delete, deletes the album.
    case deleteAlbumFromPage
    /// Credits in a track's menu opens the track's credits.
    case showTrackCredits
    /// A click on a name in a track's credits opens its page.
    case openFromTrackCredits
    /// Save as… in a track's menu opens the save panel.
    case saveTrackAs
    /// Save as… in a track's menu, whose name core fails to read, shows why
    /// in an alert.
    case refuseTrackSaveName
    /// Save on a track's save panel, which core refuses, shows why in an
    /// alert.
    case refuseTrackSave
    /// Another format in a track's save panel changes the name's extension.
    case changeSavePanelFormat
    /// Save as… in the album's menu opens the folder panel.
    case saveAlbumAs
    /// Export… in the album's menu opens the folder panel.
    case exportRelease
    /// A click on an album page's Discogs data notice opens the page with the
    /// data.
    case openDiscogsNotice
    /// A click on an album page's ⋯ opens the album's menu.
    case openAlbumPageMenu
    /// The pointer comes onto a track's row and leaves it before the row
    /// fills.
    case passOverTrackRow
    /// The pointer rests on a track's row until the row fills.
    case restOnTrackRow
    /// The pointer leaves a row it filled.
    case leaveTrackRow
    /// The button in the playing row's lead pauses the track.
    case pauseFromTrackLead
    /// The button in the paused row's lead resumes the track.
    case resumeFromTrackLead
    /// A shorter track list arrives, in which the revealed place names no row.
    case shortenTrackList
    /// The window over an album's page gets narrower or wider.
    case resizeAlbumPage
    /// A turn of the wheel scrolls an album's page down or up a long side.
    case scrollAlbumPage
    /// A track's row flashes.
    case flashTrackRow
    /// A save of one track starts, whose share its row's ring shows.
    case startTrackSave
    /// The save of one track ends, and its row shows its length again.
    case endTrackSave
    /// The pointer comes onto a linked name, or goes from one of its lines to
    /// the other.
    case hoverLinkedName
}
