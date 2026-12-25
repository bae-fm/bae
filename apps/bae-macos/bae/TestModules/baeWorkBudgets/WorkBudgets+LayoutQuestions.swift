/// The size, placement and alignment questions SwiftUI may ask all the views
/// together for the first time in each interaction, as many as it asks on the
/// run's fixture. An
/// interaction that opens one of bae's menus counts its panel's questions
/// too: the panel's content answers once as the menu measures it and once
/// at the panel's size.
extension WorkBudgets {
    static let layoutQuestionTotals: [Interaction: Int] =
        [
            importLayoutQuestionTotals, castPickerQuestionTotals,
            librarySearchLayoutQuestionTotals, appLifecycleQuestionTotals,
            syncAndPeopleLayoutQuestionTotals,
            libraryOpeningLayoutQuestionTotals,
        ]
        .reduce(otherLayoutQuestionTotals) { totals, more in
            totals.merging(more) { _, _ in
                preconditionFailure(
                    "an interaction has two budgets of questions"
                )
            }
        }

    /// The totals of the interactions of screens other than Import's and the
    /// Play on popover, and other than library search's and those of the Sync
    /// and People pages.
    /// The totals of opening a library are in a file of their own too.
    private static let otherLayoutQuestionTotals: [Interaction: Int] = [
        // The menu's panel answers as it opens: its face, content and shadow.
        .notice(.openChoices): 29,
        .notice(.pickChoice): 0,
        .notice(.pressButton): 0,
        .notice(.pressOffButton): 0,
        // The alert's panel of causes answers as the alert opens.
        .notice(.openDetails): 8,
        .notice(.copyAlertDetails): 0,
        .notice(.closeDetails): 0,
        .notice(.retry): 0,
        .notice(.askForDetails): 0,
        .notice(.dismiss): 0,
        .notice(.clickRow): 0,
        .notice(.copyCauses): 0,
        .notice(.copyCausesByScreenReader): 0,
        .importBulk(.pressRow): 0,
        .importBulk(.pressRowThatIsOff): 0,
        // The menu's panel answers as it opens: its face, content and shadow.
        .importBulk(.openDestinationMenu): 29,
        .importBulk(.pickDestination): 0,
        .importBulk(.pressWhileRunning): 0,
        // The progress line leaves, so the card moves and its rows lay out
        // again.
        .importBulk(.cancel): 198,
        .previewOverlay(.close): 0,
        .previewOverlay(.pressEscape): 0,
        .previewOverlay(.clickScrim): 0,
        .previewOverlay(.clickSheet): 0,
        // The seek bar's view answers as the button beside it changes its
        // glyph.
        .previewOverlay(.pause): 4,
        .previewOverlay(.play): 0,
        .previewOverlay(.seek): 0,
        .restoreCode(.copy): 0,
        .restoreCode(.print): 0,
        .restoreCode(.copyScanCode): 0,
        .sidePause(.pressReturn): 0,
        .sidePause(.pressEscape): 0,
        .sidePause(.play): 0,
        .sidePause(.close): 0,
        .sidePause(.clickCard): 0,
        // The card grows by the hint, which lays out the box and the buttons.
        .sidePause(.clearKeepPausing): 41,
        .sidePause(.clickScrim): 0,
        // The countdown's line is a label that ticks, which keeps its size.
        .sidePause(.countDown): 0,
        // The zoomed picture is an AppKit view, so moving it asks SwiftUI
        // nothing.
        .dragZoomedPicture: 0,
        .scrollZoomedPicture: 0,
        .dragBesideZoomedPicture: 0,
        .dragArrowOverZoomedPicture: 0,
        // The stage's spinner shows while the picture that was asked for
        // again, or the next one, is on its way. A change from the picture
        // or the notice to the spinner also lays out the stage's image.
        .lightbox(.retryZoom): 4,
        .lightbox(.clickForwardArrow): 12,
        .lightbox(.retryLoad): 12,
        .lightbox(.showNextAfterZoom): 12,
        .lightbox(.clickPicture): 0,
        .lightbox(.clickBesidePicture): 0,
        .lightbox(.clickBesideThumbnails): 0,
        .lightbox(.pressEscape): 0,
        .lightbox(.clickClose): 0,
        .lightbox(.pressSpace): 0,
        // A resized window lays out the stage and the caption again.
        .lightbox(.resizeWindow): 14,
        .lightbox(.resizeZoomedWindow): 14,
        .lightbox(.zoomAndDragUnreadPicture): 0,
        .lightbox(.zoomBeforeTiles): 0,
        .lightbox(.zoomToUnreadableScreen): 0,
        .lightbox(.zoomAndDragBeforeSize): 0,
        .lightbox(.pinchBeforeSize): 0,
        .coverSheet(.pressTwoTiles): 0,
        .coverSheet(.saveWithReturn): 10,
        .coverSheet(.browseWithArrow): 0,
        .coverSheet(.closeDuringLookup): 0,
        .coverSheet(.goRoundWithArrow): 0,
        .coverSheet(.clickStepThatIsOff): 0,
        // A spinner answers once as the list scrolls.
        .coverSheet(.scrollPictures): 1,
        .coverSheet(.pressSpaceWithoutPictures): 0,
        .coverSheet(.openLightboxWithSpace): 13,
        .coverSheet(.closeEmptiedLightbox): 0,
        .coverSheet(.closeReturnedLightbox): 0,
        .coverSheet(.doubleClickTileThatIsOff): 0,
        .releaseEditor(.openLibraryReleaseEditor): 1913,
        // The dropdown's face, its backdrop and its shadow answer again as the
        // panel shrinks to the artists left.
        .releaseEditor(.removeLibraryReleaseArtist): 267,
        // The artist field adds the “1 new” badge beside the updated credit
        // line: 145 after three credits, and 146 after ten, whose line is
        // longer than the field.
        .releaseEditor(.addLibraryReleaseArtist): 146,
        // The artist field draws the replacing person with no badge.
        .releaseEditor(.creditSuggestedPerson): 130,
        // The Details button's error box answers as it opens the alert.
        .releaseEditor(.openArtistCatalogsFailureDetails): 8,
        .releaseEditor(.openAlbumSearchFailureDetails): 8,
        .releaseEditor(.refuseEditorDocument): 0,
        // Each change of the form lays out the label rows and the buttons.
        .releaseEditor(.typeInALabelAfterARefusedRemoval): 775,
        // The buttons turn off and on again, and the failure's line shows.
        .releaseEditor(.refuseSaveDroppingTrackData): 258,
        // The search pane lays out its groups and pressing rows.
        .releaseEditor(.openSearchOnEarlierResults): 1384,
        .releaseEditor(.findReleaseFromCover): 0,
        // The closing sheet's buttons turn on again as the apply stops.
        .releaseEditor(.closeReleaseEditorWhileApplying): 186,
        // In the active app, SwiftUI lays the closing sheet's views out once
        // more as the sheet detaches, and no view runs its body.
        .releaseEditor(.closeLibraryReleaseEditor): 0,
        .releaseEditor(.editReleaseAlbumTitle): 0,
        .releaseEditor(.closeReleaseEditorWhileSaving): 0,
        .releaseEditor(.saveOverAReplacedLabelList): 254,
        .releaseEditor(.saveAfterARefusedLabelList): 712,
        .releaseEditor(.closeCoverPickerWhileSaving): 18,
        // The preview's spinner, which shows that the pick saves.
        .releaseEditor(.pickCoverWhileAnEarlierPickSaves): 28,
        // Over the fake core, whose search answers in the order the test
        // gives; the release groups' views answer most.
        .releaseEditor(.searchCatalog): 1176,
        .releaseEditor(.identifyReleaseAutomatically): 356,
        .releaseEditor(.leaveReleaseSearch): 1247,
        // The applied values and the facts they change reach the form in one
        // update, after the search closes; eight runs count 1646.
        .releaseEditor(.pickReleasePressing): 1646,
        // Repeats give this count with and without the editor's view fixes.
        .releaseEditor(.cancelLibraryReleaseEdits): 238,
        // In the active app, SwiftUI lays the closing sheet's views out once
        // more as the sheet detaches, and no view runs its body.
        .releaseEditor(.saveLibraryReleaseEdit): 11,
        .releaseEditor(.askToDropReleaseTrackData): 0,
        .releaseEditor(.acceptDropReleaseTrackData): 0,
        .releaseEditor(.cancelDropReleaseTrackData): 0,
        .releaseEditor(.refuseToSaveClearedRelease): 0,
        // Repeats give this count with and without the editor's view fixes.
        .releaseEditor(.refuseStaleReleaseSave): 242,
        // Repeats give 288 or 169: the editor's disabled and enabled states
        // lay out in one run-loop turn or two.
        .releaseEditor(.refuseSaveOverRefusedTrackTitle): 288,
        .releaseEditor(.refuseSaveOverRefusedField): 258,
        .releaseEditor(.pickNewAlbumForRelease): 144,
        .releaseEditor(.pickReleasesAlbumAgain): 144,
        // The picker measures the selected album's title and credit line.
        .releaseEditor(.pickExistingAlbumForRelease): 144,
        .releaseEditor(.editReleaseAlbumYear): 0,
        .releaseEditor(.editReleasePressingYear): 0,
        .releaseEditor(.setReleaseStatus): 140,
        .releaseEditor(.setReleaseCountry): 140,
        .releaseEditor(.setReleasePackaging): 140,
        .releaseEditor(.addReleaseDiscogsDetail): 236,
        .releaseEditor(.removeReleaseDiscogsDetail): 196,
        .releaseEditor(.editReleaseLabel): 0,
        .releaseEditor(.editReleaseBarcode): 0,
        .releaseEditor(.refuseGoneReleaseLabel): 242,
        .releaseEditor(.addReleaseLabel): 356,
        .releaseEditor(.removeReleaseLabel): 200,
        .releaseEditor(.addReleaseBarcode): 247,
        .releaseEditor(.removeReleaseBarcode): 191,
        .releaseEditor(.changeReleaseMediumCount): 238,
        .releaseEditor(.removeReleaseMedium): 209,
        .releaseEditor(.addReleaseMedium): 356,
        .releaseEditor(.unlinkReleaseRecords): 147,
        .releaseEditor(.resetReleaseToFileMetadata): 153,
        // Repeats give this count with and without the editor's view fixes.
        .releaseEditor(.refuseToResetReleaseFileTags): 263,
        // The cleared values and the facts they change reach the form in one
        // update; eight runs count 636.
        .releaseEditor(.clearReleaseMetadata): 636,
        .releaseEditor(.editReleaseTrackTitle): 0,
        // The count includes an alignment question that the length column of
        // each of the three track rows answers.
        .releaseEditor(.addReleaseTrackArtist): 123,
        .releaseEditor(.playTrackInReleaseEditor): 0,
        // Three repeats of the case give this count each time. It counts the
        // Side or disc menu's panel with the window.
        .releaseEditor(.moveReleaseCueSheet): 489,
        // It counts the Audio file menu's panel with the window.
        .releaseEditor(.rebindReleaseCueFile): 272,
        // Repeats give this count with and without the editor's view fixes.
        .releaseEditor(.ignoreReleaseCueSheet): 485,
        .releaseEditor(.pressAddedTrackArtist): 0,
        .releaseEditor(.refuseCueAudioFile): 0,
        // The picker lays out the preview when the gallery arrives.
        .releaseEditor(.openEditorCoverPicker): 383,
        // In the active app, SwiftUI lays the closing sheet's views out once
        // more as the sheet detaches, and no view runs its body.
        .releaseEditor(.closeEditorCoverPicker): 0,
        // Use as cover closes the picker, whose sheet's views are laid out once
        // more as it detaches, as when Done closes it.
        .releaseEditor(.changeCoverInEditor): 26,
        // The lightbox, its caption and its thumbnails add 61 questions to the
        // picker.
        .releaseEditor(.openImageInEditor): 444,
        // The stage's image lays out as it changes to the spinner, and the
        // spinner with it.
        .releaseEditor(.advanceEditorLightbox): 12,
        .releaseEditor(.zoomEditorLightbox): 0,
        .releaseEditor(.doubleClickEditorLightbox): 0,
        .releaseEditor(.doubleClickZoomedEditorLightbox): 0,
        .releaseEditor(.closeEditorLightbox): 0,
        .releaseEditor(.readEditorDocument): 44,
        .releaseEditor(.closeEditorDocument): 0,
        .storageAction(.pinRelease): 371,
        .storageAction(.cancelPinning): 147,
        .storageAction(.askToUnpinRelease): 32,
        .storageAction(.askToMoveReleaseToCloud): 32,
        // Three runs gave 182 and one gave 199.
        .storageAction(.confirmUnpinRelease): 199,
        .storageAction(.confirmMoveReleaseToCloud): 212,
        .storageAction(.retryFailedPin): 417,
        .storageAction(.askWhereToMoveToThisMac): 0,
        .leaving(.closeAlbumPageWhilePinning): 0,
        .leaving(.closeAlbumPageWhileSavingTrack): 39,
        .leaving(.closeAlbumPageWhileSavingHeart): 0,
        .leaving(.closeAlbumPageWhileOpeningEditor): 0,
        .leaving(.leaveImportPaneWhileSavingKey): 213,
        .leaving(.leaveAutomationPaneWhileSaving): 210,
        .leaving(.switchMcpWhileRotatingToken): 26,
        .leaving(.closeSaveFormatWhileRenaming): 0,
        .leaving(.closeSaveFormatAsTheNameIsRefused): 0,
        // the Name row's value lays out as the library's name arrives (14),
        // and so does its button, which the name takes room beside (7)
        .leaving(.openSettingsPageWhileRenaming): 145,
        .leaving(.closeInviteCodeWhileCancelling): 0,
        .leaving(.leavePeoplePaneWhileInviting): 241,
        .leaving(.leavePeoplePaneWhileRenaming): 241,
        .leaving(.failARoleChangeAfterLeavingThePeoplePane): 0,
        // The closing screen lays out, then the welcome chooser that replaces
        // it. The closing screen and its container each answer seven of these
        // questions.
        .leaving(.failARoleChangeAsTheLibraryCloses): 258,
        .leaving(.answerPictureChangesInTurn): 9,
        .leaving(.refuseACutOffAfterLeavingThePeoplePane): 0,
        .leaving(.removeADeviceAfterLeavingThePeoplePane): 0,
        .leaving(.failADeviceRemovalAfterLeavingThePeoplePane): 0,
        .leaving(.failAPersonSaveAfterClosingTheEditor): 0,
        .leaving(.submitALibraryRename): 0,
        // The release list and its table are counted views of their own, so
        // that a new list runs neither the window nor its toolbar, and their
        // layouts add up to 36 questions to each Storage Manager case.
        .storageManager(.selectRelease): 164,
        .storageManager(.selectNextRelease): 75,
        .storageManager(.selectFile): 63,
        .storageManager(.selectNextFile): 47,
        .storageManager(.selectPreviousFile): 47,
        .storageManager(.arrowPastShownFiles): 47,
        .storageManager(.arrowAtLastFile): 0,
        .storageManager(.selectFileBeforeAnswer): 63,
        .storageManager(.selectReleaseWithStalledFiles): 105,
        .storageManager(.takeFileShare): 0,
        .storageManager(.cancelPin): 1,
        .storageManager(.cancelUpload): 1,
        .storageManager(.cancelFailedPin): 1,
        .storageManager(.cancelFailedMove): 1,
        .storageManager(.retryPin): 146,
        .storageManager(.extendSelectionByArrow): 14,
        .storageManager(.shiftClickRelease): 14,
        .storageManager(.commandClickRelease): 86,
        .storageManager(.typeInList): 0,
        .storageManager(.takeOutRelease): 75,
        .storageManager(.deselectReleases): 14,
        .storageManager(.selectAll): 14,
        .storageManager(.showInspector): 117,
        .storageManager(.hideInspector): 86,
        .storageManager(.pressOffToolbar): 0,
        .storageManager(.askToMoveToCloud): 98,
        .storageManager(.confirmMoveToCloud): 98,
        .storageManager(.closeRestoreSheetWhileRetrying): 1,
        .storageManager(.pinRelease): 1,
        .storageManager(.askToUnpin): 98,
        .storageManager(.confirmUnpin): 98,
        // Core's queue answers the press: the footer draws the upload queue's
        // hold in place of its rate, or its rate again, and turns its control.
        .storageManager(.pauseUploads): 30,
        .storageManager(.resumeUploads): 35,
        // The Details button's error box answers as it opens the alert.
        .storageManager(.showExportFailureDetails): 8,
        // The inspector lays out as the cancelled entry leaves it.
        .storageManager(.cancelFailedExport): 1,
        .storageManager(.refusePin): 0,
        .storageManager(.cancelMoveToCloud): 0,
        .storageManager(.refuseMoveToCloud): 0,
        .storageManager(.cancelTransitions): 0,
        .storageManager(.moveToThisMac): 0,
        .storageManager(.exportReleases): 0,
        .storageManager(.editSaveFormats): 0,
        // Named runs count 611 for the one row left on screen, and CI's runs
        // of the whole target count 660: there the list's table and the
        // hairlines each count 11 more, and the rows' cells count the same.
        .storageManager(.filterByText): 660,
        // Three repeats give 998 each time for the two rows left on screen.
        .storageManager(.showCloudReleases): 998,
        // Three repeats give 1894 each time for the four rows on screen.
        .storageManager(.sortBySize): 1894,
        // The rows stay, and the alert is a window of its own.
        .storageManager(.showCloudReleasesThatCannotBeRead): 0,
        .storageManager(.reportFailedListRead): 0,
        // The table takes the notice's place, and its four rows answer as
        // their cells are made.
        .storageManager(.retryFailedList): 1168,
        // The footer lays out the download queue's part.
        .storageManager(.startDownload): 48,
        // The two rows the step brings into view answer as their cells are made.
        .storageManager(.scrollList): 782,
        // The chip's native fill takes the upload's progress.
        .storageManager(.advanceUpload): 0,
        // The cells of the narrowed column and of the release column, which
        // takes its width, answer again.
        .storageManager(.fitColumn): 32,
        // The release column takes the hidden column's width.
        .storageManager(.hideColumn): 56,
        // The footer's native label takes the new rate.
        .storageManager(.showUploadRate): 0,
        // The footer draws the upload queue's hold in place of its rate.
        .storageManager(.holdUploads): 33,
        // The alert is a window of its own.
        .storageManager(.refusePause): 0,
        // Three repeats of the case give 478, 478 and 482.
        .welcomeCode(.acknowledgeEndedInvite): 482,
        // Three repeats of the case give this count each time.
        .welcomeCode(.cancelRestore): 427,
        // MacWelcomeLibraries and the sheet lay out before the unavailable
        // message, and the sheet's Enter code lays out with it.
        .welcomeCode(.openScanner): 272,
        // MacWelcomeLibraries lays out its logo and welcome actions when it
        // returns.
        .welcomeCode(.cancelScanner): 176,
        // The restore lays out, and then core's connecting step adds its
        // progress and Cancel. The running attempt is a view of its own,
        // which SwiftUI asks too.
        .welcomeCode(.scanRestoreCode): 75,
        // Eight repeats of the case give this count each time.
        .welcomeCode(.leaveS3Key): 108,
        // The Enter code sheet lays out in the scanner's place.
        .welcomeCode(.enterCodeFromScanner): 100,
        // The scanner closes, and no view of the window under it lays out.
        .welcomeCode(.returnToCodeField): 0,
        .cloudHomeSetup(.chooseProvider): 0,
        .cloudHomeSetup(.continueToProvider): 262,
        // The list's rows come back, and MacRadioRows counts each of them
        // beside the row's own views.
        .cloudHomeSetup(.leaveProviderScreen): 296,
        .cloudHomeSetup(.cancelSignIn): 296,
        .cloudHomeSetup(.closeProviderList): 0,
        // Three repeats of the case give this count each time.
        .cloudHomeSetup(.setUpS3): 311,
        .cloudHomeSetup(.finishSetup): 60,
        .cloudHomeSetup(.escapeRestoreCode): 0,
        .cloudHomeSetup(.finishSetupBeforeTheCode): 188,
        .cloudHomeSetup(.cancelSetup): 88,
        .cloudHomeSetup(.setUpAgain): 275,
        .cloudHomeSetup(.pressReturnInField): 311,
        .cloudHomeSetup(.pressSetUpOff): 0,
        .cloudHomeSetup(.signInAgain): 385,
        .cloudHomeSetup(.lookAgain): 305,
        .cloudHomeSetup(.setUpFolder): 365,
        .cloudHomeSetup(.closeOneProvider): 0,
        .cloudHomeSetup(.continueToFailedList): 313,
        .cloudHomeSetup(.chooseFolder): 6,
        .cloudHomeSetup(.openFolder): 339,
        .cloudHomeSetup(.openUnreadableFolder): 367,
        .cloudHomeSetup(.goUp): 289,
        .cloudHomeSetup(.leaveNameField): 35,
        .showLibraryFolderRefused: 0,
        .revealLibraryRefused: 0,
        .lateDelete(.refuseReleaseAfterClose): 59,
        .lateDelete(.refuseAlbumAfterClose): 59,
        .lateDelete(.finishReleaseOverAnotherAlbum): 328,
        // The case runs in a launch of its own (WelcomeNameStepTests).
        .startNewLibrary: 215,
        .typeCreatorName: 90,
        .clearStorageCache: 0,
        // The count includes the pop-up's menu panel, which lays out as it
        // opens and closes.
        .chooseStorageCacheLimit: 29,
        .toggleAskBeforeUnpinning: 2,
        .askToDeleteBeforeReset: 0,
        .cancelDeleteBeforeReset: 0,
        .confirmDeleteBeforeReset: 3,
        .retryStorageRead: 101,
        .restoreFromCode: 258,
        .readRestoreCodeWithoutKey: 397,
        .addS3Key: 309,
        .readInvite: 252,
        .joinLibrary: 306,
        .joinLeavingNoJoinUnderWay: 160,
        .readPairingCode: 377,
        .openSavedCodeRestore: 57,
        .restoreSavedCode: 205,
        .askToDeleteSavedCode: 0,
        .confirmDeleteSavedCode: 260,
        .cancelLibraryCreation: 314,
        .createWelcomeLibrary: 1433,
        .escapeLibraryCreation: 0,
        .escapeNewLibrarySheet: 0,
        .showAddLibraryMenu: 48,
        // The library window lays out the title bar and its search field together.
        .openWelcomeLibrary: 1254,
        .showWelcomeLibraryDetails: 233,
        .askToRemoveWelcomeLibrary: 1077,
        .stopWelcomeRemovalCount: 47,
        .cancelWelcomeRemoval: 0,
        // The row lays out its reported step before the refreshed list lays out.
        .removeWelcomeLibrary: 2059,
        .askToDeleteWelcomeLibrary: 1077,
        .deleteWelcomeLibrary: 1320,
        .askToRemoveUnopenableWelcomeLibrary: 0,
        // The row lays out both reported steps before the refreshed list lays
        // out.
        .removeUnopenableWelcomeLibrary: 2243,
        .openWelcomeCodeEntry: 682,
        // The field lays out the edited text and the formatted code.
        .typeWelcomeCode: 146,
        // AppKit can lay out the outgoing sheet as the chooser reloads.
        .cancelWelcomeCodeEntry: 345,
        // AppKit places the title-bar controls as the library window opens.
        .retryLockedWelcomeLibrary: 1253,
        .retryBusyWelcomeLibrary: 1253,
        .showWelcomeOpenFailureDetails: 12,
        .cancelSignInOnResetScreen: 74,
        // The welcome comes back with its library list in its first draw, and
        // lays out the whole first screen at once.
        .cancelSignInOnWelcome: 233,
        .cancelSignInOnUnfinishedReset: 80,
        .welcomeRecovery(.failCreation): 96,
        .welcomeRecovery(.retryRemoval): 233,
        .welcomeRecovery(.finishRemoval): 215,
        .welcomeRecovery(.reset): 719,
        .welcomeRecovery(.cancelReset): 128,
        .welcomeRecovery(.retryReset): 719,
        .welcomeRecovery(.signInAgain): 780,
        .welcomeRecovery(.finishReset): 719,
        .welcomeRecovery(.finishRestore): 180,
        .welcomeRecovery(.leaveRestore): 218,
        .welcomeRecovery(.openStoppedReset): 176,
        .welcomeRecovery(.closeStoppedReset): 128,
        // The bar is a native view that takes each count itself.
        .welcomeCode(.showRestoreCount): 0,
        .welcomeCode(.discardUnreadableInstallation): 323,
        .welcomeCode(.leaveEndedResumedJoin): 176,
        // AppKit places the title-bar controls as the library window opens.
        // The title bar also asks how narrow its search field can get (5
        // questions), because the field narrows where the window is short of
        // room. The library's heading counts its controls as a view of their
        // own (MacLibraryHeadingControls), which asks 15 of these questions.
        .signInAgainOnResetScreen: 780,
        .signInAgainOnWelcome: 774,
        .resumeNowPlaying: 0,
        .pauseNowPlaying: 0,
        .nextTrack: 0,
        .previousTrack: 0,
        .restartTrack: 0,
        .seekNowPlaying: 0,
        .changePlaybackVolume: 0,
        // The receiver's line takes the slider's place.
        .dragVolumeAsAReceiverTakesIt: 3,
        .mutePlayback: 0,
        .unmutePlayback: 0,
        .repeatContext: 0,
        .repeatTrack: 0,
        .repeatOff: 0,
        .goToNowPlaying: 0,
        // The menu's rows, their dividers and the panel's face.
        .openNowPlayingMenu: 49,
        .toggleRemainingTime: 0,
        .dropAlbumsOnQueueButton: 0,
        // The picker's words, and the popover's face, backdrop and shadow.
        .openPlayOn: 47,
        .pairAirPlayPinThenPassword: 193,
        .pairAirPlayRefusedPin: 154,
        .pairAirPlayRefusedPassword: 161,
        .undoAirPlayPin: 0,
        .redoAirPlayPin: 0,
        // The cover and play button take their intrinsic sizes on both
        // paths into the queue. The text takes the remaining width.
        .openQueuePane: 118,
        .closeQueuePane: 0,
        // The window returns to the layout it had before the pane opened.
        .closeSidePane: 0,
        // 6 of them go to the day reader around History's plays.
        .selectHistoryTab: 185,
        .selectPlaylistsTab: 120,
        // 8 of them go to the equatable wrapper of the page's header.
        .openPlaylist: 306,
        .backToPlaylists: 235,
        .openNewPlaylist: 148,
        // The list lays out the new playlist's row, which arrives before the
        // create returns and the pane opens the playlist's page.
        .createPlaylist: 291,
        .playPlaylist: 0,
        .shufflePlaylist: 29,
        // One of them goes to the equatable wrapper of the page's header.
        .savePlaylist: 4,
        .deletePlaylist: 278,
        .playPlaylistEntry: 0,
        // 40 of them go to the row menu that offers Remove from playlist.
        .removePlaylistEntry: 70,
        // Repeats count 247 or 279.
        .showImportSection: 279,
        .showLibrarySection: 443,
        // The person's menu and the Playlists pane, as it opens beside the
        // albums, answer them.
        .openPlaylistsFromPersonMenu: 347,
        .closeAddDeviceFromPersonMenu: 0,
        // The person's menu closes and the invite form's sheet opens.
        .openInviteFromPersonMenu: 446,
        // The person's menu closes and the list of providers' sheet opens.
        // MacRadioRows counts each provider's row beside the row's own views.
        .openCloudHomeSetupFromPersonMenu: 419,
        .askForCloudHomeFromPersonMenu: 140,
        .closeCloudHomeFirst: 0,
        .openSetupFromCloudHomeFirst: 320,
        // The main window shows only the person's menu: Settings opens in a
        // window of its own.
        .openSettingsFromPersonMenu: 49,
        .leaveSearchField: 0,
        // The window takes the display's size in one step
        // (`PointerOutsideWindow`), and each part of it lays out again.
        .zoomFromTitleBar: 138,
        .openActivityPanel: 366,
        .toggleQueueFromViewMenu: 82,
        .toggleQueueWithShortcut: 82,
        .openSettingsWithShortcut: 0,
        .openStorageManagerFromViewMenu: 0,
        .refuseRepeatModeFromPlaybackMenu: 0,
        .shuffleNothingFromPlaybackMenu: 0,
        .pauseBetweenSidesFromPlaybackMenu: 0,
        .restoreOnLaunchFromPlaybackMenu: 0,
        .syncNowFromFileMenu: 0,
        .copyLibraryIdFromFileMenu: 0,
        .openLibraryFolderFromFileMenu: 0,
        .reloadLibrariesOnActivation: 0,
        .openStorageManagerFromActivity: 0,
        .showPlaybackFailure: 0,
        .showPlaybackFailureOverPreview: 0,
        .dismissPlaybackFailure: 0,
        .pairAgain: 0,
        .pairAgainOnRefusingReceiver: 0,
        .dismissCastRefusal: 0,
        .startPreview: 20,
        .endPreview: 0,
        .endPreviewUnderAlert: 0,
        .dropFolderOnLibrary: 30,
        .dropFolderOnImport: 0,
        .changePlaybackPosition: 0,
        .fullWidthFromViewMenu: 66,
        // Repeats count 422 or 436.
        .artistsFromViewMenu: 436,
        .closeViewMenu: 0,
        .shuffleLibraryFromMenu: 14,
        // The insert line and the dragged copy are in two overlays of the
        // list, which answer them as the line shows and goes.
        .movePlaylistEntry: 24,
        .dropTracksOnPlaylist: 0,
        // The insert line answers most of them as it shows, moves and goes,
        // and the added rows the rest.
        .dropTracksIntoPlaylist: 57,
        .selectQueueTab: 55,
        .resumeFromQueueCard: 0,
        .pauseFromQueueCard: 0,
        .goToNowPlayingFromQueue: 0,
        .openQueueCardMenu: 49,
        .playQueuedEntry: 114,
        .playQueuedEntryByDoubleClick: 55,
        .removeQueuedEntry: 59,
        .removeHoveredQueueEntry: 0,
        .reorderQueuedEntry: 3,
        .dropTracksOnEmptyQueue: 168,
        .showUpcomingFailureDetails: 8,
        .retryUpcoming: 72,
        .clearUpNext: 2,
        .clearPlayingFrom: 0,
        .turnOnQueueShuffle: 0,
        .turnOffQueueShuffle: 0,
        // In the Library alone, 20 of the questions are the albums view's.
        .openAlbumDetail: 773,
        // Settings interaction totals.
        .addSettingsFilenameValue: 97,
        .addSettingsFolderValue: 94,
        .addSettingsSaveFormat: 1105,
        .askToDeleteSettingsSaveFormat: 45,
        .askToDisableSettingsCast: 0,
        .askToDisableSettingsDiscogs: 0,
        .changeAlbumDetail: 126,
        .changeSettingsAccent: 11,
        .changeSettingsCastFormat: 36,
        .changeSettingsDownloadLimit: 36,
        .changeSettingsLoudness: 0,
        // The Port row draws its draft field through MacPortField, a view
        // that counts its own layout questions.
        .changeSettingsMcpPort: 7,
        .changeSettingsSaveBitDepth: 236,
        .changeSettingsSaveBitrate: 236,
        .changeSettingsSaveCodec: 409,
        .changeSettingsSideCountdown: 36,
        .changeSettingsSubsonicName: 0,
        .leaveSettingsSubsonicName: 0,
        .changeSettingsSubsonicNetwork: 43,
        // The pane lays out again when the status answer marks the password
        // saved.
        .changeSettingsSubsonicPassword: 8,
        .changeSettingsSubsonicPort: 0,
        .leaveSettingsSubsonicPort: 0,
        .pauseInSettingsSubsonicPort: 0,
        .changeSettingsTheme: 36,
        // The library's window asks 11 beside the pane's 36.
        .changeSettingsThemeBesideTheLibrary: 47,
        .changeSettingsTone: 29,
        .changeSettingsUploadLimit: 36,
        // The form lays out again as the check returns, after the saved
        // status arrived.
        .checkSettingsDiscogsKey: 99,
        // In the active app, SwiftUI lays the closing sheet's views out once
        // more as the sheet detaches, and no view runs its body.
        .closeSettingsSaveFormat: 112,
        // The receiver row lays out when playback stops. The form lays out
        // again when the preference update removes the two Cast sections.
        // 12 of them go to the line under the receiver's name, a view of its
        // own.
        .confirmDisableSettingsCast: 59,
        .confirmDisableSettingsDiscogs: 130,
        .copySettingsSubsonicAddress: 0,
        .openSettingsInfoTip: 93,
        .openSettingsInfoTipLink: 0,
        .openSettingsServerFailureDetails: 8,
        .copySettingsMcpToken: 17,
        .openSettingsSubsonicNetworkMenu: 49,
        .leaveSettingsSubsonicEmptiedPassword: 0,
        .checkSettingsForUpdates: 0,
        .chooseSettingsPaneByArrowKey: 145,
        .clearSettingsFilename: 32,
        .deleteSettingsFilenameValue: 97,
        .forwardDeleteSettingsFilenameValue: 97,
        .deleteSettingsSaveFormat: 137,
        .disableSettingsCast: 2,
        // 12 of them go to the line under the receiver's name, a view of its
        // own.
        .disconnectSettingsReceiver: 86,
        .enableSettingsCast: 38,
        .openAboutSettings: 44,
        .openAppearanceSettings: 208,
        // The port field is a counted MacPortField, which SwiftUI asks 32
        // questions as it lays out the pane.
        .openAutomationSettings: 171,
        .openImportSettings: 317,
        // MacRadioRows counts each loudness choice's row beside the row's own
        // views.
        .openPlaybackSettings: 202,
        // The rows are the one format and its Add button, the file and folder
        // name fields, each with its preview, and the three extras.
        .openSaveAsSettings: 194,
        .openSettingsSaveFormat: 978,
        .openSubsonicSettings: 132,
        .openTransfersSettings: 118,
        // 30 of them go to the line and the spinner of the receiver's row,
        // views of their own so that the connection's end draws nothing.
        .playOnSettingsReceiver: 102,
        .refuseAlbumDetail: 84,
        .refuseSettingsMcp: 52,
        .refuseSettingsTokenCopy: 0,
        .retryMcpStatusRead: 0,
        .rejectSettingsDiscogsKey: 44,
        .renameSettingsSaveFormat: 953,
        .refuseSettingsSaveFormatName: 1277,
        // The form lays out again as the save returns, after the saved
        // status arrived.
        .saveSettingsDiscogsKey: 99,
        .showSettingsReceiverDetails: 106,
        .toggleSettingsCoverFile: 53,
        .toggleSettingsDiscogs: 2,
        .toggleSettingsDownloads: 13,
        .toggleSettingsEmbedCover: 59,
        .toggleSettingsIdentify: 2,
        .toggleSettingsLoudnessTags: 53,
        .toggleSettingsMcp: 2,
        .toggleSettingsMcpWhileSaving: 2,
        .toggleSettingsMusicBrainz: 2,
        .toggleSettingsRestorePlayback: 2,
        .toggleSettingsSidePause: 2,
        .toggleSettingsSubsonic: 65,
        .toggleSettingsUploads: 13,
        .typeSettingsFilename: 132,
        .typeSettingsFolderName: 132,
        // Fresh launches count from 1621 to 2305.
        .closeAlbumDetailByButton: 80,
        .closeMenuOverClosingDetail: 0,
        .closeAlbumDetailByCard: 64,
        .switchAlbumDetailInRow: 301,
        .switchAlbumDetailToAnotherRow: 409,
        // Narrowing lays the open detail's track rows out at the new width.
        .resizeWindowOverAlbumDetail: 206,
        .scrollPastAlbumDetail: 0,
        .showArtists: 503,
        .showComposers: 233,
        // The grid's heading counts its controls as a view of their own
        // (MacLibraryHeadingControls).
        .showAlbums: 371,
        .showAlbumsAfterArtistScroll: 395,
        .returnToArtistsFromAlbums: 1646,
        .returnToArtistsFromComposers: 1416,
        .showComposersAfterArtistScroll: 1007,
        .showEmptyComposers: 173,
        .showUnreadableComposers: 439,
        // The empty library draws the shared placeholder, whose stacks ask
        // more layout questions than the one column it replaced.
        .showEmptyAlbums: 926,
        .showUnreadableAlbums: 1331,
        .reverseAlbumSort: 64,
        .addAlbumSortCriterion: 313,
        .changeAlbumSortField: 294,
        .removeAlbumSortCriterion: 208,
        // The rows are identified by their artists, so a new order builds the
        // rows of the artists it brings, and each asks for its own layout.
        .reverseArtistSort: 130,
        .changeArtistSortField: 351,
        .reverseComposerSort: 60,
        .readComposerSortOverArtists: 0,
        // A scrolled grid's heading is collapsed, so more artist headings
        // and cards are on screen than at the top, and the click asks 113.
        .groupAlbumsByArtist: 113,
        .ungroupAlbums: 80,
        // The albums view, a child view whose layout counts on its own, asks 4.
        .scrollAlbumGrid: 28,
        .scrollAlbumGridToUnreadRows: 12,
        .scrollAlbumGridFarAsSidePaneOpens: 12,
        .retryFailedAlbums: 234,
        // 8 of the questions are the albums view's.
        .scrollGroupedAlbumGrid: 59,
        // 4 of the questions place the strip that covers the gap above a
        // person page's section headings.
        .openArtistFromGridHeading: 1399,
        // As for a grid heading.
        .openArtistFromPinnedStrip: 1399,
        .clickDetailOverPinnedStrip: 0,
        // In the Library alone, a pick changes only the tints of AppKit's
        // cards, which asks SwiftUI no layout question.
        .pickAlbumCard: 0,
        .unpickAlbumCard: 0,
        .pickAlbumCardRange: 0,
        .playAlbumFromCardMenu: 239,
        .openCardOptionsMenu: 49,
        .revealMovedAlbum: 112,
        .albumsArriveAtTheTop: 0,
        // The window's views answer for each of the two widths, and once more
        // as the scroll brings the late card in.
        .scrollDuringColumnChange: 60,
        .resizeGridColumns: 24,
        .resizeGridHeight: 42,
        // The opening detail's track rows ask most of them.
        .scrollEndsReveal: 311,
        .revealTrack: 299,
        .groupedAlbumLeaves: 0,
        // The add badge's overlay asks the queue button for its alignment
        // guides as the window lays out once.
        .addAlbumToQueueFromCardMenu: 32,
        .addAlbumNextFromCardMenu: 32,
        // AppKit can lay out the controls again as the sheet takes focus.
        .askToDeleteAlbumFromCardMenu: 32,
        .deleteAlbum: 80,
        .deleteOpenAlbum: 0,
        .failDeleteAlbum: 0,
        .pressDisabledImportDestination: 0,
        // a ceiling: the highest of the runs, whose counts differ
        .addAlbumToQueue: 3236,
        // a ceiling: the highest of the runs, whose counts differ
        .addPickedToPlaylist: 2390,
        // a ceiling: the highest of the runs, whose counts differ
        .addPickedToQueue: 2968,
        .addTrackToPlaylist: 2519,
        // a ceiling: the highest of the runs, whose counts differ
        .addTrackToQueue: 2870,
        .clearAlbumRating: 2444,
        .clearTrackRating: 2313,
        // a ceiling: the highest of the runs, whose counts differ
        .deleteAlbumFromPage: 6291,
        .deleteRelease: 5786,
        .heartAlbum: 2757,
        .heartListedTrack: 59,
        .heartTrack: 2610,
        // the release picker marks the playing release with a speaker, and
        // the now playing bar shows the album's cover; a ceiling, as the main
        // window's outer views ask 26 more in some runs than in others, over
        // the same number of layout turns
        .playAlbum: 1127,
        // a ceiling: the highest of the runs, whose counts differ
        .playAlbumNext: 3272,
        // the release picker marks the playing release with a speaker; a
        // ceiling, as some runs split the play's steps over two turns more
        .playFromTrack: 1035,
        // a ceiling: the highest of the runs, whose counts differ
        .playPickedNext: 2968,
        // a ceiling: the highest of the runs, whose counts differ
        .playPickedTracks: 3832,
        // a ceiling: the highest of the runs, whose counts differ
        .playTrackFromMenu: 3130,
        .playTrackNext: 2886,
        // a ceiling: the highest of the runs, whose counts differ
        .rateAlbum: 2482,
        // a ceiling: the highest of the runs, whose counts differ
        .rateTrack: 2460,
        // a ceiling: the highest of the runs, whose counts differ
        .setPrimaryRelease: 2682,
        // a ceiling: the highest of the runs, whose counts differ
        .shuffleAlbum: 3300,
        // a ceiling: the highest of the runs, whose counts differ
        .unheartAlbum: 2699,
        // a ceiling: the highest of the runs, whose counts differ
        .unheartTrack: 2470,
        .browseImages: 336,
        .openRenameLibrary: 111,
        // the Name row's new value (8) and its button, which the value takes
        // room beside (7)
        .renameLibrary: 15,
        .cancelLibraryRename: 0,
        // The other library's shell lays out in place of the loading screen.
        // The loading screen and its container each answer seven of these
        // questions. The title bar asks how narrow its search field can get
        // (5 questions), because the field narrows where the window is short
        // of room. The library's heading counts its controls as a view of
        // their own (MacLibraryHeadingControls), which asks 15 of these
        // questions.
        .openALibraryUnderRenameLibrary: 720,
        .cancelPlaylistEdit: 0,
        // The window lays out its persistent stack as it switches to
        // MacWelcomeLibraries and resizes to fit it. The stack includes the
        // host of the app's cut-off question, an alert of its own that asks
        // nine of these questions. The closing screen and its container each
        // answer seven.
        .closeLibrary: 234,
        // The new window lays out the loading screen once.
        .reopenClosedMainWindow: 68,
        // The other library's shell lays out in place of the first one's,
        // with its one album. The library's heading counts its controls as a
        // view of their own (MacLibraryHeadingControls), which asks 30 of
        // these questions.
        .switchToListedLibrary: 910,
        // MacRadioRows counts each provider's row beside the row's own views.
        .openCloudHomeSetup: 373,
        .chooseAlbumRatingSystem: 33,
        .chooseTrackRatingSystem: 33,
        // Repeats count from 404 to 456.
        .cancelNewPlaylist: 456,
        .openAlbumPageMenu: 69,
        .passOverTrackRow: 0,
        .restOnTrackRow: 0,
        .pauseFromTrackLead: 0,
        .resumeFromTrackLead: 0,
        .shortenTrackList: 112,
        .resizeAlbumPage: 1241,
        .scrollAlbumPage: 1440,
        .flashTrackRow: 0,
        .hoverLinkedName: 0,
        // the picked release lists four tracks
        .chooseRelease: 170,
        .chooseReleaseThatFails: 53,
        .retryAlbumPageRead: 182,
        .albumPageReadAgain: 182,
        .clearPickedTracks: 0,
        .closeDetails: 116,
        .exportRelease: 78,
        // The case counts in the active app, inside a key focus scope.
        // Repeats give the same count.
        .manageStorage: 409,
        // The sheet's fields lay out once as it opens.
        .newPlaylistWithTrack: 466,
        .showPlaylistReadFailure: 68,
        // The highest count of repeated runs.
        .openArtistFromAlbum: 1598,
        // Four runs count from 2052 to 2228, as some runs split the steps
        // over more turns.
        .openArtistFromDetails: 2228,
        .openDetails: 328,
        // The popover closes, and the work's page lays out once for its
        // head, once for its other reads and once for the Back button's
        // title, which the fake core answers in frames of their own. The
        // grid's open album detail under the page, whose track column is an
        // AppKit view, lays out its head, artists and panel once in the
        // count (21 questions). Repeats give the same count.
        .openFromTrackCredits: 776,
        // As for Credits, with the sheet in place of the popover.
        .openWorkFromDetails: 973,
        .pickTrack: 0,
        .pickTrackRange: 0,
        .saveAlbumAs: 78,
        .saveTrackAs: 55,
        // The menu's panel answers the questions, and the alert adds none.
        .refuseTrackSaveName: 39,
        .refuseTrackSave: 39,
        .changeSavePanelFormat: 0,
        // a ceiling: some runs draw the popover's credits a second time
        .showTrackCredits: 213,
        // Repeats count up to 520; the window's own part varies by 12.
        .openHistory: 520,
        .showHistoryOfPerson: 211,
        // The two day headings' words change, so SwiftUI measures them again.
        .changeDayInHistory: 10,
        .openAlbumFromHistoryByDoubleClick: 0,
        .openAlbumFromHistoryMenu: 65,
        .playFromHistoryMenu: 256,
        .playPickedFromHistoryMenu: 39,
        .retryFailedHistory: 248,
        .chooseHistoryPersonWhileReading: 29,
        .showSecondChosenHistory: 74,
        // The add badge's count shows on the queue button: the window lays
        // out its title bar once, and the button and its hover style each
        // answer one alignment question, and the menu's panel asks 65 more.
        // Repeats count 85, and CI's runs on main counted the window's part
        // up to 2 more.
        .playNextFromHistoryMenu: 87,
        // As for Play next: repeats count 85, and CI's runs on main counted
        // the window's part up to 2 more.
        .addToQueueFromHistoryMenu: 87,
        .scrollMenuToHighlight: 21,
        // 4 of the questions place the strip that covers the gap above a
        // person page's section headings.
        .pickArtistInList: 480,
        // The window lays out again as each read of the page answers. 4 of the questions place the strip that covers the
        // gap above the page's section headings.
        .pickComposerInList: 184,
        // Back adds a fresh MacContentUnavailable for the Artists title
        // inside MacLibraryArtistsDetail's full-size frame. SwiftUI asks the title
        // 7 questions, one more than the pane's 6. With 4 each for the page
        // and its background that makes 21 in one turn. CI counted 20–21
        // in one turn, and three repeats counted 21 with no work on the rows.
        .goBackToArtistList: 21,
        .openSeeAll: 999,
        // 4 of the questions place the strip that covers the gap above a
        // person page's section headings.
        .goBackFromSeeAll: 437,
        .goBackFromPersonPage: 219,
        // The albums view, a child view whose layout counts on its own, asks 36.
        .openAlbumFromPersonPage: 453,
        // The retried cover's picture view draws, which asks SwiftUI nothing.
        .retryTileCover: 0,
        // The rows that scroll into view lay out.
        .scrollPeopleList: 124,
        // The list's rows lay out as they take the failure's place.
        .retryFailedArtists: 93,
        // The page's twelve tiles lay out at their new width.
        .resizePersonPage: 400,
        // The twelve tiles lay out in one column fewer and read their covers.
        .resizePersonPageAcrossColumns: 761,
        // The sheet lays out as it attaches and as the person's head and
        // texts answer. Save's own view asks 9 of the questions.
        .editPerson: 400,
        .cancelPersonEdit: 0,
        .addOtherName: 39,
        .savePerson: 0,
        // The sheet lays out whole in each of its turns, as it attaches
        // and as the kept pictures and the sources answer. The sources'
        // answer adds a source's section and the line with a spinner for the
        // source still asked, which take a turn of their own. Each layout asks
        // the header's two buttons about 27 size questions as the stacks
        // around them measure their flexibility, and each button asks its
        // face for its alignment guides. MacPictureViewer is a view around the
        // picked picture, which the stacks measure too.
        .browsePersonSources: 551,
        // The tile's ring moves and the viewer shows the picked picture with
        // its actions, whose buttons answer most of the questions.
        .pickKeptPicture: 166,
        .pickSourcePicture: 105,
        // The search field and the sheet's two buttons answer most of the
        // questions, in the three turns in which the sheet attaches and the
        // catalog's artists answer.
        .openLinkCatalogSheet: 857,
        // 8 of the questions are the preview reader's stack around the
        // finder.
        .openMergeSheet: 287,
        // The found list shrinks to the one person the text finds, so the
        // sheet lays out again, inside the preview reader's stack.
        .findMergePerson: 111,
        // The found people's list takes the failure's place and lays out,
        // inside the preview reader's stack.
        .retryMergeFind: 95,
        // The pick changes no view's size or place.
        .pickMergePerson: 0,
        // MacRadioRows counts each of the two names' rows beside the row's
        // own views.
        .previewMerge: 214,
        .mergePerson: 0,
        .pickKeptName: 0,
        .cancelMergeQuestion: 0,
        .openWorkFromComposerPage: 641,
        .openPartFromComposerPage: 641,
        .openPartFromWorkPage: 194,
        // The window lays out in seven turns as the grid replaces the work's
        // page, scrolls to the album and opens its detail, and the main
        // window's root answers about 11 questions in each.
        .openReleaseFromWorkPage: 705,
        // 36 of the questions are the albums view's. The window lays out in
        // seven turns, as for a release on the work's page. The eight track
        // rows lay out in hosting views of their own, and their views
        // (MacTrackLead, MacTrackRow, TrackRowView, Stars and ShadowedFace)
        // ask 227 of the questions. Repeats give the same count.
        .openAlbumFromRecording: 736,
        .showRecordingCredits: 342,
        // The window lays out in seven turns as the composer's page replaces
        // the work's page and its head, links, sections and covers answer.
        // 4 of the questions place the strip that covers the gap above the
        // composer page's section headings.
        .backFromWorkPage: 812,
    ]
}
