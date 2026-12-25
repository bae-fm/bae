import BaeKitViews
import WorkBudgetTable

// Swift declares an enum's cases in its body, so the body grows by a case
// with each interaction.
// swiftlint:disable type_body_length

/// An interaction the person has with the app, which one interaction test
/// performs.
enum Interaction: Hashable, Sendable {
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
    /// Add library opens the menu for creating, scanning or entering a code.
    case showAddLibraryMenu
    /// Clicking a library on the welcome list opens it.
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
    /// Save a key that Discogs rejects.
    case rejectSettingsDiscogsKey
    /// Click Copy beside a running Subsonic server’s address.
    case copySettingsSubsonicAddress
    /// Turn on the MCP server when its settings write is refused.
    case refuseSettingsMcp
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
    /// Typing what nothing matches shows *No matches*.
    case typeSearchWithNoMatches
    /// Typing on after a turn of the wheel hid the results shows the new
    /// text's results.
    case typeSearchAfterWheel
    /// Deleting a letter typed after a turn of the wheel hid the results, before
    /// the search's pause ends, shows the earlier text's results again.
    case deleteTypedSearchAfterWheel
    /// *Search* takes the keyboard back to a field whose results are hidden,
    /// and shows them.
    case focusSearchWithResults
    /// A click on an album the search found opens it in the grid.
    case openSearchAlbum
    /// A click on an album the search found while Import shows opens it in
    /// the Library.
    case openSearchAlbumFromImport
    case importList(ImportListInteraction)
    case importPane(ImportPaneInteraction)
    case importSettings(ImportSettingsInteraction)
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
    /// A click on History in the person's menu opens the side pane on its History tab.
    case openHistory
    /// A person's name in the History pane's choice shows that person's plays.
    case showHistoryOfPerson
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
    /// Press Play in the now playing bar.
    case resumeNowPlaying
    /// Press Pause in the now playing bar.
    case pauseNowPlaying
    /// Press Next in the now playing bar.
    case nextTrack
    /// Press Previous near the start of the playing track.
    case previousTrack
    /// Press Previous past the first three seconds of the playing track.
    case restartTrack
    /// Drag the playing track’s seek bar to a new position.
    case seekNowPlaying
    /// Drag the playback volume slider.
    case changePlaybackVolume
    /// Press Mute in the now playing bar.
    case mutePlayback
    /// Press Unmute in the now playing bar.
    case unmutePlayback
    /// Press Repeat while repeat is off.
    case repeatContext
    /// Press Repeat while the queue repeats what it plays from.
    case repeatTrack
    /// Press Repeat while the queue repeats the playing track.
    case repeatOff
    /// Click the playing track in the now playing bar.
    case goToNowPlaying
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
    /// Press Play in the queue’s now playing card.
    case resumeFromQueueCard
    /// Press Pause in the queue’s now playing card.
    case pauseFromQueueCard
    /// Click the playing track in the queue’s now playing card.
    case goToNowPlayingFromQueue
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
    /// A click on Set up a cloud home… in Settings' Library pane opens the
    /// setup sheet.
    case openCloudHomeSetup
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
    /// A click on the title bar's Activity button opens the Activity panel.
    case openActivityPanel
    /// Toggle Queue in the View menu opens the side pane on the queue.
    case toggleQueueFromViewMenu
    /// Full-Width Library in the View menu lets the albums take the width.
    case fullWidthFromViewMenu
    /// Artists in the View menu shows the library's artists.
    case artistsFromViewMenu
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
    /// Retry under a failed storage measurement reads it again.
    case retryStorageRead
    /// Retry under a failed read of the MCP server's status reads it again.
    case retryMcpStatusRead
    case releaseEditor(ReleaseEditorInteraction)
    case syncPage(SyncPageInteraction)
    case peoplePage(PeoplePageInteraction)
    case storageAction(StorageActionInteraction)
    case leaving(LeavingInteraction)
    case storageManager(StorageManagerInteraction)
    case welcomeCode(WelcomeCodeInteraction)
    case cloudHomeSetup(CloudHomeSetupInteraction)
    case lateDelete(LateDeleteInteraction)
}

// swiftlint:enable type_body_length

/// The Mac app's budgets of SwiftUI work (`WorkBudgetTable`). A view type has a
/// budget for its body runs and its placements. It has none for size and
/// alignment questions: SwiftUI asks a view as many as the stacks around it are
/// deep, whatever the view holds, so each interaction limits them in one total
/// (`layoutQuestions`).
enum WorkBudgets: WorkBudgetTableWithTurns {
    typealias BudgetedInteraction = Interaction

    static let turnExceptions: [TurnException] =
        settingsTurnExceptions + welcomeTurnExceptions
        + releaseEditorTurnExceptions + importPaneTurnExceptions
        + syncAndPeopleTurnExceptions + storageManagerTurnExceptions
        + storageActionTurnExceptions + leavingTurnExceptions
        + cloudHomeSetupTurnExceptions
        + menuChoiceTurns + [
            openALibraryUnderRenameLibraryTurns,
            TurnException(
                interaction: .closeLibrary,
                turns: 3,
                reason:
                    "The window shows the closing screen, replaces it with the welcome chooser and fits the chooser's size."
            ),
            openAlbumDetailTurns,
            playAlbumFromCardMenuTurns,
            addAlbumSortCriterionTurns,
            changeAlbumSortFieldTurns,
            changeArtistSortFieldTurns,
            closeAlbumDetailByButtonTurns,
            closeAlbumDetailByCardTurns,
            deleteAlbumTurns,
            groupAlbumsByArtistTurns,
            openArtistFromGridHeadingTurns,
            openArtistFromPinnedStripTurns,
            openSearchAlbumTurns,
            openSearchAlbumFromImportTurns,
            importSearchTurns,
            importSortTurns,
            collapseImportGroupsTurns,
            collapseImportGroupTurns,
            expandImportGroupTurns,
            expandImportGroupsTurns,
            refreshImportFolderTurns,
            selectAllImportsTurns,
            selectImportRowTurns,
            selectNextImportRowTurns,
            commandClickImportTurns,
            shiftClickImportTurns,
            shiftArrowImportTurns,
            separateImportRowTurns,
            skipImportSelectionTurns,
            identifyImportSelectionTurns,
            importImportSelectionTurns,
            showFoundImportTurns,
            showImportedBudget.turns,
            showSkippedBudget.turns,
            openSearchArtistTurns,
            openSearchComposerTurns,
            openSearchTrackTurns,
            openSearchWorkTurns,
            removeAlbumSortCriterionTurns,
            openPlaylistTurns,
            openPlaylistsFromPersonMenuTurns,
            toggleQueueFromViewMenuTurns,
            artistsFromViewMenuTurns,
            createPlaylistTurns,
            deletePlaylistTurns,
            reverseAlbumSortTurns,
            showArtistsTurns,
            showComposersTurns,
            showComposersAfterArtistScroll.turns,
            showEmptyComposers.turns,
            showUnreadableComposers.turns,
            switchAlbumDetailInRowTurns,
            switchAlbumDetailToAnotherRowTurns,
            typeSearchTurns,
            typeSearchWithNoMatchesTurns,
            ungroupAlbumsTurns,
            addAlbumToQueueTurns,
            addPickedToPlaylistTurns,
            addPickedToQueueTurns,
            addTrackToPlaylistTurns,
            addTrackToQueueTurns,
            browseImagesTurns,
            clearAlbumRatingTurns,
            clearTrackRatingTurns,
            deleteAlbumFromPageTurns,
            deleteReleaseTurns,
            heartAlbumTurns,
            heartTrackTurns,
            manageStorageTurns,
            openArtistFromAlbumTurns,
            openArtistFromDetailsTurns,
            openDetailsTurns,
            openFromTrackCreditsTurns,
            openWorkFromDetailsTurns,
            playAlbumTurns,
            playAlbumNextTurns,
            playFromTrackTurns,
            playPickedNextTurns,
            playPickedTracksTurns,
            playTrackFromMenuTurns,
            playTrackNextTurns,
            rateAlbumTurns,
            rateTrackTurns,
            setPrimaryReleaseTurns,
            showTrackCreditsTurns,
            shuffleAlbumTurns,
            unheartAlbumTurns,
            unheartTrackTurns,
            openWorkFromComposerPageTurns,
            openPartFromComposerPageTurns,
            openPartFromWorkPageTurns,
            openReleaseFromWorkPageTurns,
            openAlbumFromRecordingTurns,
            showRecordingCreditsTurns,
            backFromWorkPageTurns,
            openHistoryTurns,
            showHistoryOfPersonTurns,
            playNextFromHistoryMenuTurns,
            addToQueueFromHistoryMenuTurns,
            playQueuedEntryTurns,
            browsePersonSourcesTurns,
            pickKeptPictureTurns,
            pickSourcePictureTurns,
            editPersonTurns,
            openAlbumFromPersonPageTurns,
            openLinkCatalogSheetTurns,
            openMergeSheetTurns,
            pickArtistInListTurns,
            pickComposerInListTurns,
            previewMergeTurns,
        ] + filterFoundImportsTurns
}

extension WorkBudgets {
    static let repeatedBodies = [
        RepeatedBody(
            view: "ArtworkPicture",
            runs: 2,
            reason:
                "a cover's picture draws the plain tile, then the picture once its load hands it over"
        )
    ]

    static let exceptions: [Exception] =
        (welcomeExceptions + openingExceptions + settingsExceptions
        + librarySessionExceptions
        + libraryExceptions + releaseEditorExceptions + importPaneExceptions
        + syncAndPeopleExceptions
        + storageManagerExceptions + welcomeCodeExceptions
        + cloudHomeSetupExceptions + lateDeleteExceptions + leavingExceptions)
        .flatMap { $0 }

    private static let librarySessionExceptions: [[Exception]] = [
        exceptions(
            of: .closeLibrary,
            [
                (
                    "The primary window shows shutdown progress and then switches to the welcome chooser.",
                    ["MainWindowRoot": [.body: 2]]
                ),
                (
                    "The chooser shows the first-run actions after the library and restore-code listings arrive.",
                    ["MacWelcomeHome": [.body: 3], "Logo": [.body: 2]]
                ),
            ]
        ),
        exceptions(
            of: .cancelLibraryRename,
            [
                (
                    "The name field ends editing as AppKit dismisses the sheet and returns focus to the window.",
                    [
                        "FieldColumn": [.body: 2],
                        "MacSheet": [.body: 2],
                        "MacTextField": [.body: 2],
                        "MacSettingsLibraryRename": [.body: 2],
                        "ModalHosted": [.body: 9],
                    ]
                )
            ]
        ),
        openALibraryUnderRenameLibraryExceptions,
        exceptions(
            of: .cancelPlaylistEdit,
            [
                (
                    "The sheet leaves the modal stack and AppKit returns focus to the playlist window.",
                    ["ModalHosted": [.body: 8]]
                )
            ]
        ),
    ]

    private static let openingExceptions: [[Exception]] = [
        openAlbumDetailExceptions
    ]

    private static let libraryExceptions: [[Exception]] = [
        addAlbumSortCriterionExceptions,
        changeAlbumSortFieldExceptions,
        closeAlbumDetailByButtonExceptions,
        closeAlbumDetailByCardExceptions,
        deleteAlbumExceptions,
        deleteOpenAlbumExceptions,
        groupAlbumsByArtistExceptions,
        openArtistFromGridHeadingExceptions,
        openArtistFromPinnedStripExceptions,
        openSearchAlbumExceptions,
        openSearchAlbumFromImportExceptions,
        openImportListMenuExceptions,
        openImportExceptions,
        filterFoundImportsExceptions,
        importSearchExceptions,
        expandImportGroupExceptions,
        expandImportGroupsExceptions,
        refreshImportFolderExceptions,
        selectImportRowExceptions,
        selectNextImportRowExceptions,
        separateImportRowExceptions,
        skipImportSelectionExceptions,
        identifyImportSelectionExceptions,
        importImportSelectionExceptions,
        showFoundImportExceptions,
        showImportedBudget.views,
        showSkippedBudget.views,
        openSearchArtistExceptions,
        openSearchComposerExceptions,
        openSearchTrackExceptions,
        openSearchWorkExceptions,
        removeAlbumSortCriterionExceptions,
        openPlaylistExceptions,
        artistsFromViewMenuExceptions,
        backToPlaylistsExceptions,
        openNewPlaylistExceptions,
        createPlaylistExceptions,
        savePlaylistExceptions,
        deletePlaylistExceptions,
        removePlaylistEntryExceptions,
        movePlaylistEntryExceptions,
        reverseAlbumSortExceptions,
        showArtistsExceptions,
        showComposersExceptions,
        showComposersAfterArtistScroll.views,
        showEmptyComposers.views,
        showUnreadableComposers.views,
        switchAlbumDetailInRowExceptions,
        switchAlbumDetailToAnotherRowExceptions,
        typeSearchExceptions,
        typeSearchAfterWheelExceptions,
        deleteTypedSearchAfterWheelExceptions,
        focusSearchWithResultsExceptions,
        typeSearchWithNoMatchesExceptions,
        ungroupAlbumsExceptions,
        addAlbumToQueueExceptions,
        addPickedToPlaylistExceptions,
        addPickedToQueueExceptions,
        addTrackToPlaylistExceptions,
        addTrackToQueueExceptions,
        browseImagesExceptions,
        cancelNewPlaylistExceptions,
        clearAlbumRatingExceptions,
        clearTrackRatingExceptions,
        deleteAlbumFromPageExceptions,
        deleteReleaseExceptions,
        heartAlbumExceptions,
        heartTrackExceptions,
        askToDeleteBeforeResetExceptions,
        cancelDeleteBeforeResetExceptions,
        confirmDeleteBeforeResetExceptions,
        manageStorageExceptions,
        openArtistFromAlbumExceptions,
        openArtistFromDetailsExceptions,
        openDetailsExceptions,
        openFromTrackCreditsExceptions,
        openWorkFromDetailsExceptions,
        playAlbumExceptions,
        playAlbumNextExceptions,
        playFromTrackExceptions,
        playPickedNextExceptions,
        playPickedTracksExceptions,
        playTrackFromMenuExceptions,
        playTrackNextExceptions,
        rateAlbumExceptions,
        rateTrackExceptions,
        setPrimaryReleaseExceptions,
        showTrackCreditsExceptions,
        shuffleAlbumExceptions,
        unheartAlbumExceptions,
        unheartTrackExceptions,
        openWorkFromComposerPageExceptions,
        openSeeAllExceptions,
        openPartFromComposerPageExceptions,
        openPartFromWorkPageExceptions,
        openReleaseFromWorkPageExceptions,
        openAlbumFromRecordingExceptions,
        showRecordingCreditsExceptions,
        backFromWorkPageExceptions,
        openHistoryExceptions,
        nextTrackExceptions,
        previousTrackExceptions,
        restartTrackExceptions,
        mutePlaybackExceptions,
        unmutePlaybackExceptions,
        repeatContextExceptions,
        repeatTrackExceptions,
        repeatOffExceptions,
        openPlayOnExceptions,
        pairAirPlayPinThenPasswordExceptions,
        pairAirPlayRefusedPinExceptions,
        pairAirPlayRefusedPasswordExceptions,
        openQueuePaneExceptions,
        closeQueuePaneExceptions,
        selectHistoryTabExceptions,
        playQueuedEntryExceptions,
        playQueuedEntryByDoubleClickExceptions,
        removeQueuedEntryExceptions,
        removeHoveredQueueEntryExceptions,
        clearUpNextExceptions,
        turnOnQueueShuffleExceptions,
        turnOffQueueShuffleExceptions,
        browsePersonSourcesExceptions,
        pickKeptPictureExceptions,
        pickSourcePictureExceptions,
        editPersonExceptions,
        savePersonExceptions,
        openAlbumFromPersonPageExceptions,
        openLinkCatalogSheetExceptions,
        openMergeSheetExceptions,
        pickArtistInListExceptions,
        pickComposerInListExceptions,
        previewMergeExceptions,
        openActivityPanelExceptions,
    ]
}
