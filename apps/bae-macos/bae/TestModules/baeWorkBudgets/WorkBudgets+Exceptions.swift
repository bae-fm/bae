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
            runs: 4,
            reason:
                "the lightbox's stage takes a Retry or a new picture, then shows the spinner, the decoded picture and its selectable text"
        ),
    ]

    static let exceptions: [Exception] =
        (welcomeExceptions + openingExceptions + settingsExceptions
        + librarySessionExceptions
        + libraryExceptions + releaseEditorExceptions + importPaneExceptions
        + syncAndPeopleExceptions
        + storageManagerExceptions + welcomeCodeExceptions
        + cloudHomeSetupExceptions + lateDeleteExceptions + leavingExceptions
        + coverSheetExceptions
        + searchFormExceptions
        + noticeExceptions + castPickerExceptions
        + [appLifecycleExceptions])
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
        switchToListedLibraryExceptions,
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
        exceptions(
            of: .scrollAlbumGridToUnreadRows,
            [
                (
                    "the grid draws as each of two windows of rows arrives: the one the wheel asked for on its way to the end, and the one at the end",
                    ["MacAlbumGrid": [.body: 2]]
                )
            ]
        ),
        addAlbumSortCriterionExceptions,
        albumsArriveAtTheTopExceptions,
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
        importSearchExceptions,
        expandImportGroupExceptions,
        expandImportGroupsExceptions,
        refreshImportFolderExceptions,
        selectImportRowExceptions,
        selectNextImportRowExceptions,
        shiftClickFromRowScrolledAwayExceptions,
        separateImportRowExceptions,
        showImportedRowExceptions,
        showImportListFailureDetailsExceptions,
        retryImportListExceptions,
        clearImportRowExceptions,
        skipTwoImportRowsExceptions,
        skipImportSelectionExceptions,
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
        removeAlbumSortCriterionExceptions,
        revealMovedAlbumExceptions,
        revealTrackExceptions,
        scrollEndsRevealExceptions,
        groupedAlbumLeavesExceptions,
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
        reverseAlbumSortExceptions,
        retryFailedAlbumsExceptions,
        retryFailedArtistsExceptions,
        showArtistsExceptions,
        showComposersExceptions,
        showComposersAfterArtistScroll.views,
        showEmptyComposers.views,
        showUnreadableComposers.views,
        switchAlbumDetailInRowExceptions,
        switchAlbumDetailToAnotherRowExceptions,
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
        editPersonExceptions,
        savePersonExceptions,
        openAlbumFromPersonPageExceptions,
        openLinkCatalogSheetExceptions,
        openMergeSheetExceptions,
        pickArtistInListExceptions,
        pickComposerInListExceptions,
        previewMergeExceptions,
        openActivityPanelExceptions,
        pressImportBulkRowExceptions,
    ]
}
