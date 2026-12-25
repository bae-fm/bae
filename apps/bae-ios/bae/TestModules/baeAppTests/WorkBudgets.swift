import BaeKit
import BaeKitViews
import WorkBudgetTable

/// An interaction the person has with the app, which one interaction test
/// performs.
enum Interaction: Hashable {
    case openAddLibrary
    case openWelcomeCode
    case openWelcomeCodeOnEmptyDevice
    case typeWelcomeCode
    case submitInvalidWelcomeCode
    case openWelcomeScanner
    case closeWelcomeScanner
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
    /// A tap on Pair with a PIN, after which the AirPlay receiver asks for a
    /// password.
    case pairAirPlayPinThenPassword
    /// A tap on Pair with a PIN that the AirPlay receiver refuses.
    case pairAirPlayRefusedPin
    /// A tap on the full player's Queue opens the queue sheet.
    case openQueue
    /// A tap on a queue row skips to its track.
    case skipToQueueRow
    /// A tap on Remove from queue in a queue row's menu removes the row.
    case removeFromQueue
    /// A lifted queue row moves to another row's place.
    case moveQueueRow
    /// A tap on Settings in More or the person's menu opens the list of pages.
    case openSettingsFromMenu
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
    /// A tap on Play on other devices while a receiver plays, then on Turn off,
    /// turns it off.
    case turnOffPlayOnOtherDevicesWhilePlaying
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
    /// A tap on Reconnect whose reconnect fails on the open Sync page shows why
    /// there.
    case failReconnectOnSyncPage
    /// A tap on Reconnect, then back to the Library page before the
    /// reconnect fails.
    case leaveSyncPageWhileReconnecting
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
    /// A tap on Retry on a failed reset resets again and opens the library.
    case retryReset
    /// A tap on Sign in again… on a refused reset signs in, resets and opens the library.
    case signInAgainOnResetScreen
    /// A tap on Sign in again… on a reset that stopped partway signs in, finishes it and opens the library.
    case signInAgainOnUnfinishedReset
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
    /// A tap on Done in the Edit playlist sheet, then the sheet closes before
    /// core refuses the edit.
    case closePlaylistSheetWhileSaving
    /// A tap on Delete in the delete question deletes the playlist and returns to Playlists.
    case deletePlaylist
    /// A tap on Delete in the delete question, which core refuses, shows the
    /// error and Retry under the bar.
    case reportPlaylistDeleteFailure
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
    /// A tap on Continue with an invite typed shows the step that asks the name.
    case readInvite
    /// A tap on Join shows the code to tell the inviter.
    case joinLibrary
    /// A tap on OK on an ended invite returns to the welcome.
    case acknowledgeEndedInvite
    /// A tap on Continue with a pairing code typed shows the code to check.
    case readPairingCode
    /// A tap on Continue with an S3 restore code that holds no key asks for it.
    case readRestoreCodeWithoutKey
    /// A tap on Add on the S3 key sheet restores with the typed key.
    case addS3Key
    /// A tap on Continue with a restore code typed restores its library.
    case restoreFromCode
    /// A tap on a saved restore code's row restores its library.
    case restoreSavedCode
    /// Choosing Delete… in a saved code's menu asks whether to delete it.
    case askToDeleteSavedCode
    /// Choosing Delete in the question deletes the saved code.
    case deleteSavedCode
    /// Choosing Details… in a welcome row's menu opens the library's details.
    case openWelcomeLibraryDetails
    /// Choosing Remove… in a welcome row's menu asks whether to remove it.
    case askToRemoveWelcomeLibrary
    /// A tap on Remove in the question removes the library from this iPhone.
    case removeWelcomeLibrary
    /// An interaction with People and devices and the screens it opens.
    case people(PeopleInteraction)
    /// A tap on Playlists in the person's menu opens the Playlists screen.
    case openPlaylistsFromMenu
    /// VoiceOver's Move up on a playlist's row moves the entry one place up.
    case moveEntryUp
    /// VoiceOver's Move down on a playlist's row moves the entry one place down.
    case moveEntryDown
    /// VoiceOver's Move down on a playlist's row, which core refuses, puts
    /// the entry back.
    case reportMoveEntryFailure
    /// A tap on the back button returns from an album to Albums.
    case closeAlbumByBackButton
    /// A swipe from the leading edge returns from an album to Albums.
    case closeAlbumBySwipe
    /// A tap on the library's search field opens Search.
    case openSearch
    /// Typing an album title shows the albums that match.
    case searchForAlbum
    /// Typing a query that matches several kinds shows the results in section order.
    case searchAcrossSections
    /// Typing text that matches no record shows an empty result.
    case searchWithNoMatches
    /// Editing a search query keeps the previous results until their replacement arrives.
    case replaceSearchQuery
    /// A tap on Clear empties the field and restores the library view.
    case clearSearch
    /// A tap on Cancel closes Search and restores the library view.
    case cancelSearch
    /// A tap on an album result opens its album page.
    case openAlbumFromSearch
    /// A choice in the view menu opens the album grid.
    case showAlbums
    /// A choice in the view menu opens the artists list.
    case showArtists
    /// A choice in the view menu opens the composers list.
    case showComposers
    /// Group by artist adds an artist heading to the grid.
    case groupAlbumsByArtist
    /// Turning off Group by artist returns to a flat grid.
    case ungroupAlbums
    /// Title in the More menu orders the albums by title.
    case sortAlbumsByTitle
    /// Artist in the More menu orders the albums by artist.
    case sortAlbumsByArtist
    /// Year in the More menu orders the albums by year.
    case sortAlbumsByYear
    /// Date added in the More menu orders the albums by date added.
    case sortAlbumsByDateAdded
    /// Descending in the Albums More menu reverses the order.
    case reverseAlbumSort
    /// Name in the Artists More menu orders the artists by name.
    case sortArtistsByName
    /// Albums in the Artists More menu orders the artists by album count.
    case sortArtistsByAlbumCount
    /// Descending in the Artists More menu reverses the order.
    case reverseArtistSort
    /// Name in the Composers More menu orders the composers by name.
    case sortComposersByName
    /// Works in the Composers More menu orders the composers by work count.
    case sortComposersByWorkCount
    /// Releases in the Composers More menu orders composers by linked release count.
    case sortComposersByReleaseCount
    /// Descending in the Composers More menu reverses the order.
    case reverseComposerSort
    /// Shuffle library starts playback and the mini player names the track.
    case shuffleLibrary
    /// A tap on the person's picture opens the person's menu.
    case openPersonMenu
    /// A tap on the grouped grid's heading opens the artist's page.
    case openArtistFromGroup
    /// A tap on an artist result opens the artist's page.
    case openArtistFromSearch
    /// A tap on a track result opens its album at the track.
    case openTrackFromSearch
    /// A tap on a composer result opens the composer's page.
    case openComposerFromSearch
    /// A tap on a work result opens the work's page.
    case openWorkFromSearch
    /// Tapping Album options opens the release actions.
    case openAlbumOptions
    /// Tapping Play starts the shown release.
    case playAlbum
    /// Choosing Shuffle plays the shown release shuffled.
    case shuffleAlbum
    /// Tapping a track plays the release from that track.
    case playAlbumTrack
    /// Choosing the track’s VoiceOver Play action plays from that track.
    case playTrackFromAlbumMenu
    /// Choosing Play next adds the release at the front of Up Next.
    case playAlbumNext
    /// Choosing Add to queue adds the release to Up Next.
    case addAlbumToQueue
    /// Choosing Play next in a track menu adds that track next.
    case playAlbumTrackNext
    /// Choosing Add to queue in a track menu adds that track.
    case addAlbumTrackToQueue
    /// Holding a track opens its menu.
    case openAlbumTrackMenu
    /// Choosing Add to playlist opens the playlist sheet.
    case showAlbumTrackPlaylists
    /// Choosing Credits shows the track’s credits.
    case showAlbumTrackCredits
    /// Tapping Done closes the Credits sheet.
    case closeAlbumTrackCredits
    /// Tapping Rate shows the current choice and rating actions.
    case openAlbumRatingChoices
    /// Choosing stars rates the album.
    case rateAlbumOnIphone
    /// Choosing Clear rating clears the album’s rating.
    case clearAlbumRatingOnIphone
    /// Choosing Add heart hearts the album.
    case heartAlbumOnIphone
    /// Choosing Remove heart clears the album’s heart.
    case unheartAlbumOnIphone
    /// Tapping Cancel removes the release’s pending pin.
    case cancelAlbumPin
    /// Tapping Retry queues the release’s pin again.
    case retryAlbumPin
    /// Tapping the release name shows its release choices.
    case openAlbumReleaseChoices
    /// Choosing a release shows that release’s tracks.
    case pickAlbumRelease
    /// Choosing Delete album asks before removing the album.
    case askToDeleteAlbumOnIphone
    /// Confirming Delete removes the album and returns to the grid.
    case deleteAlbumOnIphone
    /// Confirming a refused delete keeps the album open and shows Retry.
    case reportAlbumDeleteFailure
    /// An album delete that ends after the artist page opened over the album
    /// closes the album's page and the artist page.
    case finishAlbumDeleteUnderArtistPage
    /// A change on another device takes what a screen shows from the library.
    case leftLibrary(LeftLibraryInteraction)
    /// Tapping Show where it is names the device with the release.
    case showAlbumDevice
    /// Scrolling past the tracks shows the release’s details.
    case showAlbumReleaseDetails
    /// Tapping a credit opens the artist’s page.
    case openArtistFromAlbumDetails
    /// Tapping a part opens its work’s page.
    case openWorkFromAlbumDetails
    /// Tapping the cover opens the release’s pictures.
    case openAlbumGallery
    /// Tapping a thumbnail shows that picture.
    case pickAlbumPicture
    /// Zooming a picture requests the tiles for its visible area.
    case zoomAlbumPicture
    /// Tapping Close returns to the album.
    case closeAlbumGallery
    /// Tapping an Artists row opens its artist page.
    case openListedArtist
    /// Tapping a Composers row opens its composer page.
    case openListedComposer
    /// Tapping See all opens the person’s full album list.
    case seeAllPersonAlbums
    /// Tapping Back returns from the full list to the person’s page.
    case closePersonSection
    /// Tapping an album on a person’s page opens that album.
    case openAlbumFromPerson
    /// Tapping a band member opens that person’s page.
    case openBandMember
    /// Tapping a work on a person’s page opens the work.
    case openWorkFromPerson
    /// Tapping a part on a person’s page opens its work.
    case openPartFromPerson
    /// Choosing Edit opens the person’s editor.
    case openPersonEditor
    /// Tapping Cancel closes the editor without writing.
    case cancelPersonEdit
    /// Choosing a language changes the editor’s text fields.
    case changePersonEditLanguage
    /// Tapping Source beside Name shows the linked source’s name.
    case openPersonNameSources
    /// Picking a name from a source fills the name field.
    case pickPersonNameSource
    /// Tapping Save writes the edit and returns to the person’s page.
    case savePersonEdit
    /// Tapping Browse sources shows kept and fetched pictures.
    case openPersonPictures
    /// Tapping a source’s picture opens it in the viewer.
    case viewSourcePersonPicture
    /// Tapping Done returns from Pictures to the editor.
    case closePersonPictures
    /// Choosing Merge opens the finder with its field focused.
    case openPersonMerge
    /// Typing a name finds other people to merge.
    case findPersonToMerge
    /// Picking a person shows the merge preview and name choice.
    case previewPersonMerge
    /// Tapping a website on a person’s page asks before opening it.
    case askToOpenPersonWebsite
    /// Confirming the question opens the person’s website.
    case openPersonWebsite
    /// Cancelling the question keeps the person’s page open.
    case cancelPersonWebsite
    /// Tapping More shows the person’s page actions.
    case openPersonOptions
    /// Tapping More under the bio expands the whole text.
    case expandPersonBio
    /// Tapping Source beside Bio shows the linked source’s bio.
    case openPersonBioSources
    /// Picking a bio source fills the bio field.
    case pickPersonBioSource
    /// Tapping Source beside Links shows the linked source’s links.
    case openPersonLinkSources
    /// Picking a links source fills the links field.
    case pickPersonLinkSource
    /// Typing in Another name enables Add.
    case typePersonOtherName
    /// Tapping Add inserts the new name among the other names.
    case addPersonOtherName
    /// Tapping Remove takes the other name out of the draft.
    case removePersonOtherName
    /// Typing in an other-name field updates the draft.
    case renamePersonOtherName
    /// Choosing Link MusicBrainz opens a search for the person’s name.
    case openPersonCatalogSearch
    /// Editing the catalog search shows matches for the new name.
    case typePersonCatalogSearch
    /// Picking a catalog match links the record and returns to the editor.
    case pickPersonCatalogRecord
    /// Tapping Cancel leaves the merge finder without merging.
    case cancelPersonMerge
    /// Tapping the other name changes the merge preview’s name.
    case choosePersonMergeName
    /// Tapping Merge returns to the page with the chosen name.
    case confirmPersonMerge
    /// Cancelling the preview returns to the finder.
    case backToPersonMergeFinder
    /// Tapping a kept picture opens it in the viewer.
    case viewKeptPersonPicture
    /// Tapping Close returns from the viewer to Pictures.
    case closePersonPictureViewer
    /// Tapping a MusicBrainz link opens its catalog address.
    case openPersonTrustedLink
    /// Choosing Link Discogs shows that the phone needs a key.
    case openPersonDiscogsSearch
    /// Tapping Keep saves a source picture and shows Kept.
    case keepSourcePersonPicture
    /// Tapping Remove closes the viewer and removes its tile.
    case removeKeptPersonPicture
    /// Tapping Use as main marks the chosen picture as the main picture.
    case setMainPersonPicture
    /// An interaction with the screen that restores over this iPhone's copy.
    case restoreOver(RestoreOverInteraction)
}

/// The iOS app's budgets of SwiftUI work (`WorkBudgetTable`).
enum WorkBudgets: WorkBudgetTable {
    typealias BudgetedInteraction = Interaction

    @MainActor
    static func overBudget(
        _ interaction: Interaction,
        counter: ViewWorkCounter
    ) -> [String] {
        let questions = layoutQuestions(countedBy: counter)
        printCountedWork(
            interaction,
            questions: questions,
            turns: counter.layoutTurns
        )
        return overBudgetWork(interaction, counter: counter, layoutQuestions: questions)
    }

    private static let chooseTrackRatingsExceptions = exceptions(
        of: .chooseTrackRatings,
        [
            (
                "the navigation bar and swipe target update as Tracks opens",
                ["IosNavBar": [.body: 3], "IosSwipeBack": [.body: 3]]
            ),
            (
                "the read fills the choices, the write disables and enables them, and the read moves the checkmark",
                [
                    "IosList": [.body: 4],
                    "IosRow": [.body: 12],
                    "IosSection": [.body: 4],
                    "RatingSystemChoicesContent": [.body: 5],
                    "SettingsChoiceSection": [.body: 4],
                ]
            ),
        ]
    )

    static let exceptions: [Exception] =
        [
            askToRemoveLibraryExceptions,
            backToPersonMergeFinderExceptions,
            cancelPersonEditExceptions,
            cancelSearchExceptions,
            changePersonEditLanguageExceptions,
            chooseKeepUpToExceptions,
            choosePinsAtOnceInSettingsExceptions,
            chooseToneExceptions,
            chooseTrackRatingsExceptions,
            clearSearchExceptions,
            closeAlbumByBackButtonExceptions,
            closeAlbumBySwipeExceptions,
            confirmPersonMergeExceptions,
            deleteAlbumOnIphoneExceptions,
            expandPersonBioExceptions,
            findPersonToMergeExceptions,
            groupAlbumsByArtistExceptions,
            heartAlbumOnIphoneExceptions,
            leaveLibrariesExceptions,
            leftLibraryUnderEditorExceptions,
            moveQueueRowExceptions,
            openAboutExceptions,
            openAlbumDetailExceptions,
            openAlbumFromPersonExceptions,
            openAlbumFromSearchExceptions,
            openAlbumGalleryExceptions,
            openArtistFromAlbumDetailsExceptions,
            openArtistFromGroupExceptions,
            openArtistFromSearchExceptions,
            openBandMemberExceptions,
            openComposerFromSearchExceptions,
            openEmptyHistoryExceptions,
            openFullPlayerExceptions,
            openHistoryExceptions,
            openLibrariesExceptions,
            openLibraryDetailsExceptions,
            openLibraryPageExceptions,
            openListedArtistExceptions,
            openListedComposerExceptions,
            openPartFromPersonExceptions,
            openPersonBioSourcesExceptions,
            openPersonCatalogSearchExceptions,
            openPersonDiscogsSearchExceptions,
            openPersonEditorExceptions,
            openPersonLinkSourcesExceptions,
            openPersonMergeExceptions,
            openPersonNameSourcesExceptions,
            openPersonPicturesExceptions,
            openPlayedAlbumExceptions,
            pairAirPlayCodeExceptions,
            readInviteExceptions,
            joinLibraryExceptions,
            acknowledgeEndedInviteExceptions,
            readPairingCodeExceptions,
            readRestoreCodeWithoutKeyExceptions,
            addS3KeyExceptions,
            restoreFromCodeExceptions,
            restoreSavedCodeExceptions,
            deleteSavedCodeExceptions,
            openWelcomeLibraryDetailsExceptions,
            askToRemoveWelcomeLibraryExceptions,
            removeWelcomeLibraryExceptions,
            openPeopleExceptions,
            removePictureExceptions,
            removePersonExceptions,
            addDeviceFromMenuExceptions,
            inviteFromMenuExceptions,
            saveNameExceptions,
            openListeningHistoryExceptions,
            chooseHistorySharingExceptions,
            openPersonExceptions,
            openDevicesExceptions,
            addDeviceExceptions,
            openInviteExceptions,
            confirmCutOffTooEarlyExceptions,
            confirmCutOffWhileSyncingExceptions,
            createInviteExceptions,
            openPlaylistsFromMenuExceptions,
            openQueueExceptions,
            openS3KeySheetExceptions,
            openS3KeySheetFromSignInExceptions,
            openSettingsFromMenuExceptions,
            openSyncPageExceptions,
            openTrackFromSearchExceptions,
            openWorkFromAlbumDetailsExceptions,
            openWorkFromPersonExceptions,
            openWorkFromSearchExceptions,
            pickAlbumPictureExceptions,
            pickAlbumReleaseExceptions,
            pickPersonBioSourceExceptions,
            pickPersonCatalogRecordExceptions,
            pickPersonLinkSourceExceptions,
            pickPersonNameSourceExceptions,
            previewPersonMergeExceptions,
            removeFromQueueExceptions,
            removeLibraryExceptions,
            removeOpenLibraryExceptions,
            removePersonOtherNameExceptions,
            resetAgainExceptions,
            restoreOverCopyExceptions,
            addRestoreOverKeyExceptions,
            followRestoreOverExceptions,
            replaceS3KeyExceptions,
            replaceSearchQueryExceptions,
            reportAlbumDeleteFailureExceptions,
            reportMoveEntryFailureExceptions,
            reverseAlbumSortExceptions,
            reverseArtistSortExceptions,
            reverseComposerSortExceptions,
            savePersonEditExceptions,
            searchAcrossSectionsExceptions,
            searchForAlbumExceptions,
            searchWithNoMatchesExceptions,
            seeAllPersonAlbumsExceptions,
            showAlbumReleaseDetailsExceptions,
            showAlbumTrackCreditsExceptions,
            showAlbumTrackPlaylistsExceptions,
            showAlbumsExceptions,
            showArtistsExceptions,
            showComposersExceptions,
            skipToQueueRowExceptions,
            sortAlbumsByArtistExceptions,
            sortAlbumsByDateAddedExceptions,
            sortAlbumsByTitleExceptions,
            sortAlbumsByYearExceptions,
            sortArtistsByAlbumCountExceptions,
            sortArtistsByNameExceptions,
            sortComposersByNameExceptions,
            sortComposersByReleaseCountExceptions,
            sortComposersByWorkCountExceptions,
            switchLibraryExceptions,
            turnOffPlayOnOtherDevicesWhilePlayingExceptions,
            typePersonCatalogSearchExceptions,
            ungroupAlbumsExceptions,
            unheartAlbumOnIphoneExceptions,
            viewKeptPersonPictureExceptions,
            viewSourcePersonPictureExceptions,
            deletePlaylistExceptions,
            makePlaylistExceptions,
            openPlaylistExceptions,
            openWorkPartExceptions,
            openWorkReleaseExceptions,
        ]
        .flatMap { $0 } + transferExceptions + welcomeExceptions

    private static let welcomeExceptions: [Exception] =
        exceptions(
            of: .openWelcomeCode,
            [
                (
                    "The code sheet takes focus and the background lists the libraries again.",
                    [
                        "IosWelcomeAddCode": [.body: 2], "IosWelcomeAddCodeEntering": [.body: 2],
                        "IosList": [.body: 5], "IosScreen": [.body: 2], "IosSection": [.body: 4],
                        "IosSheet": [.body: 3], "IosTextField": [.body: 8],
                        "SavedCodesSection": [.body: 2], "IosWelcomeLibraries": [.body: 2],
                    ]
                )
            ]
        )
        + exceptions(
            of: .openWelcomeCodeOnEmptyDevice,
            [
                (
                    "The code sheet takes focus and the background lists the empty library again.",
                    [
                        "IosWelcomeAddCode": [.body: 2], "IosWelcomeAddCodeEntering": [.body: 2],
                        "IosButton": [.body: 4], "IosList": [.body: 4], "IosScreen": [.body: 3],
                        "IosSection": [.body: 3], "IosSheet": [.body: 3],
                        "IosTextField": [.body: 8],
                        "IosWelcomeActions": [.body: 2], "IosWelcomeHome": [.body: 2],
                        "IosWelcomeLibraries": [.body: 3],
                    ]
                )
            ]
        )
        + [.typeWelcomeCode, .submitInvalidWelcomeCode]
        .flatMap { interaction in
            exceptions(
                of: interaction,
                [
                    (
                        "The sheet updates Continue and measures the content again.",
                        [
                            "IosSheet": [.body: 2], "IosTextField": [.body: 2],
                        ]
                    )
                ]
            )
        }
        + exceptions(
            of: .closeWelcomeScanner,
            [
                (
                    "The welcome reads the library list and the saved codes in separate turns.",
                    [
                        "IosScreen": [.body: 2], "SavedCodesSection": [.body: 2],
                        "IosWelcomeLibraries": [.body: 2],
                    ]
                )
            ]
        )
}
