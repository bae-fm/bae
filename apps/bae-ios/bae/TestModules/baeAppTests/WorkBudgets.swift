import WorkBudgetTable

/// An interaction the person has with the app, which one interaction test
/// performs.
enum Interaction {
    /// A tap on an album's tile in the grid opens the album's detail.
    case openAlbumDetail
    /// Choosing History in the person's menu opens History, which lists the
    /// library's plays under their days.
    case openHistory
    /// Choosing History in the person's menu opens History of a library with
    /// no plays, which says so.
    case openEmptyHistory
    /// Choosing a person in History's menu of whose plays lists that person's
    /// plays alone.
    case showAPersonsPlays
    /// Choosing a person with no plays in History's menu says there are no
    /// plays from them.
    case showAPersonWithNoPlays
    /// A tap on a play in History opens the play's album.
    case openPlayedAlbum
    /// Choosing Libraries in the library screen's More menu opens the screen
    /// that lists the device's libraries.
    case openLibraries
    /// Back on Libraries returns to the library screen.
    case leaveLibraries
    /// Choosing Details… in a library's row menu opens a sheet with how the
    /// library stands and where it is stored.
    case openLibraryDetails
    /// A tap on another library's row opens it in place of the open one.
    case switchLibrary
    /// Choosing Remove… in another library's row menu asks whether to remove
    /// it.
    case askToRemoveLibrary
    /// Choosing Remove in the question removes the library and lists the
    /// rest.
    case removeLibrary
    /// Choosing Remove… in the open library's row menu closes the library.
    case removeOpenLibrary
    case openTransferActivity
    case closeTransferActivity
    case openPinningFromActivity
    case pausePinningFromActivity
    case resumePinningFromActivity
    case openSyncFromActivity
    case showActivityProblem
    case dismissActivityProblem
    case pausePinQueue
    case resumePinQueue
    case retryPinQueue
    case retryPin
    case showPinFailure
    case cancelPin
    case choosePinsAtOnce
    case leavePinning
    case openStorageReleases
    case filterStoragePinned
    case filterStorageNotPinned
    case filterStorageAll
    case leaveStorageReleases
    case pinAlbumRelease
    case askToUnpinAlbumRelease
    case unpinAlbumRelease
    /// A tap on the mini player's track opens the full player.
    case openFullPlayer
    /// A tap on the mini player's Play resumes the paused track.
    case resumeFromMiniPlayer
    /// A tap on the mini player's Next moves to the next track.
    case nextFromMiniPlayer
    /// A tap on the full player's Pause pauses the playing track.
    case pauseInFullPlayer
    /// A tap on the full player's Next moves to the next track.
    case nextInFullPlayer
    /// A tap on the full player's Previous moves to the previous track.
    case previousInFullPlayer
    /// An adjust of the full player's position line seeks a step into the track.
    case seekInFullPlayer
    /// An adjust of the full player's volume line sets the volume a step lower.
    case setVolume
    /// A tap on the full player's Repeat sets the next repeat mode.
    case setRepeat
    /// A pull down on the full player's card closes it.
    case closeFullPlayer
    /// A tap on the full player's More opens the playing track's menu.
    case openTrackMenu
    /// A tap on the full player's Play on… opens the Play on sheet.
    case openPlayOn
    /// A tap on the full player's Queue opens the queue sheet.
    case openQueue
    /// A tap on a queue row skips to its track.
    case skipToQueueRow
    /// A tap on Remove from queue in a queue row's menu removes the row.
    case removeFromQueue
    /// A lifted queue row moves to another row's place.
    case moveQueueRow
    /// A tap on the library's More menu and then on Settings opens Settings.
    case openSettingsFromMore
    /// A tap on About in Settings opens the About page.
    case openAbout
    /// A tap on Tone in Appearance and then on a tone checks the tone.
    case chooseTone
    /// A tap on Library in Settings opens the Library page.
    case openLibraryPage
    /// A tap on Name on the Library page opens the Rename library sheet.
    case openRenameLibrary
    /// A tap on Tracks on the Library page and then on a rating system checks it.
    case chooseTrackRatings
    /// A tap on Pause between sides and discs turns it off.
    case turnOffPauseBetweenSides
    /// A tap on Restore on launch turns it off.
    case turnOffRestoreOnLaunch
    /// A tap on a loudness choice on the Playback page checks it.
    case chooseLoudness
    /// A tap on Play on other devices turns it on.
    case turnOnPlayOnOtherDevices
    /// A tap on Pin over Wi-Fi only turns it on.
    case turnOnPinOverWiFi
    /// A tap on Pins at once and then on a count checks the count.
    case choosePinsAtOnceInSettings
    /// A tap on Keep up to and then on a size checks the size.
    case chooseKeepUpTo
    /// A tap on Clear cache clears the cache.
    case clearCache
    /// A tap on Sync on the Library page opens the Sync page.
    case openSyncPage
    /// A tap on the sync status's fix Retry now asks sync to run now.
    case retrySyncNow
    /// A tap on the sync status's fix Sign in to S3 opens the S3 key sheet.
    case openS3KeySheetFromSignIn
    /// A tap on Replace key opens the S3 key sheet.
    case openS3KeySheet
    /// Typing a new key's two fields and a tap on Save checks the key and uses it.
    case replaceS3Key
    /// A tap on Show code shows the whole restore code.
    case showRestoreCode
    /// A tap on Reset from cloud… asks the reset's question.
    case askResetFromCloud
    /// A tap on Reset in the reset's question runs the reset.
    case confirmResetFromCloud
    /// A tap on Finish reset from cloud finishes a reset that stopped partway.
    case finishResetFromCloud
    /// A tap on Finish removing this library finishes a removal that stopped partway.
    case finishRemoval
    /// A tap on Cancel leaves a removal that stopped partway waiting.
    case leaveRemovalUnfinished
    /// A tap on Retry finishes deleting the files of a removed library.
    case retryRemoval
    /// A tap on Retry on a failed step runs the step again.
    case retryFailedStep
    /// A tap on Details on a failed step shows its cause.
    case showFailureDetails
    /// A tap on a part's row on a work's page opens the part's own page.
    case openWorkPart
    /// A tap on a release's row on a work's page opens the release's album.
    case openWorkRelease
    /// A tap on New playlist opens the New playlist sheet.
    case openNewPlaylistSheet
    /// A tap on Cancel closes the New playlist sheet.
    case cancelNewPlaylist
    /// A tap on a playlist's row opens its page.
    case openPlaylist
    /// A tap on Done in the Edit playlist sheet renames the playlist.
    case renamePlaylist
    /// A tap on Delete in the delete question deletes the playlist and returns to Playlists.
    case deletePlaylist
    /// A choice of Remove from playlist in an entry's menu takes the entry out.
    case removePlaylistEntry
    /// A long press and a drag move an entry to another entry's place.
    case moveEntryByDrag
    /// A tap on Play on a playlist's page plays the playlist.
    case playPlaylist
    /// A choice of Shuffle in Playlist options plays the playlist shuffled.
    case shufflePlaylist
    /// A tap on an entry plays the playlist from it.
    case playFromEntry
    /// A tap on a playlist's row in the Add to playlist sheet adds the track to it.
    case addTrackToPlaylist
    /// A tap on Done in the New playlist sheet makes the playlist and opens its page.
    case makePlaylist
}

/// The iOS app's budgets of SwiftUI work (`WorkBudgetTable`).
enum WorkBudgets: WorkBudgetTable {
    typealias BudgetedInteraction = Interaction

    static let turnExceptions: [TurnException] =
        [
            openAlbumDetailTurns, openHistoryTurns, openEmptyHistoryTurns, showAPersonsPlaysTurns,
            showAPersonWithNoPlaysTurns, openPlayedAlbumTurns, openLibrariesTurns,
            leaveLibrariesTurns,
            removeOpenLibraryTurns, openLibraryDetailsTurns, askToRemoveLibraryTurns,
            removeLibraryTurns, switchLibraryTurns,
            chooseKeepUpToTurns,
            choosePinsAtOnceInSettingsTurns,
            chooseToneTurns,
            chooseTrackRatingsTurns,
            closeFullPlayerTurns,
            openAboutTurns,
            openLibraryPageTurns,
            openPlayOnTurns,
            openQueueTurns,
            skipToQueueRowTurns,
            removeFromQueueTurns,
            moveQueueRowTurns,
            openRenameLibraryTurns,
            openS3KeySheetTurns,
            openS3KeySheetFromSignInTurns,
            openSettingsFromMoreTurns,
            openSyncPageTurns,
            replaceS3KeyTurns,
            openWorkPartTurns,
            openWorkReleaseTurns,
            openPlaylistTurns,
            renamePlaylistTurns,
            deletePlaylistTurns,
            removePlaylistEntryTurns,
            addTrackToPlaylistTurns,
            makePlaylistTurns,
            moveEntryByDragTurns,
        ] + transferTurns

    static let exceptions: [Exception] =
        openAlbumDetailExceptions + openHistoryExceptions + openEmptyHistoryExceptions
        + showAPersonsPlaysExceptions + showAPersonWithNoPlaysExceptions
        + openPlayedAlbumExceptions + openLibrariesExceptions + leaveLibrariesExceptions
        + openLibraryDetailsExceptions + switchLibraryExceptions
        + askToRemoveLibraryExceptions + removeLibraryExceptions
        + removeOpenLibraryExceptions + transferExceptions
        + chooseKeepUpToExceptions
        + choosePinsAtOnceInSettingsExceptions
        + chooseToneExceptions
        + chooseTrackRatingsExceptions
        + closeFullPlayerExceptions
        + openAboutExceptions
        + openFullPlayerExceptions
        + openLibraryPageExceptions
        + openPlayOnExceptions
        + openQueueExceptions
        + skipToQueueRowExceptions
        + removeFromQueueExceptions
        + moveQueueRowExceptions
        + openRenameLibraryExceptions
        + openS3KeySheetExceptions
        + openS3KeySheetFromSignInExceptions
        + openSettingsFromMoreExceptions
        + openSyncPageExceptions
        + replaceS3KeyExceptions
        + setVolumeExceptions
        + openWorkPartExceptions
        + openWorkReleaseExceptions
        + openNewPlaylistSheetExceptions + openPlaylistExceptions + deletePlaylistExceptions
        + removePlaylistEntryExceptions + moveEntryByDragExceptions + makePlaylistExceptions
}
