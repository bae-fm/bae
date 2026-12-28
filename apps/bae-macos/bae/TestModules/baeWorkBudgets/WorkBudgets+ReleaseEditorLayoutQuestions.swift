extension WorkBudgets {
    /// The totals of `layoutQuestionTotals` for the interactions of the release
    /// editor.
    static let releaseEditorLayoutQuestionTotals: [Interaction: Int] = [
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
        // The search pane lays out its groups and pressing rows, with the
        // Discogs data notice under an album's rows.
        .releaseEditor(.openSearchOnEarlierResults): 1409,
        .releaseEditor(.findReleaseFromCover): 0,
        // The closing sheet's buttons turn on again as the apply stops.
        .releaseEditor(.closeReleaseEditorWhileApplying): 186,
        // The line appears under the action row, and the card below it moves
        // down.
        .releaseEditor(.showReleaseApplyBusy): 240,
        // As above, and Cancel turns on.
        .releaseEditor(.showReleaseSaveBusy): 354,
        // The line leaves, and the card turns on again.
        .releaseEditor(.stopWaitingReleaseSave): 119,
        // In the active app, SwiftUI lays the closing sheet's views out once
        // more as the sheet detaches, and no view runs its body.
        .releaseEditor(.closeLibraryReleaseEditor): 0,
        .releaseEditor(.editReleaseAlbumTitle): 0,
        .releaseEditor(.endReleaseSaveByClose): 0,
        .releaseEditor(.endReleaseClearByClose): 0,
        .releaseEditor(.closeReleaseEditorWhileSaving): 0,
        .releaseEditor(.saveOverAReplacedLabelList): 254,
        .releaseEditor(.saveAfterARefusedLabelList): 712,
        .releaseEditor(.closeCoverPickerWhileSaving): 18,
        // The preview's spinner, which shows that the pick saves.
        .releaseEditor(.pickCoverWhileAnEarlierPickSaves): 28,
        // Over the fake core, whose search answers in the order the test
        // gives; the release groups' views answer most, the Discogs data
        // notice under an album's rows among them.
        .releaseEditor(.searchCatalog): 1201,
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
        // Discogs' data notice stays under the records' divider after the
        // records line goes, so the card lays it out again.
        .releaseEditor(.unlinkReleaseRecords): 164,
        .releaseEditor(.openDiscogsNotice): 0,
        .releaseEditor(.openCatalogPeopleDiscogsNotice): 0,
        // The busy line is taller than the loading row, so the dropdown sizes
        // anew around it, and again around the loading row.
        .releaseEditor(.showCatalogPeopleBusy): 141,
        .releaseEditor(.hideCatalogPeopleBusy): 34,
        // The editor lays out the replaced form, then again as the head read
        // drops Discogs' data notice.
        .releaseEditor(.resetReleaseToFileMetadata): 310,
        // Repeats give this count with and without the editor's view fixes.
        .releaseEditor(.refuseToResetReleaseFileTags): 263,
        // The cleared values and the facts they change reach the form in one
        // update.
        .releaseEditor(.clearReleaseMetadata): 630,
        .releaseEditor(.editReleaseTrackTitle): 0,
        // The sheet detaches as in saveLibraryReleaseEdit, after the same
        // change of the album page's credit line.
        .releaseEditor(.saveBeforeTrackTitleRow): 11,
        // The disabled editor lays out again with the notice that states why
        // the wait failed, and the sheet stays open.
        .releaseEditor(.saveAfterFailedTrackTitleWait): 258,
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
    ]
}
