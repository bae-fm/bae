/// Lookups and imports the person makes in a Found folder's import pane.
enum ImportPaneInteraction: Hashable {
    /// Automatic opens the folder's identification results and asks core to
    /// identify it.
    case identifyAutomatically
    /// Return in the search form searches the catalogs and lists the
    /// releases they find.
    case searchCatalog
    /// A pressing in the search's results applies its release to the draft.
    case pickPressing
    /// A pick of a pressing that core refuses, which its row says.
    case refusePickPressing
    /// Return commits the typed album title to the draft.
    case editAlbumTitle
    /// Change cover opens the cover picker over the pane.
    case openCoverPicker
    /// Use as cover in Change cover makes the picture the draft's cover.
    case changeCover
    /// The left and right arrows in Change cover while a save runs.
    case arrowsDuringCoverSave
    /// Import starts the import, and the pane shows its progress.
    case startImport
    /// Import, then the Library tab before core starts the import.
    case leaveImportWhileStarting
    /// Save on an imported folder's editor, then the Library tab before core
    /// refuses the save.
    case leaveImportWhileSavingRelease
    /// Details in the draft's notice of a failed command opens its alert.
    case openDraftFailureDetails
    /// Details in Find online's notice of a failed command opens its alert.
    case openFindOnlineFailureDetails
    /// Import with a typed album title in the focused field, which core
    /// stores before the import starts.
    case importOverTypedTitle
    /// The same, where core refuses the title and an alert says why.
    case refuseImportOverTypedTitle
    /// The same, pressed twice before core stores the title.
    case importTwiceOverTypedTitle
    /// The same, then the Library tab before core stores the title.
    case leaveImportWhileTitleStored
    /// Import with a refused label name and a typed catalog number.
    case importOverTypedLabel
    /// Remove on a label row whose name core refused.
    case removeLabelWithRefusedText
    /// Remove on a label row while the next row's typed name waits for the
    /// pause.
    case removeLabelDuringAPause
    /// Remove on a label row, which core refuses.
    case removeRefusedLabel
    /// Remove on a label row, which core refuses, then a name typed on the
    /// next row before core's answer.
    case typeDuringRefusedRemoval
    /// Remove on a label row, which core refuses, then Remove on the next row
    /// before core's answer.
    case removeDuringRefusedRemoval
    /// Remove on both label rows, then Import, before core's answers.
    case importDuringRemovals
    /// Remove on a label row, which core refuses, then Import before core's
    /// answer.
    case importDuringRefusedRemoval
    /// Add label twice, before core's answers.
    case addLabelTwice
    /// Add label while a title's write waits, then another write replaces
    /// the labels.
    case addLabelOverAnotherWrite
    /// Add label twice before core's answers, while another write to the
    /// draft removes a label.
    case addLabelsOverAnotherRemoval
    /// Import over the text of a label that another write removes before
    /// core can take it.
    case importOverTextOfARemovedLabel
    /// Another write removes the label being typed in.
    case removeTheTypedLabel
    /// Another write removes the track whose title is being typed.
    case removeTheTypedTrack
    /// Another write gives the row whose title is being typed other audio.
    case changeTheAudioUnderATypedTitle
    /// Another write removes the run above the track whose title is being
    /// typed.
    case removeRunAboveATypedTitle
    /// Another write removes the label above the one being typed in, which
    /// the person then leaves.
    case removeLabelAboveATypedOne
    /// Remove on the label row being typed in, then Import, before core's
    /// answer.
    case importAfterRemovingATypedLabel
    /// Remove on two of the album's artists, the second before core stores
    /// the first removal.
    case removeTwoAlbumArtists
    /// A name added to a track's artists before core stores its typed title.
    case pickTrackArtistWhileTitleStored
    /// Remove on one of the album's artists, which core refuses, then Import
    /// before core's answer.
    case importDuringRefusedCreditRemoval
    /// Import before core answers a sheet's place, a sheet's audio, a
    /// dropped cover, *Unlink* or *Clear metadata*.
    case importOverPendingWrite
    /// Import before core answers *Reset to file metadata*.
    case importOverPendingReset
    /// Import before core answers a pick from Find online: a pressing or
    /// *Keep my info*.
    case importOverPendingPick
    /// The same as any of them, where core refuses the write and an alert
    /// says why.
    case refuseImportOverPendingWrite
    /// The same, where core refuses *Unlink* or *Keep my info* and the pane
    /// states why.
    case refuseImportOverPendingCommand
    /// The same, where core refuses *Reset to file metadata*.
    case refuseImportOverPendingReset
    /// *Unlink* before core answers a pick from Find online, which core
    /// refuses, so that an alert says why.
    case refuseUnlinkOverPendingPick
    /// Core's answer to a title stored after *Import* was pressed, and the
    /// import.
    case importAfterLaterTitle
    /// The same, for a title *Import* took from the field.
    case importAfterUnsentTitle
    /// The same, for *Unlink* or a sheet's audio.
    case importAfterLaterCommand
    /// Core refuses a title made after *Import* was pressed, and an alert
    /// says why.
    case refuseImportOverLaterTitle
    /// The same, for *Unlink*, whose failure the pane states.
    case refuseImportOverLaterUnlink
    /// The same, for a sheet's audio, with an alert.
    case refuseImportOverLaterSheet
    /// A selection's *Import*, from core's answer to a sheet's audio changed
    /// while it waited.
    case importSelectionAfterLaterChange
    /// Core's answer to a sheet's place, after which *Clear metadata* and the
    /// title typed after it are stored.
    case writeTitleAfterClearMetadata
    /// Core's answer to a typed title, after which *Unlink* is stored.
    case writeUnlinkAfterTitle
    /// Import before core answers a command of the import list that writes
    /// the folder's draft.
    case importOverPendingListAction
    /// The same, where core answers that the command failed and an alert
    /// says why.
    case refuseImportOverPendingListAction
    /// Core's answer to a list's command, after which the title typed during
    /// it is stored.
    case writeTitleAfterListAction
    /// A selection's *Import*, from core's refusal of an *Unlink* it waited
    /// for, after which the list selects that folder.
    case refuseSelectionImportOverPendingUnlink
    /// Core's refusal of the focused field's text, which a command of another
    /// folder's row waited for.
    case refuseListCommandOverTypedTitle
    /// Core refuses a folder's title again, sent by *Skip* from that folder's
    /// row, after the person picked another folder, so the pane shows the
    /// skipped folder and an alert says why.
    case refuseSkippedFolderTitleAgain
    /// The same for *Keep as separate releases*.
    case refuseSeparatedFolderTitleAgain
    /// Core's answer to a title, then to the list's command, after which the
    /// title typed again is sent.
    case writeTitleRetypedDuringListAction
    /// Core's refusal of the focused field's text, which stopped a list's
    /// command that an *Import* waited behind.
    case refuseImportOverStoppedListCommand
    /// Core's refusal of one folder's *Unlink*, which stopped a selection's
    /// command that the other folder's *Import* waited behind.
    case refuseImportOverStoppedSelectionCommand
    /// A selection's *Import*, from core's refusal of an *Unlink* of each of
    /// two folders it waited for.
    case refuseSelectionImportOverTwoUnlinks
    /// Core's refusal of an *Unlink* that a cancelled selection's *Skip*
    /// waited for.
    case cancelSelectionSkipOverUnlink
    /// *Import* pressed as a list's command is confirmed, from core's held
    /// answer to the command until the import is asked for.
    case importOverJustConfirmedListAction
    /// *Combine as one release* over a selection, from core's answer to a
    /// write it waited for until core is asked to combine.
    case combineAfterPendingUnlink
    /// A second press of *Combine as one release* while core combines.
    case pressCombineAgain
    /// *Cancel* of a *Combine as one release* that core has yet to answer.
    case cancelCombine
    /// *Keep as separate releases*, from core's answer to a write it waited
    /// for until core is asked to separate.
    case separateAfterPendingUnlink
    /// *Keep as separate releases*, pressed once its folder has left the
    /// selection and before core answers what the selection is now.
    case separateAfterFolderLeft
    /// Core's answer to *Skip* on another folder's row, while core holds a
    /// write of this one.
    case skipOverOtherFoldersWrite
    /// Core's answer to a *Clear metadata*, after which the *Skip* pressed
    /// before core refused a title is sent.
    case skipAfterLaterRefusedTitle
    /// *Retry* on a catalog a typed search failed on asks it again.
    case retryCatalogSearch
    /// *Retry* under a match whose cover could not be fetched asks for the
    /// cover again.
    case retryFailedCover
    /// A click on a Discogs data notice of the import pane, Find online's or
    /// the draft's, opens the page with the data.
    case openDiscogsNotice
    /// The line counting the rows set aside shows them under their albums.
    case showSetAsideReleases
    /// A step of a pick's read, shown under its row.
    case showPickStep
    /// MusicBrainz starts to keep the run waiting, which a line says above
    /// Find online's sections.
    case showMusicBrainzBusy
    /// MusicBrainz starts to keep the typed search waiting, which the same
    /// line says above both sections.
    case showMusicBrainzBusyOverSearch
    /// MusicBrainz answers the run, and the line goes.
    case hideMusicBrainzBusy
    /// The folder button reveals the folder in Finder.
    case revealFolder
    /// *Cancel* on a queued folder shows its draft.
    case cancelIdentification
    /// *Cancel*, which core refuses and an alert says why.
    case refuseCancelIdentification
    /// *None of these* keeps the folder's draft and shows it.
    case keepOwnDraft
    /// *None of these*, which core refuses and an alert says why.
    case refuseKeepOwnDraft
    /// *Not sure* links the shared album and shows the draft.
    case linkSharedAlbum
    /// A change of the folder's audio that cancels the *None of these* or
    /// *Not sure* core has not answered, then core's answer.
    case changeAudioOverPendingAnswer
    /// A pick of another row while core holds a failed row's retry.
    case pickOverPendingRetry
    /// A press where the previous folder's *Search* was, over the next one's.
    case pressPreviousFoldersSearch
    /// The identify bar's *Search* opens Find online on its search form.
    case openFindOnlineSearch
    /// A picture of the folder dropped on the cover.
    case dropCover
    /// Core's refusal of a dropped cover once the pane shows another folder.
    case refuseCoverAfterLeaving
    /// A click on the row of the folder the pane showed before.
    case returnToAFolder
    /// The last read of the newly selected folder answers, and the pane shows
    /// that folder.
    case showTheSecondFolder
    /// A click on another folder's row while core has yet to say what the
    /// selection is now, which keeps the folder shown.
    case leaveForAFolderBeingRead
    /// Core says what the selection is now, and the newly selected folder's
    /// reads answer but one.
    case readTheSelectedFolder
    /// Presses on the controls of the folder shown before, while the next
    /// one is being read.
    case pressPreviousFoldersControls
    /// The last read of the newly selected folder answers after a release
    /// read from two folders, and the pane shows that folder.
    case showTheFolderAfterACombinedOne
    /// A click on another folder's row from an imported folder's editor,
    /// while core has yet to answer one of that folder's reads.
    case leaveAnImportedFolderForOneBeingRead
    /// The last read of the newly selected folder answers after an imported
    /// one, and the pane shows that folder.
    case showTheFolderAfterAnImportedOne
    /// A click on another folder on Find online while core has yet to
    /// answer one of that folder's identification reads, which keeps the
    /// results shown.
    case leaveFindOnlineForAFolderBeingRead
    /// A press on a match of the folder shown before, while the next one's
    /// identification is being read.
    case pressPreviousFoldersMatch
    /// The last identification read of the newly selected folder answers,
    /// and Find online shows that folder's results.
    case showTheSecondFoldersResults
    /// A click on a folder on Find online from a folder's draft, while core
    /// has yet to answer one of the identification reads.
    case returnToFindOnlineFromADraft
    /// Reveal in Finder shows the folders the release is read from.
    case revealFolders
    /// Play on a skipped folder's audio file.
    case playFolderFile
    /// Stop on the file the second player holds.
    case stopFolderFile
    /// A click on a skipped folder's document opens it.
    case openFolderDocument
    /// A click on a skipped folder's picture opens the lightbox.
    case openFolderPicture
    /// The tracks' read answers that a row's preview started or stopped.
    case previewEdge
    /// A double click on a row's file plays it.
    case doubleClickARowsFile
    /// A click on a folder's row: the pane shows nothing of the folder until
    /// core's read of it answers, then its draft.
    case openFolder
    /// Command-click on the only selected row.
    case deselectFolder
    /// A navigation to another folder while the first folder's lightbox is
    /// open.
    case openFolderUnderLightbox
    /// A click on an imported folder's row.
    case openImportedFolder
    /// A click on the row of a folder whose import runs.
    case openImportingFolder
    /// Core's answer that the imported release is now on another album.
    case moveImportedReleaseToAlbum
    /// *View in library* on an imported folder's pane.
    case viewImportedAlbum
    /// Retry on an imported release that did not load.
    case retryImportedRelease
    /// *Clear metadata* on the card of a selection of folders, which asks
    /// first.
    case askToClearSelectionMetadata
    /// Yes to that question.
    case clearSelectionMetadata
    /// *Source folders* on a combined release opens its menu.
    case openSourceFolders
    /// A folder picked in that menu.
    case revealSourceFolder
    /// *Keep as separate releases*, with no write to wait for.
    case separateShownRelease
    /// Core's answer to *Reset to file metadata*, after which the pick made
    /// while it was owed is sent.
    case pickOverPendingReset
    /// Core's answer to a title stored before the person left the folder and
    /// returned, after which the title typed since is sent.
    case writeTitleAfterReturningToFolder
    /// Core's answer to a title of a folder the person left while *Import*
    /// waited for it.
    case answerTitleOfLeftFolder
    /// Core's answer to a title, after which the CUE sheet's place and the
    /// title typed since are sent.
    case writeSheetPlaceAfterTitle
    /// *Import* on a folder the person left and returned to, from core's
    /// answer to a title typed before they left until the import is asked
    /// for.
    case importOverTitleOfReturnedFolder
    /// Core's answer to another folder's title, after which the title typed
    /// while a row's *Import* waited for it is sent.
    case writeTitleTypedWhileRowImportWaits
    /// *Cancel* of a selection's *Clear metadata*, after which the pane's
    /// *Clear metadata* behind it is sent.
    case cancelSelectionClearBeforePaneClear
    /// Core's answer to a dropped cover, after which the pane's *Clear
    /// metadata* is sent.
    case writeClearAfterDroppedCover
    /// The same for the *Clear metadata* of the folder's row.
    case writeListClearAfterDroppedCover
    /// Core's refusal of a dropped cover, which a *Clear metadata* waited for.
    case refuseClearOverDroppedCover
    /// Core's refusal of one folder's title, which stopped a selection's
    /// command that the other folder's *Import* waited behind.
    case refuseImportOverStoppedSelectionTitle
    /// Core's answer to the pane's *Clear metadata*, after which a picture
    /// dropped on the cover meanwhile is sent.
    case writeDroppedCoverAfterClear
    /// The same for the *Clear metadata* of the folder's row.
    case writeDroppedCoverAfterListClear
    /// Core's answer to the pane's *Clear metadata*, after which the cover
    /// picked in *Change cover* meanwhile is sent and the sheet closes.
    case writePickedCoverAfterClear
    /// Core's refusal of the pane's *Clear metadata*, after which a picture
    /// dropped on the cover meanwhile is sent.
    case writeCoverAfterRefusedClear
    /// A pick made after a change of the folder's audio cancelled the pick
    /// core has not answered.
    case pickOverCancelledPick
    /// The same after it cancelled a pick and the one that pick replaced.
    case pickOverCancelledPicks
    /// A change of the folder's audio that cancels the pick an *Import* waits
    /// for, until the import is asked for.
    case importOverCancelledPick
    /// Core's refusal of a pick that a newer one replaced, after which the
    /// newer one is sent.
    case sendPickAfterRefusedPick
    /// A click on *Import to* while it is off opens no menu.
    case pressDisabledImportDestination
}
