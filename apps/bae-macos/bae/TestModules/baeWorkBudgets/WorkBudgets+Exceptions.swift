import BaeKitViews
import WorkBudgetTable

extension WorkBudgets {
    static let repeatedBodies = [
        RepeatedBody(
            view: "ArtworkPicture",
            runs: 2,
            reason:
                "a cover's picture draws the plain tile, then the picture once its load hands it over"
        ),
        RepeatedBody(
            view: "SavedCodesColumn",
            runs: 2,
            reason:
                "the welcome's column of saved restore codes draws nothing while their read runs, then what it answers"
        ),
        RepeatedBody(
            view: "MacLightboxStageImage",
            runs: 3,
            reason:
                "the lightbox's stage shows the ring, the decoded picture and its text, or why it has none"
        ),
    ]

    static let exceptions: [Exception] =
        (welcomeExceptions + settingsExceptions
        + librarySessionExceptions + libraryBackExceptions
        + libraryExceptions + releaseEditorExceptions + importPaneExceptions
        + syncAndPeopleExceptions
        + storageManagerExceptions + welcomeCodeExceptions
        + cloudHomeSetupExceptions + leavingExceptions
        + coverSheetExceptions
        + searchFormExceptions
        + noticeExceptions + castPickerExceptions
        + activityExceptions
        + [
            openCodeEntryFromMenuExceptions,
            openCodeEntryOverLibraryExceptions,
            openCodeEntryWithWindowClosedExceptions,
            createLibraryFromSheetExceptions,
        ]
        + [appLifecycleExceptions])
        .flatMap { $0 }

    private static let librarySessionExceptions: [[Exception]] = [
        exceptions(
            of: .mainWindow(.closeLibrary),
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
            of: .mainWindow(.cancelLibraryRename),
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
        switchToListedLibraryExceptions,
        exceptions(
            of: .queueAndPlaylists(.cancelPlaylistEdit),
            [
                (
                    "The sheet leaves the modal stack and AppKit returns focus to the playlist window.",
                    ["ModalHosted": [.body: 8]]
                )
            ]
        ),
    ]

    private static let libraryBackExceptions: [[Exception]] = [
        exceptions(
            of: .libraryBrowse(.goBackInTheHeadingToAPage),
            [
                (
                    "The new Back draws with no name, then with the name that its read answers.",
                    [
                        "MacLibraryBack": [.body: 2],
                        "MacBackButton": [.body: 2],
                    ]
                )
            ]
        )
    ]

    private static let libraryExceptions: [[Exception]] = [
        openArtistFromGridHeadingExceptions,
        openArtistFromPinnedStripExceptions,
        openSearchAlbumExceptions,
        openSearchAlbumFromImportExceptions,
        openImportListMenuExceptions,
        openImportExceptions,
        importSearchExceptions,
        expandImportGroupExceptions,
        expandImportGroupsExceptions,
        refreshImportFolderExceptions,
        selectImportRowExceptions,
        shiftClickFromRowScrolledAwayExceptions,
        separateImportRowExceptions,
        showImportListFailureDetailsExceptions,
        retryImportListExceptions,
        clearImportRowExceptions,
        skipTwoImportRowsExceptions,
        skipImportSelectionExceptions,
        revealSelectionAgainExceptions,
        identifyImportSelectionExceptions,
        importImportSelectionExceptions,
        showFoundImportExceptions,
        goToIdentifyingExceptions,
        showImportedBudget.views,
        showSkippedBudget.views,
        openSearchArtistExceptions,
        openSearchComposerExceptions,
        openSearchTrackExceptions,
        openSearchWorkExceptions,
        readComposerSortOverArtistsExceptions,
        openPlaylistExceptions,
        artistsFromViewMenuExceptions,
        backToPlaylistsExceptions,
        openNewPlaylistExceptions,
        createPlaylistExceptions,
        savePlaylistExceptions,
        deletePlaylistExceptions,
        removePlaylistEntryExceptions,
        movePlaylistEntryExceptions,
        dropTracksOnPlaylistExceptions,
        dropTracksIntoPlaylistExceptions,
        retryFailedArtistsExceptions,
        showArtistsExceptions,
        showComposersExceptions,
        showComposersAfterArtistScroll.views,
        showEmptyComposers.views,
        showUnreadableComposers.views,
        typeSearchExceptions,
        typeSearchOverPickedTrackExceptions,
        typeSearchAfterWheelExceptions,
        deleteTypedSearchAfterWheelExceptions,
        focusSearchWithResultsExceptions,
        showSearchByClickExceptions,
        typeFailingSearchExceptions,
        answerSearchAfterPickExceptions,
        replaceSearchWithSpaceExceptions,
        typeSearchWithNoMatchesExceptions,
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
        failedDetailsExceptions,
        storageSheetFilesExceptions,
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
        goBackFromSeeAllExceptions,
        openMemberExceptions,
        goBackFromMemberExceptions,
        openLackedAlbumExceptions,
        goBackFromLackedAlbumExceptions,
        openLackedWorkExceptions,
        goBackFromLackedWorkExceptions,
        openHeldWorkFromLackedPageExceptions,
        openLackedWorkFromLackedPageExceptions,
        openPicturesExceptions,
        showSeeAllFailureDetailsExceptions,
        openPartFromComposerPageExceptions,
        openPartFromWorkPageExceptions,
        showRecordingCreditsExceptions,
        backFromWorkPageExceptions,
        openHistoryExceptions,
        retryFailedHistoryExceptions,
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
        dropTracksOnEmptyQueueExceptions,
        showUpcomingFailureDetailsExceptions,
        turnOnQueueShuffleExceptions,
        turnOffQueueShuffleExceptions,
        browsePersonSourcesExceptions,
        pickKeptPictureExceptions,
        pickSourcePictureExceptions,
        pickAnotherSourcePictureExceptions,
        addPersonPictureExceptions,
        removePersonPictureExceptions,
        editPersonExceptions,
        savePersonExceptions,
        openLinkCatalogSheetExceptions,
        personEditorExceptions,
        openMergeSheetExceptions,
        pickArtistInListExceptions,
        pickComposerInListExceptions,
        previewMergeExceptions,
        openActivityPanelExceptions,
        pressImportBulkRowExceptions,
    ]
}
