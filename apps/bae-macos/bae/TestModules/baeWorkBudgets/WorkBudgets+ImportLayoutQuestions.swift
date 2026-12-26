extension WorkBudgets {
    /// The totals of `layoutQuestionTotals` for the interactions of Import's
    /// screens and its settings.
    static let importLayoutQuestionTotals: [Interaction: Int] = [
        .importSettings(.changeDestination): 31,
        .importSettings(.disableAutomatic): 2,
        .importSettings(.enableAutomatic): 2,
        .pressDisabledImportDestination: 0,
        .importList(.openImportsPopover): 54,
        .importList(.cancelImports): 0,
        .importList(.openIdentifyingPopover): 68,
        .importList(.goToIdentifying): 677,
        .importList(.cancelIdentification): 0,
        .importList(.openScansPopover): 27,
        .importList(.openMenu): 88,
        .importList(.openRowMenuFromItsCell): 0,
        .importList(.chooseFoundFilter): 191,
        // CI's runs of the whole class count up to 7 more than named runs.
        .importList(.open): 426,
        .importList(.showImported): 397,
        .importList(.showSkipped): 397,
        // The case counts in the inactive app, whose window can lay out once
        // more. Repeats count 369 or 389.
        .importList(.showFound): 389,
        .importList(.changeOrder): 217,
        // Repeats count 308 or 316.
        .importList(.search): 316,
        // A header click lays out the pressed button and the rows returned by the fold.
        .importList(.fold(.collapseGroup)): 176,
        .importList(.fold(.expandGroup)): 248,
        .importList(.fold(.collapseAllGroups)): 152,
        .importList(.fold(.expandAllGroups)): 214,
        .importList(.refreshFolder): 24,
        .importList(.removeFolder): 8,
        .importList(.revealWatchedFolder): 0,
        .importList(.showListFailureDetails): 8,
        // The sidebar takes the failure's place and lays out from nothing. The
        // three views of its menu button (CandidateListMenuButton, MacButton
        // and MacMenuOpener) ask 18 of these questions.
        .importList(.retryFailedList): 126,
        .importList(.selectAll): 116,
        // Repeats count 172 or 180.
        .importList(.selectRow): 180,
        .importList(.selectNextRow): 69,
        // Up from the bulk pane lays out the pane for nothing selected, which
        // asks 4.
        .importList(.selectPreviousRow): 4,
        .importList(.commandClickRow): 80,
        // Extending a range lays out the table's keyboard selection and the bulk pane.
        .importList(.shiftClickRow): 80,
        .importList(.shiftArrowRow): 80,
        // Repeats count 1332 or 1340: in some runs the window lays out its
        // root once more in the same turns (MacImportWindow and
        // MainWindowChrome asked 14 times instead of 13, 4 questions each).
        .importList(.skipSelection): 1340,
        // Runs of each gave 1312 or 1320.
        .importList(.identifySelection): 1320,
        // The bulk pane lays out the new rows' actions, which arrive before
        // the action returns, and again as the progress line goes when it
        // does.
        .importList(.importSelection): 190,
        .importList(.separateRow): 207,
        .importList(.revealBrokenRow): 0,
        // The list scrolls to the folder among the Skipped rows.
        .importList(.followSkippedLink): 35,
        .importList(.revealImportedRow): 0,
        // The Library replaces Import. Its heading counts its controls as a
        // view of their own (MacLibraryHeadingControls), which asks 10 of
        // these questions.
        .importList(.showRowInLibrary): 280,
        // The Library replaces Import. Its heading counts its controls as a
        // view of their own (MacLibraryHeadingControls), which asks 15 of
        // these questions.
        .importList(.leaveImportWhileCombining): 273,
        .importList(.chooseImportFolder): 0,
        .importList(.failFolderPicker): 0,
        .importList(.pressFilterRow): 0,
        .importList(.clearFilter): 115,
        .importList(.openImportedAlbum): 0,
        .importList(.typeUnmatchedLetters): 0,
        // The list scrolls to the release named, far below the rows in view.
        .importList(.typeReleaseName): 60,
        .importList(.clickMovedRow): 0,
        .importList(.shiftClickFromRowScrolledAway): 16,
        .importList(.revealCandidate): 115,
        .importList(.askToClearRowMetadata): 0,
        // The alert closes, and the pane of the row lays out from nothing.
        .importList(.clearRowMetadata): 562,
        .importList(.revealRow): 0,
        .importList(.revealSelectionAgain): 0,
        // The pane of the row lays out from nothing.
        .importList(.skipTwoRows): 562,
        // The menus lay out, and then the Library replaces Import.
        .importList(.leaveImportWhileRevealingAndImporting): 312,
        .importPane(.openFolder): 562,
        .importPane(.deselectFolder): 4,
        .importPane(.openFolderUnderLightbox): 630,
        .importPane(.openImportedFolder): 818,
        .importPane(.openImportingFolder): 34,
        .importPane(.moveImportedReleaseToAlbum): 0,
        .importPane(.viewImportedAlbum): 0,
        .importPane(.retryImportedRelease): 806,
        .importPane(.askToClearSelectionMetadata): 0,
        .importPane(.clearSelectionMetadata): 73,
        .importPane(.openSourceFolders): 29,
        .importPane(.revealSourceFolder): 0,
        .importPane(.separateShownRelease): 86,
        .importList(.skipRowOverRefusedTitle): 0,
        .importPane(.dropCover): 0,
        .importPane(.refuseCoverAfterLeaving): 0,
        .importPane(.returnToAFolder): 785,
        .importPane(.showTheSecondFolder): 785,
        .importPane(.leaveForAFolderBeingRead): 0,
        .importPane(.readTheSelectedFolder): 0,
        // The new folder's pane lays out the previous results from nothing.
        .importPane(.leaveFindOnlineForAFolderBeingRead): 776,
        .importPane(.pressPreviousFoldersMatch): 0,
        .importPane(.showTheSecondFoldersResults): 153,
        .importPane(.returnToFindOnlineFromADraft): 134,
        .importPane(.pressPreviousFoldersControls): 0,
        .importPane(.showTheFolderAfterACombinedOne): 785,
        .importPane(.leaveAnImportedFolderForOneBeingRead): 0,
        .importPane(.showTheFolderAfterAnImportedOne): 785,
        .importPane(.revealFolders): 0,
        .importPane(.playFolderFile): 0,
        .importPane(.stopFolderFile): 0,
        .importPane(.openFolderDocument): 44,
        // The lightbox, its caption and its spinner lay out, and the stage
        // lays out again in a later turn, as its picture takes the spinner's
        // place.
        .importPane(.openFolderPicture): 28,
        .importPane(.previewEdge): 0,
        .importPane(.doubleClickARowsFile): 0,
        .identifierBand(.leaveOutBarcode): 0,
        .identifierBand(.listCatalogNumbers): 276,
        .identifierBand(.chooseCatalogNumber): 0,
        .identifierBand(.listIsrcs): 32,
        .identifierBand(.retryLookups): 0,
        .identifierBand(.leaveUnchangedTitle): 0,
        .identifierBand(.leaveChangedTitle): 0,
        .identifierBand(.leaveClearedTitle): 0,
        .identifierBand(.takeIsrcAnswer): 173,
        .searchForm(.setAlbumByScreenReader): 0,
        .searchForm(.completeTypedText): 0,
        .searchForm(.pressSearchWithNothing): 0,
        .searchForm(.openBarcodeSearch): 83,
        .searchForm(.returnWithNothing): 0,
        .searchForm(.searchManually): 231,
        .searchForm(.tabToAlbum): 0,
        .importPane(.identifyAutomatically): 300,
        .importPane(.searchCatalog): 1288,
        // In two of three runs SwiftUI lays out the window's root once more, 8
        // questions.
        .importPane(.pickPressing): 1241,
        // The row takes the refusal's line and its Retry.
        .importPane(.refusePickPressing): 111,
        .importPane(.editAlbumTitle): 25,
        .importPane(.removeTwoAlbumArtists): 300,
        .importPane(.pickTrackArtistWhileTitleStored): 241,
        .importPane(.importDuringRefusedCreditRemoval): 0,
        // As the picker closes, the window becomes key again and the sheet
        // ends, and SwiftUI updates the window for the two.
        .importPane(.changeCover): 608,
        // The sheet opens and lays out its gallery from nothing, then again
        // as the pictures and the lookup answer.
        .importPane(.openCoverPicker): 429,
        .importPane(.arrowsDuringCoverSave): 0,
        .importPane(.startImport): 100,
        // The Library replaces Import. Its heading counts its controls as a
        // view of their own (MacLibraryHeadingControls), which asks 15 of
        // these questions.
        .importPane(.leaveImportWhileStarting): 273,
        .importPane(.leaveImportWhileSavingRelease): 273,
        // The Details button's error box answers as it opens the alert.
        .importPane(.openDraftFailureDetails): 8,
        .importPane(.openFindOnlineFailureDetails): 8,
        .importPane(.importOverTypedTitle): 34,
        .importPane(.importOverPendingWrite): 34,
        .importPane(.importOverPendingReset): 34,
        .importPane(.importOverPendingPick): 34,
        .importPane(.pickOverPendingReset): 0,
        .importPane(.refuseImportOverPendingWrite): 0,
        .importPane(.refuseImportOverPendingCommand): 111,
        .importPane(.refuseImportOverPendingReset): 111,
        .importPane(.refuseUnlinkOverPendingPick): 0,
        .importPane(.importAfterLaterTitle): 34,
        .importPane(.importAfterUnsentTitle): 34,
        .importPane(.importAfterLaterCommand): 34,
        .importPane(.refuseImportOverLaterTitle): 0,
        .importPane(.refuseImportOverLaterUnlink): 111,
        .importPane(.refuseImportOverLaterSheet): 0,
        // Each of the two rows gains its import's line.
        .importPane(.importSelectionAfterLaterChange): 66,
        .importPane(.writeTitleAfterClearMetadata): 34,
        .importPane(.writeUnlinkAfterTitle): 34,
        .importPane(.importOverPendingListAction): 34,
        .importPane(.refuseImportOverPendingListAction): 0,
        .importPane(.writeTitleAfterListAction): 34,
        // The selection's pane becomes the folder's pane, all of it new.
        .importPane(.refuseSelectionImportOverPendingUnlink): 914,
        .importPane(.refuseListCommandOverTypedTitle): 0,
        .importPane(.writeTitleRetypedDuringListAction): 0,
        .importPane(.refuseImportOverStoppedListCommand): 0,
        // The selection's pane becomes the folder's pane, all of it new.
        .importPane(.refuseImportOverStoppedSelectionCommand): 907,
        .importPane(.refuseSelectionImportOverTwoUnlinks): 0,
        .importPane(.cancelSelectionSkipOverUnlink): 0,
        .importPane(.importOverJustConfirmedListAction): 34,
        .importPane(.combineAfterPendingUnlink): 0,
        .importPane(.pressCombineAgain): 0,
        .importPane(.cancelCombine): 0,
        .importPane(.separateAfterPendingUnlink): 0,
        .importPane(.separateAfterFolderLeft): 0,
        .importPane(.skipOverOtherFoldersWrite): 0,
        .importPane(.skipAfterLaterRefusedTitle): 0,
        .importPane(.retryCatalogSearch): 0,
        // The row gains the step's line, and the rows below it move.
        .importPane(.showPickStep): 105,
        .importPane(.revealFolder): 0,
        // Find online closes, and the draft's editor lays out from nothing.
        .importPane(.cancelIdentification): 549,
        .importPane(.refuseCancelIdentification): 0,
        // Find online closes, and the draft's editor lays out from nothing.
        .importPane(.keepOwnDraft): 549,
        .importPane(.refuseKeepOwnDraft): 0,
        // Find online closes, and the draft's editor lays out from nothing.
        .importPane(.linkSharedAlbum): 549,
        .importPane(.changeAudioOverPendingAnswer): 0,
        .importPane(.pickOverPendingRetry): 0,
        .importPane(.pressPreviousFoldersSearch): 0,
        // Find online's search form lays out from nothing.
        .importPane(.openFindOnlineSearch): 165,
        .importPane(.writeTitleAfterReturningToFolder): 0,
        .importPane(.answerTitleOfLeftFolder): 0,
        .importPane(.writeClearAfterDroppedCover): 0,
        .importPane(.writeListClearAfterDroppedCover): 0,
        .importPane(.refuseClearOverDroppedCover): 0,
        .importPane(.writeDroppedCoverAfterClear): 0,
        .importPane(.writeDroppedCoverAfterListClear): 0,
        // The sheet's spinner lays out once more before the sheet closes.
        .importPane(.writePickedCoverAfterClear): 13,
        .importPane(.writeCoverAfterRefusedClear): 0,
        .importPane(.pickOverCancelledPick): 0,
        .importPane(.pickOverCancelledPicks): 0,
        .importPane(.importOverCancelledPick): 34,
        .importPane(.sendPickAfterRefusedPick): 0,
        .importPane(.writeSheetPlaceAfterTitle): 0,
        .importPane(.importOverTitleOfReturnedFolder): 52,
        .importPane(.writeTitleTypedWhileRowImportWaits): 0,
        .importPane(.cancelSelectionClearBeforePaneClear): 32,
        // The selection's pane becomes the folder's pane, all of it new.
        .importPane(.refuseImportOverStoppedSelectionTitle): 873,
        .importPane(.refuseImportOverTypedTitle): 0,
        .importPane(.importTwiceOverTypedTitle): 34,
        // The Library replaces Import. Its heading counts its controls as a
        // view of their own (MacLibraryHeadingControls), which asks 15 of
        // these questions.
        .importPane(.leaveImportWhileTitleStored): 273,
        .importPane(.importOverTypedLabel): 0,
        .importPane(.removeLabelWithRefusedText): 44,
        .importPane(.removeLabelDuringAPause): 44,
        .importPane(.removeRefusedLabel): 0,
        .importPane(.typeDuringRefusedRemoval): 43,
        .importPane(.removeDuringRefusedRemoval): 0,
        .importPane(.importDuringRemovals): 98,
        .importPane(.importDuringRefusedRemoval): 0,
        .importPane(.addLabelTwice): 149,
        .importPane(.addLabelsOverAnotherRemoval): 172,
        .importPane(.addLabelOverAnotherWrite): 265,
        .importPane(.importOverTextOfARemovedLabel): 228,
        .importPane(.removeTheTypedLabel): 73,
        .importPane(.removeTheTypedTrack): 6,
        .importPane(.changeTheAudioUnderATypedTitle): 96,
        .importPane(.removeRunAboveATypedTitle): 18,
        .importPane(.removeLabelAboveATypedOne): 44,
        .importPane(.importAfterRemovingATypedLabel): 44,
        .importList(.showAllFound): 457,
        .importList(.showNeedsYouFound): 332,
        .importList(.showIdentifiedFound): 178,
        .importList(.showUnmatchedFound): 178,
        .importList(.showNotLookedUpFound): 178,
        .importBulk(.pressRow): 0,
        .importBulk(.pressRowThatIsOff): 0,
        // The menu's panel answers as it opens: its face, content and shadow.
        .importBulk(.openDestinationMenu): 29,
        .importBulk(.pickDestination): 0,
        .importBulk(.pressWhileRunning): 0,
        // The progress line leaves, so the card moves and its rows lay out
        // again.
        .importBulk(.cancel): 198,
    ]
}
