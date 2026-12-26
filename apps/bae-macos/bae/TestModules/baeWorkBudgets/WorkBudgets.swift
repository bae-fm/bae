import BaeKitViews
import WorkBudgetTable

// Swift declares an enum's cases in its body, so the body grows by a case
// with each interaction.
// swiftlint:disable type_body_length

/// An interaction the person has with the app, which one interaction test
/// performs.
enum Interaction: Hashable, Sendable {
    /// A launch of the app, already open with its window closed, shows a new
    /// window.
    case reopenClosedMainWindow
    /// File ▸ Open Library opens another library in place of the open one.
    case switchToListedLibrary
    /// Close Library returns to the welcome chooser.
    case closeLibrary
    /// Escape closes Rename Library.
    case cancelLibraryRename
    /// Another library opens in place of the one Rename Library names.
    case openALibraryUnderRenameLibrary
    /// Escape closes Edit playlist.
    case cancelPlaylistEdit
    /// Create new library opens the creator's name step.
    case startNewLibrary
    /// Typing the creator's name enables Create.
    case typeCreatorName
    /// Cancel closes the new library's name step.
    case cancelLibraryCreation
    /// Create makes a library and opens it.
    case createWelcomeLibrary
    /// Escape on the name step does nothing while the library is created.
    case escapeLibraryCreation
    /// Escape leaves the Add library sheet open while the library is created.
    case escapeNewLibrarySheet
    /// Add library opens the menu for creating, scanning or entering a code.
    case showAddLibraryMenu
    /// Clicking a library on the welcome list, or pressing its key in File ▸
    /// Open Library there, opens it.
    case openWelcomeLibrary
    /// Details shows a listed library's sync status and storage.
    case showWelcomeLibraryDetails
    /// Remove in the library's menu asks for confirmation.
    case askToRemoveWelcomeLibrary
    /// Create new library, chosen while Remove counts, leaves the first
    /// screen and stops the count.
    case stopWelcomeRemovalCount
    /// Cancel dismisses the warning and leaves the library on the Mac.
    case cancelWelcomeRemoval
    /// Confirming Remove takes the library out of the list.
    case removeWelcomeLibrary
    /// Delete in a local library's menu asks for confirmation.
    case askToDeleteWelcomeLibrary
    /// Confirming Delete takes a local library out of the list.
    case deleteWelcomeLibrary
    /// Remove asks for confirmation when a library cannot open.
    case askToRemoveUnopenableWelcomeLibrary
    /// Confirming Remove takes a library that cannot open out of the list.
    case removeUnopenableWelcomeLibrary
    /// Enter code opens the code entry sheet.
    case openWelcomeCodeEntry
    /// Typing a code groups its characters and enables Continue.
    case typeWelcomeCode
    /// Cancel dismisses the code entry sheet.
    case cancelWelcomeCodeEntry
    /// Try again opens the library once the keychain answers.
    case retryLockedWelcomeLibrary
    /// Retry opens a library whose database was busy.
    case retryBusyWelcomeLibrary
    /// Details shows why a library's data kept it from opening.
    case showWelcomeOpenFailureDetails
    /// Sign in again on the reset screen signs in, then resets the library.
    case signInAgainOnResetScreen
    /// Sign in again on the welcome screen signs in, then resets the library.
    case signInAgainOnWelcome
    /// Cancel while a sign-in started on the reset screen waits shows that
    /// screen again with its failure.
    case cancelSignInOnResetScreen
    /// Cancel while a sign-in started on the welcome screen waits shows the
    /// welcome's notice again.
    case cancelSignInOnWelcome
    /// Cancel while the sign-in of an unfinished reset waits shows that reset's
    /// screen again.
    case cancelSignInOnUnfinishedReset

    /// A click on an album's card in the grid opens the album's detail.
    case openAlbumDetail
    /// A click on Less or More changes the album header's Detail setting.
    case changeAlbumDetail
    /// Click Appearance to see the theme, tone, accent and Detail choices.
    case openAppearanceSettings
    /// Click Playback to see playback preferences and Play on other devices.
    case openPlaybackSettings
    /// Click Transfers to see the pause switches and concurrency limits.
    case openTransfersSettings
    /// Click Import to see the catalog and automatic import settings.
    case openImportSettings
    /// Click Save as to see formats, names and extras.
    case openSaveAsSettings
    /// Click Subsonic to see the server settings and sign-in fields.
    case openSubsonicSettings
    /// Click Automation to see the MCP server settings.
    case openAutomationSettings
    /// Click About to see the version and update button.
    case openAboutSettings
    /// Choose a theme in the Appearance pane.
    case changeSettingsTheme
    /// Choose a theme in the Appearance pane with the library's window open.
    case changeSettingsThemeBesideTheLibrary
    /// Choose a tone in the Appearance pane.
    case changeSettingsTone
    /// Click a swatch to choose an accent.
    case changeSettingsAccent
    /// Click a Detail choice when core refuses the write.
    case refuseAlbumDetail
    /// Turn on pausing between sides and discs.
    case toggleSettingsSidePause
    /// Choose when a pause between sides resumes.
    case changeSettingsSideCountdown
    /// Turn on restoration of playback on launch.
    case toggleSettingsRestorePlayback
    /// Click a Loudness choice in Playback.
    case changeSettingsLoudness
    /// Click a Loudness choice whose write core refuses, which opens an alert.
    case refuseSettingsLoudness
    /// Click a Loudness choice, and another before core answers the first,
    /// which it refuses.
    case replaceSettingsLoudness
    /// Turn on Play on other devices.
    case enableSettingsCast
    /// Turn off Play on other devices while no receiver plays.
    case disableSettingsCast
    /// Choose the conversion format a receiver gets.
    case changeSettingsCastFormat
    /// Click Pause uploads to pause the upload queue.
    case toggleSettingsUploads
    /// Click Pause downloads to pause the download queue.
    case toggleSettingsDownloads
    /// Choose how many files upload at once.
    case changeSettingsUploadLimit
    /// Choose how many files download at once.
    case changeSettingsDownloadLimit
    /// Turn off automatic identification in Import.
    case toggleSettingsIdentify
    /// Turn on automatic import in Import.
    /// Turn off MusicBrainz in Import.
    case toggleSettingsMusicBrainz
    /// Turn off Discogs when it has no saved key.
    case toggleSettingsDiscogs
    /// Turn off Discogs when it has a saved key.
    case askToDisableSettingsDiscogs
    /// Cancel on the question about turning Discogs off.
    case cancelDisableSettingsDiscogs
    /// Turn off embedding cover art in saved tracks.
    case toggleSettingsEmbedCover
    /// Turn off saving a cover image beside a release.
    case toggleSettingsCoverFile
    /// Turn off saving ReplayGain tags.
    case toggleSettingsLoudnessTags
    /// Click Add format to add a FLAC format and open its editor.
    case addSettingsSaveFormat
    /// Click an existing format to open its editor.
    case openSettingsSaveFormat
    /// Choose a codec in the format editor.
    case changeSettingsSaveCodec
    /// Choose a bit depth for a lossless format.
    case changeSettingsSaveBitDepth
    /// Choose a bitrate for a lossy format.
    case changeSettingsSaveBitrate
    /// Submit a new name for a format.
    case renameSettingsSaveFormat
    /// Submit a format name that another format uses.
    case refuseSettingsSaveFormatName
    /// Click Done in the format editor.
    case closeSettingsSaveFormat
    /// Turn on Subsonic without credentials.
    case toggleSettingsSubsonic
    /// Choose the networks Subsonic serves.
    case changeSettingsSubsonicNetwork
    /// Turn the MCP server on or off.
    case toggleSettingsMcp
    /// Turn the MCP server on, then off before the first save returns.
    case toggleSettingsMcpWhileSaving
    /// Save a valid key in the Discogs section.
    case saveSettingsDiscogsKey
    /// Submit the Subsonic port.
    case changeSettingsSubsonicPort
    /// Leave the Subsonic port field.
    case leaveSettingsSubsonicPort
    /// Pause in typing the Subsonic port.
    case pauseInSettingsSubsonicPort
    /// Submit the Subsonic username.
    case changeSettingsSubsonicName
    /// Leave the Subsonic username field after editing it.
    case leaveSettingsSubsonicName
    /// Submit the Subsonic password.
    case changeSettingsSubsonicPassword
    /// Submit the MCP port.
    case changeSettingsMcpPort
    /// Click a receiver to play on it.
    case playOnSettingsReceiver
    /// Click a receiver whose owner decides whether to accept the cast.
    case playOnReceiverWhileItsOwnerDecides
    /// Choose Disconnect in the playing receiver’s menu.
    case disconnectSettingsReceiver
    /// Choose Details in a receiver’s menu.
    case showSettingsReceiverDetails
    /// Turn off Play on other devices while a receiver plays.
    case askToDisableSettingsCast
    /// Confirm turning off Play on other devices.
    case confirmDisableSettingsCast
    /// Choose Delete in a format’s menu.
    case askToDeleteSettingsSaveFormat
    /// Confirm deleting a format.
    case deleteSettingsSaveFormat
    /// Add a value to the file name pattern.
    case addSettingsFilenameValue
    /// Add a value to the folder name pattern.
    case addSettingsFolderValue
    /// Type text into the file name pattern.
    case typeSettingsFilename
    /// Confirm turning off Discogs and clearing the stored key.
    case confirmDisableSettingsDiscogs
    /// Ask Discogs to check an unvalidated key again.
    case checkSettingsDiscogsKey
    /// Ask Discogs to check the key while bae still reads the stored one.
    case checkSettingsDiscogsKeyWhileReading
    /// Save a key that Discogs rejects.
    case rejectSettingsDiscogsKey
    /// Click Copy beside a running Subsonic server’s address.
    case copySettingsSubsonicAddress
    /// Turn on the MCP server when its settings write is refused.
    case refuseSettingsMcp
    /// Click Copy token when the pasteboard refuses the token.
    case refuseSettingsTokenCopy
    /// A click on a catalog's ⓘ in Settings' Import pane opens its popover.
    case openSettingsInfoTip
    /// A click on a link in a catalog's ⓘ popover opens the link's page.
    case openSettingsInfoTipLink
    /// Details beside a server that did not start says why in an alert.
    case openSettingsServerFailureDetails
    /// Copy token in Settings' Automation pane copies the MCP token.
    case copySettingsMcpToken
    /// A click on Available on in Settings' Subsonic pane opens its menu.
    case openSettingsSubsonicNetworkMenu
    /// Tab out of the emptied Subsonic password field.
    case leaveSettingsSubsonicEmptiedPassword
    /// Down in Settings' list of panes opens the next pane.
    case chooseSettingsPaneByArrowKey
    /// A click on Check for updates… in Settings' About pane.
    case checkSettingsForUpdates
    /// Type text into the folder name pattern.
    case typeSettingsFolderName
    /// Press Delete with the whole file name pattern selected.
    case clearSettingsFilename
    /// Press Delete after a file name value.
    case deleteSettingsFilenameValue
    /// Press Forward Delete before a file name value.
    case forwardDeleteSettingsFilenameValue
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
    /// A click on an artist's heading in the grid opens the artist.
    case openArtistFromGridHeading
    /// A click on the pinned strip opens its artist.
    case openArtistFromPinnedStrip
    /// A click on an open detail where it covers the pinned strip opens
    /// nothing.
    case clickDetailOverPinnedStrip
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
    /// Delete on that question while the album's detail is open deletes the
    /// album and closes its detail.
    case deleteOpenAlbum
    /// Delete on that question, which core refuses.
    case failDeleteAlbum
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
    case importList(ImportListInteraction)
    case identifierBand(IdentifierBandInteraction)
    case searchForm(SearchFormInteraction)
    case importPane(ImportPaneInteraction)
    case importBulk(ImportBulkInteraction)
    case previewOverlay(PreviewOverlayInteraction)
    case importSettings(ImportSettingsInteraction)
    /// A click on *Import to* while it is off opens no menu.
    case pressDisabledImportDestination
    /// A click on a track the search found reveals it in its album.
    case openSearchTrack
    /// A click on an artist the search found opens their page.
    case openSearchArtist
    /// A click on a composer the search found opens their page.
    case openSearchComposer
    /// A click on a work the search found opens its page.
    case openSearchWork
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
    /// A right click on a picked row of a track list opens its menu.
    case openListedTrackMenu
    /// Drop picked tracks on the now playing bar's Queue button.
    case dropTracksOnQueueButton
    /// Drop tracks that cannot be read on the Queue button, which shows why.
    case refuseDropOnQueueButton
    /// A playlist in a track menu's Add to playlist adds the track to it.
    case addTrackToPlaylist
    /// A playlist in the Add to playlist of picked tracks adds them to it.
    case addPickedToPlaylist
    /// New playlist… in a track menu's Add to playlist opens the New playlist
    /// sheet.
    case newPlaylistWithTrack
    /// Details… in a track menu's Add to playlist, after the playlists could
    /// not be read, shows why in an alert.
    case showPlaylistReadFailure
    /// Cancel on the New playlist sheet closes it.
    case cancelNewPlaylist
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
    /// Save as… in a playlist row's menu opens the save panel.
    case saveListedTrackAs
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
    /// Manage storage… in the album's menu opens the release's Storage sheet.
    case manageStorage
    /// A click on Details opens the release's Details sheet.
    case openDetails
    /// A click on Done closes the Details sheet.
    case closeDetails
    /// A click on the artist's name in Details opens the artist's page.
    case openArtistFromDetails
    /// A click on a work's title in Details opens the work's page.
    case openWorkFromDetails
    /// A click on the artist's name on the album's page opens the artist's
    /// page.
    case openArtistFromAlbum
    /// A click on the cover opens the release's pictures.
    case browseImages
    /// A click on an album page's ⋯ opens the album's menu.
    case openAlbumPageMenu
    /// The pointer comes onto a track's row and leaves it before the row
    /// fills.
    case passOverTrackRow
    /// The pointer rests on a track's row until the row fills.
    case restOnTrackRow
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
    /// The pointer comes onto a linked name, or goes from one of its lines to
    /// the other.
    case hoverLinkedName
    /// A click on History in the person's menu opens the side pane on its History tab.
    case openHistory
    /// A person's name in the History pane's choice shows that person's plays.
    case showHistoryOfPerson
    /// The calendar day changes while the History pane shows.
    case changeDayInHistory
    /// A double click on a play's row in History opens the track's album at the track.
    case openAlbumFromHistoryByDoubleClick
    /// Go to album in a History play's menu opens the track's album.
    case openAlbumFromHistoryMenu
    /// Play in a History play's menu plays the track's release from the track.
    case playFromHistoryMenu
    /// Play next in a History play's menu puts the track at the front of Up next.
    case playNextFromHistoryMenu
    /// Add to queue in a History play's menu puts the track at the end of Up next.
    case addToQueueFromHistoryMenu
    /// Play in the menu of History's picked plays plays their tracks.
    case playPickedFromHistoryMenu
    /// Press Retry where History says its first read failed.
    case retryFailedHistory
    /// Choose whose plays History shows while its reads wait.
    case chooseHistoryPersonWhileReading
    /// The reads of the second choice of whose plays History shows answer.
    case showSecondChosenHistory
    /// Press Play in the now playing bar.
    case resumeNowPlaying
    /// Press Pause in the now playing bar.
    case pauseNowPlaying
    /// Press Next in the now playing bar, or choose Next Track in the
    /// Playback menu.
    case nextTrack
    /// Press Previous near the start of the playing track, or choose Previous
    /// Track in the Playback menu.
    case previousTrack
    /// Press Previous past the first three seconds of the playing track.
    case restartTrack
    /// Drag the playing track’s seek bar to a new position.
    case seekNowPlaying
    /// Drag the playback volume slider.
    case changePlaybackVolume
    /// Drag the volume slider while playback moves to a receiver that takes
    /// no volume.
    case dragVolumeAsAReceiverTakesIt
    /// Press Mute in the now playing bar, or choose Mute in the Playback menu.
    case mutePlayback
    /// Press Unmute in the now playing bar.
    case unmutePlayback
    /// Press Repeat while repeat is off, or choose a Playback menu command
    /// that sets the mode to All.
    case repeatContext
    /// Press Repeat while the queue repeats what it plays from, or choose One
    /// in the Playback menu's Repeat submenu.
    case repeatTrack
    /// Press Repeat while the queue repeats the playing track.
    case repeatOff
    /// Click the playing track in the now playing bar.
    case goToNowPlaying
    /// Right click the playing track in the now playing bar.
    case openNowPlayingMenu
    /// Click the first time of the now playing bar's seek bar.
    case toggleRemainingTime
    /// Drop albums from the grid on the now playing bar's Queue button.
    case dropAlbumsOnQueueButton
    /// Press Play on in the now playing bar.
    case openPlayOn
    /// Pair on the pairing sheet's PIN, after which the receiver asks for a
    /// password.
    case pairAirPlayPinThenPassword
    /// Pair on the pairing sheet's PIN, which the receiver refuses.
    case pairAirPlayRefusedPin
    /// Pair on the pairing sheet's password, which the receiver refuses.
    case pairAirPlayRefusedPassword
    /// Undo in the pairing sheet's PIN.
    case undoAirPlayPin
    /// Redo in the pairing sheet's PIN.
    case redoAirPlayPin
    /// Press Queue while the side pane is closed.
    case openQueuePane
    /// Press Queue while the side pane is open.
    case closeQueuePane
    /// Press Close in the side pane.
    case closeSidePane
    /// Select History in the side pane.
    case selectHistoryTab
    /// Select Playlists in the side pane.
    case selectPlaylistsTab
    /// Select Queue in the side pane.
    case selectQueueTab
    /// Click a playlist in the side pane's list.
    case openPlaylist
    /// Press Back to Playlists over a playlist's page.
    case backToPlaylists
    /// Press New playlist… over the list of playlists.
    case openNewPlaylist
    /// Type a name in the New playlist sheet and press Create.
    case createPlaylist
    /// Press Play on a playlist's page.
    case playPlaylist
    /// Choose Shuffle in a playlist's options.
    case shufflePlaylist
    /// Change a playlist's name in its Edit playlist sheet and press Save.
    case savePlaylist
    /// Choose Delete playlist… and confirm.
    case deletePlaylist
    /// Double-click an entry of a playlist.
    case playPlaylistEntry
    /// Choose Remove from playlist in an entry's menu.
    case removePlaylistEntry
    /// A drag of an entry of the open playlist to another place moves it.
    case movePlaylistEntry
    /// Tracks dragged from the window onto a playlist in the side pane's list
    /// are added to its end.
    case dropTracksOnPlaylist
    /// Tracks dragged from the window onto the open playlist's entries are
    /// added where they are dropped.
    case dropTracksIntoPlaylist
    /// Press Play in the queue’s now playing card.
    case resumeFromQueueCard
    /// Press Pause in the queue’s now playing card.
    case pauseFromQueueCard
    /// Click the playing track in the queue’s now playing card.
    case goToNowPlayingFromQueue
    /// A right click on the queue's now playing card opens the track's menu.
    case openQueueCardMenu
    /// Choose Play in a queued track’s menu.
    case playQueuedEntry
    /// A double-click on a queue row skips to its entry.
    case playQueuedEntryByDoubleClick
    /// Choose Remove from queue in a queued track’s menu.
    case removeQueuedEntry
    /// A click on Remove in the hovered queue row removes its entry.
    case removeHoveredQueueEntry
    /// Drag a queued track to a new place in Up next.
    case reorderQueuedEntry
    /// Drop dragged tracks on the queue that says it is empty.
    case dropTracksOnEmptyQueue
    /// Click Details where the queue says it couldn't read the rest of what's
    /// playing from.
    case showUpcomingFailureDetails
    /// Click Retry where the queue says it couldn't read the rest of what's
    /// playing from.
    case retryUpcoming
    /// Press Clear in Up next.
    case clearUpNext
    /// Press Clear in the queue’s Playing from section.
    case clearPlayingFrom
    /// Turn shuffle on while the queue is open.
    case turnOnQueueShuffle
    /// Turn shuffle off while the queue is open.
    case turnOffQueueShuffle
    /// Up Arrow scrolls the highlighted item of a tall menu into view.
    case scrollMenuToHighlight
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
    /// Edit… in a person page's menu opens the editor.
    case editPerson
    /// A click on Cancel in the person editor closes it.
    case cancelPersonEdit
    /// A click on + Add in the editor's Other names adds the typed name.
    case addOtherName
    /// A click on Save in the person editor writes the changes and closes it.
    case savePerson
    /// A click on Browse sources… in the person editor opens the pictures.
    case browsePersonSources
    /// A click on a kept picture in the pictures sheet picks it.
    case pickKeptPicture
    /// A click on a source's picture in the pictures sheet picks it.
    case pickSourcePicture
    /// A click on Link <catalog>… in the person editor opens the catalog's
    /// artists.
    case openLinkCatalogSheet
    /// Merge… in a person page's menu opens the sheet that finds the other
    /// person.
    case openMergeSheet
    /// Typing in the merge sheet's field lists the people it finds.
    case findMergePerson
    /// Retry under the merge sheet's failed search runs the search again.
    case retryMergeFind
    /// A click on a found person in the merge sheet picks them.
    case pickMergePerson
    /// A click on Merge… in the merge sheet shows both people and the page
    /// they become.
    case previewMerge
    /// A click on Merge in the merge sheet merges the two people.
    case mergePerson
    /// A click on the other person's name under the merge sheet's question
    /// gives the merged page that name.
    case pickKeptName
    /// A click on Cancel under the merge sheet's question closes the sheet.
    case cancelMergeQuestion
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
    /// A click on Rename… in Settings' Library pane opens the Rename library
    /// sheet.
    case openRenameLibrary
    /// A click on Rename in the Rename library sheet renames the library.
    case renameLibrary
    /// A click on Rename in the Rename library sheet that core refuses.
    case refuseRenameLibrary
    /// A click on Cancel in the Rename library sheet while the name saves.
    case cancelRenameWhileSaving
    /// Show in Finder in Settings' Library pane.
    case showLibraryFolder
    /// Dismiss on a finished change under the library's name takes it off the
    /// Library pane, or says why core refused.
    case dismissLibraryAdminChange, refuseDismissLibraryAdminChange
    /// A click on Set up a cloud home… in Settings' Library pane opens the
    /// setup sheet.
    case openCloudHomeSetup
    /// Show in Finder in Settings' Library pane, or Reveal Library in Finder
    /// in the File menu, when Finder shows no folder opens an alert.
    case showLibraryFolderRefused, revealLibraryRefused
    /// Heart in the Albums or Tracks pop-up of Settings' Library pane makes
    /// the library rate albums or tracks with hearts.
    case chooseAlbumRatingSystem, chooseTrackRatingSystem
    /// A click on the title bar's Import or Library tab shows that section.
    case showImportSection, showLibrarySection
    /// Playlists in the person's menu opens the list of playlists.
    case openPlaylistsFromPersonMenu
    /// Done on Add a device, opened from the person's menu, closes the sheet,
    /// which ends the pairing.
    case closeAddDeviceFromPersonMenu
    /// Invite someone… in the person's menu opens the invite.
    case openInviteFromPersonMenu
    /// Set up a cloud home… in the person's menu opens the setup.
    case openCloudHomeSetupFromPersonMenu
    /// Add device… in the person's menu of a library with no cloud home says
    /// that the cloud home comes first.
    case askForCloudHomeFromPersonMenu
    /// Cancel on the sheet that asks for a cloud home first closes it.
    case closeCloudHomeFirst
    /// Set up a cloud home… on that sheet opens the setup in its place.
    case openSetupFromCloudHomeFirst
    /// Settings… in the person's menu opens Settings.
    case openSettingsFromPersonMenu
    /// Escape in the search field takes the keys out of it.
    case leaveSearchField
    /// A double click on an empty part of the title bar zooms the window.
    case zoomFromTitleBar
    /// A click on the title bar's Activity button opens the Activity panel.
    case openActivityPanel
    /// Toggle Queue in the View menu opens the side pane on the queue.
    case toggleQueueFromViewMenu
    /// The Toggle Queue shortcut opens the side pane on the queue.
    case toggleQueueWithShortcut
    /// The Settings shortcut opens the Settings window.
    case openSettingsWithShortcut
    /// Storage Manager in the View menu opens its window.
    case openStorageManagerFromViewMenu
    /// Cycle Repeat Mode in the Playback menu, when core cannot save the mode,
    /// shows why in an alert.
    case refuseRepeatModeFromPlaybackMenu
    /// Shuffle Library in the Playback menu, when core has nothing to play,
    /// says so in an alert.
    case shuffleNothingFromPlaybackMenu
    /// Pause Between Sides and Discs in the Playback menu turns the setting
    /// off.
    case pauseBetweenSidesFromPlaybackMenu
    /// Restore on Launch in the Playback menu saves the choice.
    case restoreOnLaunchFromPlaybackMenu
    /// Sync Now in the File menu asks core to sync.
    case syncNowFromFileMenu
    /// Copy Library ID in the File menu copies the open library's ID.
    case copyLibraryIdFromFileMenu
    /// Reveal Library in Finder in the File menu opens the library's folder.
    case openLibraryFolderFromFileMenu
    /// The app comes to the front and reads the libraries again, for File ▸
    /// Open Library.
    case reloadLibrariesOnActivation
    /// Open storage manager in the Activity panel opens its window.
    case openStorageManagerFromActivity
    /// Core's playback failure shows in an alert.
    case showPlaybackFailure
    /// A playback failure shows over the audio preview.
    case showPlaybackFailureOverPreview
    /// OK in the playback failure's alert dismisses it.
    case dismissPlaybackFailure
    /// Pair again… in the alert of a receiver that forgot this Mac casts to
    /// it.
    case pairAgain
    /// Pair again… on a receiver that refuses the cast shows its refusal.
    case pairAgainOnRefusingReceiver
    /// OK in the alert of a refused cast closes it.
    case dismissCastRefusal
    /// Core starts an audio preview.
    case startPreview
    /// Core ends the audio preview.
    case endPreview
    /// Core ends the audio preview under an alert.
    case endPreviewUnderAlert
    /// A folder dropped on the Library goes to Import.
    case dropFolderOnLibrary
    /// A folder dropped on Import is added there.
    case dropFolderOnImport
    /// Core reports a new position of the playing track.
    case changePlaybackPosition
    /// Full-Width Library in the View menu lets the albums take the width.
    case fullWidthFromViewMenu
    /// Artists in the View menu shows the library's artists.
    case artistsFromViewMenu
    /// Escape closes the menu of the view's name.
    case closeViewMenu
    /// Shuffle Library in the Playback menu plays the library shuffled.
    case shuffleLibraryFromMenu
    /// Continue on a restore code restores its library.
    case restoreFromCode
    /// Continue on a restore code without an S3 key asks for the key.
    case readRestoreCodeWithoutKey
    /// Add on the S3 key restores with it.
    case addS3Key
    /// Continue on an invite asks the person's name.
    case readInvite
    /// Join asks the inviter to let this Mac in.
    case joinLibrary
    /// Join whose request leaves no join under way says that something went
    /// wrong.
    case joinLeavingNoJoinUnderWay
    /// Continue on a pairing code shows the code to check.
    case readPairingCode
    /// Restore on a saved code opens its restore step.
    case openSavedCodeRestore
    /// Restore on the saved code's step restores its library.
    case restoreSavedCode
    /// Delete… on a saved code asks first.
    case askToDeleteSavedCode
    /// Delete in the question removes the saved code.
    case confirmDeleteSavedCode
    /// Clear cache in Storage settings removes the cached files.
    case clearStorageCache
    /// Choosing a size in Storage settings' Keep up to sets the cache limit.
    case chooseStorageCacheLimit
    /// The Ask before unpinning switch saves the choice.
    case toggleAskBeforeUnpinning
    /// Delete… beside Old library asks before it deletes.
    case askToDeleteBeforeReset
    /// Cancel in the question keeps the old library.
    case cancelDeleteBeforeReset
    /// Delete in the question deletes the old library.
    case confirmDeleteBeforeReset
    /// A drag moves the lightbox's zoomed picture with the pointer.
    case dragZoomedPicture
    /// A scroll moves the lightbox's zoomed picture.
    case scrollZoomedPicture
    /// A drag from beside the lightbox's zoomed picture moves nothing.
    case dragBesideZoomedPicture
    /// A drag from an arrow over the lightbox's zoomed picture moves nothing.
    case dragArrowOverZoomedPicture
    /// Retry under a failed storage measurement reads it again.
    case retryStorageRead
    /// Retry under a failed read of the MCP server's status reads it again.
    case retryMcpStatusRead
    case releaseEditor(ReleaseEditorInteraction)
    case castPicker(CastPickerInteraction)
    case syncPage(SyncPageInteraction)
    case peoplePage(PeoplePageInteraction)
    case storageAction(StorageActionInteraction)
    case leaving(LeavingInteraction)
    case storageManager(StorageManagerInteraction)
    case welcomeCode(WelcomeCodeInteraction)
    case welcomeRecovery(WelcomeRecoveryInteraction)
    case cloudHomeSetup(CloudHomeSetupInteraction)
    case lateDelete(LateDeleteInteraction)
    case notice(NoticeInteraction)
    case restoreCode(RestoreCodeInteraction)
    case sidePause(SidePauseInteraction)
    case lightbox(LightboxInteraction)
    case coverSheet(CoverSheetInteraction)
    case appLifecycle(AppLifecycleInteraction)
    case libraryOpening(LibraryOpeningInteraction)
}

// swiftlint:enable type_body_length

/// The Mac app's budgets of SwiftUI work (`WorkBudgetTable`). A view type has a
/// budget for its body runs and its placements. It has none for size and
/// alignment questions: SwiftUI asks a view as many as the stacks around it are
/// deep, whatever the view holds, so each interaction limits them in one total
/// (`layoutQuestions`).
enum WorkBudgets: WorkBudgetTableWithTurns {
    typealias BudgetedInteraction = Interaction
}
