extension WorkBudgets {
    /// The totals of `layoutQuestionTotals` for the interactions of Import's
    /// screens and its settings.
    static let importLayoutQuestionTotals: [Interaction: Int] = [
        .importSettings(.changeDestination): 31,
        .importSettings(.disableAutomatic): 2,
        .importSettings(.enableAutomatic): 2,
        .importPane(.pressDisabledImportDestination): 0,
        .importList(.openImportsPopover): 54,
        .importList(.cancelImports): 0,
        .importList(.openIdentifyingPopover): 68,
        .importList(.goToIdentifying): 677,
        .importList(.cancelIdentification): 0,
        .importList(.openScansPopover): 27,
        .importList(.openMenu): 59,
        .importList(.openRowMenuFromItsCell): 0,
        .importList(.chooseFoundFilter): 51,
        .importList(.open): 209,
        .importList(.showImported): 121,
        .importList(.showSkipped): 121,
        .importList(.showFound): 117,
        .importList(.changeOrder): 115,
        .importList(.search): 132,
        // A header click lays out the pressed button and the rows returned by the fold.
        .importList(.fold(.collapseGroup)): 41,
        .importList(.fold(.expandGroup)): 113,
        .importList(.fold(.collapseAllGroups)): 41,
        .importList(.fold(.expandAllGroups)): 113,
        .importList(.refreshFolder): 0,
        .importList(.removeFolder): 0,
        .importList(.revealWatchedFolder): 0,
        .importList(.showListFailureDetails): 8,
        // The sidebar takes the failure's place and lays out from nothing. The
        // three views of its menu button (CandidateListMenuButton, MacButton
        // and MacMenuOpener) ask 18 of these questions.
        .importList(.retryFailedList): 126,
        .importList(.selectAll): 16,
        .importList(.selectRow): 62,
        .importList(.selectNextRow): 34,
        // Up from the bulk pane lays out the pane for nothing selected, which
        // asks 4.
        .importList(.selectPreviousRow): 4,
        .importList(.commandClickRow): 16,
        // Extending a range lays out the bulk pane.
        .importList(.shiftClickRow): 16,
        .importList(.shiftArrowRow): 16,
        .importList(.skipSelection): 194,
        .importList(.identifySelection): 190,
        // The bulk pane lays out the new rows' actions, which arrive before
        // the action returns, and again as the progress line goes when it
        // does.
        .importList(.importSelection): 190,
        .importList(.separateRow): 45,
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
        // Repeats count 54 or 60.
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
        // The new folder's pane lays out the previous results from nothing,
        // with the Discogs data notice under an album's rows.
        .importPane(.leaveFindOnlineForAFolderBeingRead): 790,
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
        // The lightbox, its caption and its ring lay out, and the stage
        // lays out again in a later turn, as its picture takes the ring's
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
        .importPane(.identifyAutomatically): 176,
        // The releases list with the Discogs data notice under an album's rows.
        .importPane(.searchCatalog): 846,
        .importPane(.pickPressing): 547,
        // The row takes the refusal's line and its Retry.
        .importPane(.refusePickPressing): 111,
        .importPane(.editAlbumTitle): 0,
        .importPane(.removeTwoAlbumArtists): 300,
        .importPane(.pickTrackArtistWhileTitleStored): 241,
        .importPane(.importDuringRefusedCreditRemoval): 0,
        .importPane(.changeCover): 42,
        // The sheet opens and lays out its gallery from nothing, then again
        // as the pictures and the lookup answer.
        .importPane(.openCoverPicker): 429,
        .importPane(.arrowsDuringCoverSave): 0,
        .importPane(.startImport): 34,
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
        .importPane(.writeTitleAfterClearMetadata): 0,
        .importPane(.writeUnlinkAfterTitle): 0,
        .importPane(.importOverPendingListAction): 34,
        .importPane(.refuseImportOverPendingListAction): 0,
        .importPane(.writeTitleAfterListAction): 0,
        // The selection's pane becomes the folder's pane, all of it new.
        .importPane(.refuseSelectionImportOverPendingUnlink): 914,
        .importPane(.refuseListCommandOverTypedTitle): 0,
        // The pane of the folder picked last becomes the command's folder's
        // pane, all of it new.
        .importPane(.refuseSkippedFolderTitleAgain): 562,
        .importPane(.refuseSeparatedFolderTitleAgain): 918,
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
        .importPane(.retryFailedCover): 0,
        .importPane(.openDiscogsNotice): 0,
        // The table lays out again with the row set aside and, under it, the
        // Discogs data notice.
        .importPane(.showSetAsideReleases): 321,
        // The row gains the step's line, and the rows and the Discogs data
        // notice below it move.
        .importPane(.showPickStep): 108,
        // The line lays out and both sections move down under it.
        .importPane(.showMusicBrainzBusy): 36,
        .importPane(.hideMusicBrainzBusy): 0,
        // The line lays out and the open search moves down under it.
        .importPane(.showMusicBrainzBusyOverSearch): 43,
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
        .importList(.showAllFound): 290,
        .importList(.showNeedsYouFound): 192,
        .importList(.showIdentifiedFound): 38,
        .importList(.showUnmatchedFound): 38,
        .importList(.showNotLookedUpFound): 38,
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
