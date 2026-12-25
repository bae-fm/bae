import BaeKitViews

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
    /// *Keep as separate releases*, from core's answer to a write it waited
    /// for until core is asked to separate.
    case separateAfterPendingUnlink
    /// *Keep as separate releases*, pressed once its folder has left the
    /// selection and before core answers what the selection is now.
    case separateAfterFolderLeft
    /// Core's answer to *Skip* on another folder's row, while core holds a
    /// write of this one.
    case skipOverOtherFoldersWrite
    /// *Retry* on a catalog a typed search failed on asks it again.
    case retryCatalogSearch
    /// A step of a pick's read, shown under its row.
    case showPickStep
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
}

extension WorkBudgets {
    static let importPaneTurnExceptions: [TurnException] = [
        identifyImportFolderTurns,
        searchImportFolderTurns,
        pickImportPressingTurns,
        editImportAlbumTitleTurns,
        openImportCoverPickerTurns,
        changeImportCoverTurns,
        startImportTurns,
        removeTwoAlbumArtistsTurns,
        pickTrackArtistWhileTitleStoredTurns,
        refuseSelectionImportOverPendingUnlinkTurns,
        importOverTextOfARemovedLabelTurns,
        openFolderPictureTurns,
    ]

    static let dropCoverExceptions = exceptions(
        of: .importPane(.dropCover),
        [
            (
                "The cover well rings while the picture is over it, then shows the picture.",
                ["ReleaseCoverWell": [.body: 2]]
            )
        ]
    )

    static let openFolderDocumentExceptions = exceptions(
        of: .importPane(.openFolderDocument),
        [
            (
                "The viewer opens in a panel over the window, then the panel takes the keyboard, and the panel's views run for each.",
                [
                    "DocumentViewerView": [.body: 2],
                    "MacButton": [.body: 2],
                    "MacModal": [.body: 2],
                ]
            )
        ]
    )

    static let openFolderPictureTurns = TurnException(
        interaction: .importPane(.openFolderPicture),
        turns: 3,
        reason:
            "The lightbox opens in a panel over the window, then shows the picture as the folder's pictures and the picture's bytes answer."
    )

    static let openFolderPictureExceptions = exceptions(
        of: .importPane(.openFolderPicture),
        [
            (
                "The lightbox opens in a panel over the window, the panel takes the keyboard, and the folder's pictures answer.",
                ["MacAlbumLightbox": [.body: 3]]
            )
        ]
    )

    static let returnToAFolderExceptions = exceptions(
        of: .importPane(.returnToAFolder),
        [
            (
                "The pane's part runs as the selection moves, which keeps the folder it shows, and as the other folder's reads answer.",
                ["SplitPart": [.body: 2]]
            )
        ]
    )

    static let importPaneExceptions: [[Exception]] = [
        returnToAFolderExceptions,
        dropCoverExceptions,
        openFolderDocumentExceptions,
        openFolderPictureExceptions,
        identifyImportFolderExceptions,
        searchImportFolderExceptions,
        pickImportPressingExceptions,
        openImportCoverPickerExceptions,
        changeImportCoverExceptions,
        openDraftFailureDetailsExceptions,
        openFindOnlineFailureDetailsExceptions,
        importOverTypedTitleExceptions,
        importAfterLaterTitleExceptions,
        importOverPendingResetExceptions,
        importOverPendingPickExceptions,
        refuseImportOverPendingResetExceptions,
        importOverTypedLabelExceptions,
        removeLabelWithRefusedTextExceptions,
        removeLabelDuringAPauseExceptions,
        removeRefusedLabelExceptions,
        typeDuringRefusedRemovalExceptions,
        removeDuringRefusedRemovalExceptions,
        importDuringRemovalsExceptions,
        importDuringRefusedRemovalExceptions,
        addLabelsOverAnotherRemovalExceptions,
        importOverTextOfARemovedLabelExceptions,
        removeLabelAboveATypedOneExceptions,
        importAfterRemovingATypedLabelExceptions,
        addLabelOverAnotherWriteExceptions,
        removeTwoAlbumArtistsExceptions,
        pickTrackArtistWhileTitleStoredExceptions,
        refuseSelectionImportOverPendingUnlinkExceptions,
        refuseImportOverStoppedSelectionCommandExceptions,
        pickOverPendingRetryExceptions,
        openFindOnlineSearchExceptions,
    ]
}

extension WorkBudgets {
    static let refuseSelectionImportOverPendingUnlinkTurns = TurnException(
        interaction: .importPane(.refuseSelectionImportOverPendingUnlink),
        turns: 3,
        reason:
            "The refused folder is selected, and the pane lays out again as that folder's reads answer."
    )

    static let refuseSelectionImportOverPendingUnlinkExceptions = exceptions(
        of: .importPane(.refuseSelectionImportOverPendingUnlink),
        [
            (
                "The list's split gives its pane the selection's pane, then the refused folder's.",
                ["SplitPart": [.body: 2]]
            ),
            (
                "The selection's pane takes the Import's progress and Cancel away as it ends, then runs again as the selection's read answers.",
                [
                    "MacImportBulk": [.body: 2],
                    "MacImportSeveral": [.body: 2],
                ]
            ),
        ]
    )

    static let identifyImportFolderTurns = TurnException(
        interaction: .importPane(.identifyAutomatically),
        turns: 3,
        reason:
            "The results open, then the folder's runtime read answers, and the Automatic section follows the run's state."
    )

    static let identifyImportFolderExceptions = exceptions(
        of: .importPane(.identifyAutomatically),
        [
            (
                "The results run as they open, then again when the folder's runtime read answers with the run's state.",
                [
                    "CandidateRuntimeReader": [.body: 2],
                    "FindOnlineAutomaticSection": [.body: 2],
                    "MacFindOnline": [.body: 2],
                    "MacFindOnlineContainer": [.body: 2],
                ]
            )
        ]
    )

    static let searchImportFolderTurns = TurnException(
        interaction: .importPane(.searchCatalog),
        turns: 7,
        reason:
            "Return ends the field's edit and starts the search, and the pane lays out again as the search's runtime, head, sources and cards each answer."
    )

    static let searchImportFolderExceptions = exceptions(
        of: .importPane(.searchCatalog),
        [
            (
                "The results run as the form starts the search, then once for each of the search's three reads (head, sources, cards), which they read as one value.",
                [
                    "CandidateRuntimeReader": [.body: 4],
                    "MacFindOnline": [.body: 4],
                    "MacFindOnlineContainer": [.body: 4],
                ]
            ),
            (
                "The results show from the search's head, then run again for its sources and for its cards.",
                [
                    "FindOnlineSearchResults": [.body: 3],
                    "MacPressingTable": [.body: 3],
                    "ReleaseGroupListContent": [.body: 3],
                    "ReleaseGroupListView": [.body: 3],
                ]
            ),
        ]
    )

    static let pickImportPressingTurns = TurnException(
        interaction: .importPane(.pickPressing),
        turns: 6,
        reason:
            "The picked row shows the catalog read it waits on, the draft's summary answers with the picked title, and the search closes to the draft's card as the apply returns."
    )

    static let pickImportPressingExceptions = exceptions(
        of: .importPane(.pickPressing),
        [
            (
                "The picked row shows the catalog read it waits on and the apply's step, then the search closes as the apply returns. The step line's reader runs as the apply starts and its read begins, as the step arrives, and as the apply ends and the step goes.",
                [
                    "CandidateRuntimeReader": [.body: 2],
                    "CatalogApplyStepLine": [.body: 2],
                    "FindOnlineSearchResults": [.body: 2],
                    "MacFindOnline": [.body: 2],
                    "MacFindOnlineContainer": [.body: 2],
                    "MacPressingRow": [.body: 2],
                    "MacPressingTable": [.body: 2],
                    "MacReleaseGroup": [.body: 4],
                    "PressingCell": [.body: 10],
                    "PressingTableRow": [.body: 2],
                    "ReleaseGroupListContent": [.body: 2],
                    "ReleaseGroupListView": [.body: 2],
                    "SubscriptionReader": [.body: 3],
                ]
            ),
            (
                "The pane draws as the pick starts, as the draft's summary answers with the picked release, and as the search closes to the draft's card.",
                [
                    "MacImportFolder": [.body: 3],
                    "MacReleaseEditor": [.body: 3],
                    "SplitPart": [.body: 3],
                ]
            ),
        ]
    )

    static let pickOverPendingRetryExceptions = exceptions(
        of: .importPane(.pickOverPendingRetry),
        [
            (
                "Each of the two rows' step line reads an apply that the newer pick changes: the failed row's retry ends, and the picked row's apply starts and its read begins.",
                ["SubscriptionReader": [.body: 4]]
            )
        ]
    )

    static let openFindOnlineSearchExceptions = exceptions(
        of: .importPane(.openFindOnlineSearch),
        [
            (
                "Find online runs as it opens with nothing read, and again with the values its reads answer.",
                [
                    "CandidateRuntimeReader": [.body: 2],
                    "MacFindOnline": [.body: 2],
                    "MacFindOnlineContainer": [.body: 2],
                ]
            )
        ]
    )

    static let openImportCoverPickerTurns = TurnException(
        interaction: .importPane(.openCoverPicker),
        turns: 6,
        reason:
            "The sheet opens over the pane and takes the key focus, then lays out again as the gallery's read and the catalogs' lookup answer."
    )

    static let openImportCoverPickerExceptions = exceptions(
        of: .importPane(.openCoverPicker),
        [
            (
                "The picker runs as it opens with no gallery, again when the gallery's read answers, and again when the lookup answers. Its pictures and buttons run again as they arrive.",
                [
                    "Artwork": [.body: 8],
                    "MacAlbumChangeCover": [.body: 3],
                    "MacButton": [.body: 9],
                    "MacContentUnavailable": [.body: 2],
                    "MacCoverGallery": [.body: 3],
                    "MacCoverPreview": [.body: 2],
                    "MacCoverTile": [.body: 4],
                    "MacModalHeader": [.body: 3],
                ]
            )
        ]
    )

    static let changeImportCoverTurns = TurnException(
        interaction: .importPane(.changeCover),
        turns: 6,
        reason:
            "The cover picker shows the write in progress and closes, and the pane receives and loads the new cover. As the picker closes, the window becomes key again and the sheet ends, and SwiftUI updates the window for the two."
    )

    static let changeImportCoverExceptions = exceptions(
        of: .importPane(.changeCover),
        [
            (
                "The cover picker shows the write in progress, moves the Cover chip as the gallery's read answers with the new cover, and closes, and the new cover loads.",
                [
                    "Artwork": [.body: 9],
                    "MacAlbumChangeCover": [.body: 3],
                    "MacButton": [.body: 7],
                    "MacCoverGallery": [.body: 3],
                    "MacCoverPreview": [.body: 3],
                    "MacCoverTile": [.body: 6],
                    "MacModalHeader": [.body: 3],
                ]
            )
        ]
    )

    static let editImportAlbumTitleTurns = TurnException(
        interaction: .importPane(.editAlbumTitle),
        turns: 3,
        reason:
            "Return ends the field's edit, and the window lays out again when the draft's summary answers with the typed title."
    )

    static let startImportTurns = TurnException(
        interaction: .importPane(.startImport),
        turns: 3,
        reason:
            "The click starts the import, then the folder's head answers with its importing status and the pane replaces the draft with the import's progress."
    )

    static let openDraftFailureDetailsExceptions = failureDetailsExceptions(
        .openDraftFailureDetails
    )

    static let openFindOnlineFailureDetailsExceptions =
        failureDetailsExceptions(.openFindOnlineFailureDetails)

    private static func failureDetailsExceptions(
        _ interaction: ImportPaneInteraction
    ) -> [Exception] {
        exceptions(
            of: .importPane(interaction),
            [
                (
                    "the Details button redraws for its pressed state and release",
                    ["MacBorderlessButtonStyle.Face": [.body: 2]]
                )
            ]
        )
    }

    static let removeTwoAlbumArtistsTurns = TurnException(
        interaction: .importPane(.removeTwoAlbumArtists),
        turns: 4,
        reason:
            "Core stores two removals one after the other, and the draft's read answers after each."
    )

    static let removeTwoAlbumArtistsExceptions = exceptions(
        of: .importPane(.removeTwoAlbumArtists),
        [
            (
                "Core stores two removals one after the other, so the pane and the open dropdown redraw once for each.",
                [
                    "AlbumArtistLine": [.body: 2],
                    "CardHeader": [.body: 2],
                    "MacAlbumArtistField": [.body: 2],
                    "MacIconButton": [.body: 3],
                    "MacImportFolder": [.body: 2],
                    "MacLibraryRow": [.body: 3],
                    "MacPeoplePicker": [.body: 2],
                    "MacPickList": [.body: 2],
                    "MacPopoverFace": [.body: 2],
                    "MacReleaseEditor": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "ReleaseEditorCardView": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                    "SplitPart": [.body: 2],
                    "StableOptionalText": [.body: 3],
                ]
            )
        ]
    )

    static let pickTrackArtistWhileTitleStoredTurns = TurnException(
        interaction: .importPane(.pickTrackArtistWhileTitleStored),
        turns: 3,
        reason:
            "Core stores the title and then the picked name, and the draft's read answers after each."
    )

    static let pickTrackArtistWhileTitleStoredExceptions = exceptions(
        of: .importPane(.pickTrackArtistWhileTitleStored),
        [
            (
                "One interaction ends the title's edit, opens the track's artist picker, types a name in it and adds it, and core stores the title and then the name, so the pane and the row redraw once for each.",
                [
                    "BoxedField": [.body: 2],
                    "CardHeader": [.body: 2],
                    "CommittedTextField": [.body: 3],
                    "ContentSizedScrollView": [.body: 4],
                    "MacAlbumArtistField": [.body: 4],
                    "MacImportFolder": [.body: 2],
                    "MacImportTable": [.body: 2],
                    "MacImportTrackRow": [.body: 2],
                    "MacInlineField": [.body: 2],
                    "MacPeoplePicker": [.body: 3],
                    "MacPickList": [.body: 3],
                    "MacReleaseEditor": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "ReleaseEditorCardView": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                    "ReleaseMetadataTrackRow": [.body: 2],
                    "SplitPart": [.body: 2],
                    "TrackTableSection": [.body: 2],
                ]
            )
        ]
    )

    static let importOverTypedTitleExceptions = [
        ImportPaneInteraction.importOverTypedTitle, .importTwiceOverTypedTitle,
    ]
    .flatMap {
        exceptions(
            of: .importPane($0),
            [
                (
                    "The title's field runs as Import takes its focus and as the stored title arrives, and the pane's part runs as the title is stored and as the import starts.",
                    [
                        "CommittedTextField": [.body: 2],
                        "SplitPart": [.body: 2],
                    ]
                )
            ]
        )
    }

    static let importAfterLaterTitleExceptions =
        exceptions(
            of: .importPane(.importAfterLaterTitle),
            [
                (
                    "The title's field runs as the stored title arrives, and the pane's part runs as the title is stored and as the import starts.",
                    [
                        "CommittedTextField": [.body: 2],
                        "SplitPart": [.body: 2],
                    ]
                )
            ]
        )
        + exceptions(
            of: .importPane(.importAfterUnsentTitle),
            [
                (
                    "The pane's part runs as the title is stored and as the import starts.",
                    ["SplitPart": [.body: 2]]
                )
            ]
        )

    static let importOverPendingResetExceptions = exceptions(
        of: .importPane(.importOverPendingReset),
        [
            (
                "The pane's part runs as the reset ends, which turns Identify automatically back on, and as the import starts.",
                ["SplitPart": [.body: 2]]
            )
        ]
    )

    static let importOverPendingPickExceptions = exceptions(
        of: .importPane(.importOverPendingPick),
        [
            (
                "The pane's part runs as the pick ends and as the import starts.",
                ["SplitPart": [.body: 2]]
            )
        ]
    )

    static let refuseImportOverPendingResetExceptions = exceptions(
        of: .importPane(.refuseImportOverPendingReset),
        [
            (
                "The draft runs as the pane's failure arrives and as the reset's wait ends.",
                [
                    "CardHeader": [.body: 2],
                    "MacImportFolder": [.body: 2],
                    "MacReleaseEditor": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "ReleaseEditorCardView": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                    "SplitPart": [.body: 2],
                ]
            )
        ]
    )

    static let importOverTypedLabelExceptions = exceptions(
        of: .importPane(.importOverTypedLabel),
        [
            (
                "The pane is drawn once as the typed number is stored and once as the refused name, which Import sends again, is stored.",
                [
                    "CardHeader": [.body: 2],
                    "CommittedTextField": [.body: 7],
                    "MacIconButton": [.body: 2],
                    "MacImportFolder": [.body: 2],
                    "MacInlineField": [.body: 6],
                    "MacReleaseEditor": [.body: 2],
                    "MacReleaseFields": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "ReleaseEditorCardView": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                    "SplitPart": [.body: 2],
                ]
            )
        ]
    )

    static let removeLabelWithRefusedTextExceptions = exceptions(
        of: .importPane(.removeLabelWithRefusedText),
        [removedRowHover]
    )

    static let removeLabelDuringAPauseExceptions = exceptions(
        of: .importPane(.removeLabelDuringAPause),
        [
            removedRowHover,
            (
                "The pane is drawn once as the removal is stored and once as the name typed before the click is stored.",
                [
                    "CardHeader": [.body: 2],
                    "CommittedTextField": [.body: 6],
                    "MacIconButton": [.body: 2],
                    "MacImportFolder": [.body: 2],
                    "MacInlineField": [.body: 6],
                    "MacReleaseEditor": [.body: 2],
                    "MacReleaseFields": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "ReleaseEditorCardView": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                    "SplitPart": [.body: 2],
                ]
            ),
        ]
    )

    private static let removedRowHover:
        (reason: String, views: [String: [ViewWork: Int]]) = (
            "The removed row's Remove button leaves from under the pointer, and the next row's takes its place and the hover.",
            ["IconHoverButtonStyle.Hovering": [.body: 2]]
        )

    static let removeRefusedLabelExceptions = exceptions(
        of: .importPane(.removeRefusedLabel),
        [
            (
                "The click puts the pointer over the Remove button, which takes the hover, and the refusal's alert takes it away.",
                ["IconHoverButtonStyle.Hovering": [.body: 2]]
            )
        ]
    )

    static let typeDuringRefusedRemovalExceptions = exceptions(
        of: .importPane(.typeDuringRefusedRemoval),
        [
            (
                "The click puts the pointer over the Remove button, which takes the hover, and the refusal's alert takes it away.",
                ["IconHoverButtonStyle.Hovering": [.body: 2]]
            ),
            (
                "The next row's field runs as it takes and leaves the focus and the album title's field takes it, and the alert shows and goes.",
                ["CommittedTextField": [.body: 5], "ErrorAlert": [.body: 2]]
            ),
        ]
    )

    static let removeDuringRefusedRemovalExceptions = exceptions(
        of: .importPane(.removeDuringRefusedRemoval),
        [
            (
                "Each click puts the pointer over its Remove button, which takes the hover: the second click takes it from the first button, and the refusal's alert from the second.",
                ["IconHoverButtonStyle.Hovering": [.body: 4]]
            ),
            (
                "The refusal's alert shows and goes, in one run-loop turn or two from run to run.",
                ["ErrorAlert": [.body: 2]]
            ),
        ]
    )

    static let importDuringRemovalsExceptions = exceptions(
        of: .importPane(.importDuringRemovals),
        [
            (
                "The pointer moves from the first Remove button to the second, then to Import.",
                ["IconHoverButtonStyle.Hovering": [.body: 4]]
            ),
            (
                "The pane is drawn once as each of the two removals is stored.",
                [
                    "CardHeader": [.body: 2],
                    "CommittedTextField": [.body: 4],
                    "MacImportFolder": [.body: 2],
                    "MacInlineField": [.body: 4],
                    "MacReleaseEditor": [.body: 2],
                    "MacReleaseFields": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "ReleaseEditorCardView": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                    "SplitPart": [.body: 2],
                ]
            ),
        ]
    )

    static let importDuringRefusedRemovalExceptions = exceptions(
        of: .importPane(.importDuringRefusedRemoval),
        [
            (
                "The pointer moves from the Remove button to Import.",
                ["IconHoverButtonStyle.Hovering": [.body: 2]]
            )
        ]
    )

    static let importOverTextOfARemovedLabelTurns = TurnException(
        interaction: .importPane(.importOverTextOfARemovedLabel),
        turns: 3,
        reason:
            "The window lays out the typed name, then the other write's removal, then the added row."
    )

    static let importOverTextOfARemovedLabelExceptions = exceptions(
        of: .importPane(.importOverTextOfARemovedLabel),
        [
            (
                "The pane is drawn once as the other write's removal arrives and once as the added row is stored.",
                [
                    "CardHeader": [.body: 2],
                    "CommittedTextField": [.body: 11],
                    "MacIconButton": [.body: 3],
                    "MacImportFolder": [.body: 2],
                    "MacInlineField": [.body: 8],
                    "MacReleaseEditor": [.body: 2],
                    "MacReleaseFields": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "ReleaseEditorCardView": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                    "SplitPart": [.body: 2],
                ]
            )
        ]
    )

    static let addLabelOverAnotherWriteExceptions = exceptions(
        of: .importPane(.addLabelOverAnotherWrite),
        [
            (
                "The pane is drawn once as the other write's label arrives and once as the added row is stored.",
                [
                    "CardHeader": [.body: 2],
                    "CommittedTextField": [.body: 10],
                    "MacIconButton": [.body: 3],
                    "MacImportFolder": [.body: 2],
                    "MacInlineField": [.body: 8],
                    "MacReleaseEditor": [.body: 2],
                    "MacReleaseFields": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "ReleaseEditorCardView": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                    "SplitPart": [.body: 2],
                ]
            )
        ]
    )

    static let removeLabelAboveATypedOneExceptions = exceptions(
        of: .importPane(.removeLabelAboveATypedOne),
        [
            (
                "The pane is drawn once as the other write's removal arrives and once as the typed name is stored.",
                [
                    "CardHeader": [.body: 2],
                    "CommittedTextField": [.body: 12],
                    "MacIconButton": [.body: 4],
                    "MacImportFolder": [.body: 2],
                    "MacInlineField": [.body: 10],
                    "MacReleaseEditor": [.body: 2],
                    "MacReleaseFields": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "ReleaseEditorCardView": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                    "SplitPart": [.body: 2],
                ]
            )
        ]
    )

    static let importAfterRemovingATypedLabelExceptions = exceptions(
        of: .importPane(.importAfterRemovingATypedLabel),
        [
            (
                "The pane is drawn once as the typed name is stored and once as the removal is stored.",
                [
                    "CardHeader": [.body: 2],
                    "CommittedTextField": [.body: 9],
                    "MacIconButton": [.body: 3],
                    "MacImportFolder": [.body: 2],
                    "MacInlineField": [.body: 8],
                    "MacReleaseEditor": [.body: 2],
                    "MacReleaseFields": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "ReleaseEditorCardView": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                    "SplitPart": [.body: 2],
                ]
            ),
            (
                "The pointer moves from the Remove button to Import.",
                ["IconHoverButtonStyle.Hovering": [.body: 2]]
            ),
        ]
    )

    static let addLabelsOverAnotherRemovalExceptions = exceptions(
        of: .importPane(.addLabelsOverAnotherRemoval),
        [
            (
                "The pane is drawn once as the other write's removal arrives and once as the first added row is stored.",
                [
                    "CardHeader": [.body: 2],
                    "CommittedTextField": [.body: 18],
                    "MacIconButton": [.body: 6],
                    "MacImportFolder": [.body: 2],
                    "MacInlineField": [.body: 14],
                    "MacReleaseEditor": [.body: 2],
                    "MacReleaseFields": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "ReleaseEditorCardView": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                    "SplitPart": [.body: 2],
                ]
            )
        ]
    )

    static let refuseImportOverStoppedSelectionCommandExceptions = exceptions(
        of: .importPane(.refuseImportOverStoppedSelectionCommand),
        [
            (
                "The stopped command selects the refused folder, then the Import selects its own folder again: the window and the list's split take each.",
                ["MacImportWindow": [.body: 2], "SplitPart": [.body: 3]]
            )
        ]
    )
}
