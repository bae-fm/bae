import BaeKitViews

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
        openImportedFolderTurns,
        retryImportedReleaseTurns,
        importOverTitleOfReturnedFolderTurns,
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

    static let openFolderPictureTurns = TurnException(
        interaction: .importPane(.openFolderPicture),
        turns: 4,
        reason:
            "The lightbox opens in a panel over the window, asks for the picture at the size its stage took, then shows it as the folder's pictures and the picture's bytes answer."
    )

    static let openFolderPictureExceptions = exceptions(
        of: .importPane(.openFolderPicture),
        [
            (
                "The lightbox opens in a panel over the window with no picture on it, then shows the picture as core's read of the folder's pictures answers.",
                ["MacAlbumLightbox": [.body: 2]]
            )
        ]
    )

    static let returnToAFolderExceptions = exceptions(
        of: .importPane(.returnToAFolder),
        [
            (
                "The pane's part runs as the selection's keys change, which turns off the folder it shows, as core says what the selection is now, and as the other folder's reads answer.",
                ["SplitPart": [.body: 3]]
            )
        ]
    )

    static let leaveFindOnlineForAFolderBeingReadExceptions = exceptions(
        of: .importPane(.leaveFindOnlineForAFolderBeingRead),
        [
            (
                "The pane's part runs as the selection's keys change, which turns off the folder it shows, as core says what the selection is now, and as the other folder's reads answer.",
                ["SplitPart": [.body: 3]]
            )
        ]
    )

    static let returnToFindOnlineFromADraftExceptions = exceptions(
        of: .importPane(.returnToFindOnlineFromADraft),
        [
            (
                "The pane's part runs as the selection's keys change, which turns off the folder it shows, as core says what the selection is now, and as the other folder's reads answer.",
                ["SplitPart": [.body: 3]]
            )
        ]
    )

    static let leaveAnImportedFolderForOneBeingReadExceptions = exceptions(
        of: .importPane(.leaveAnImportedFolderForOneBeingRead),
        [
            (
                "The pane's part runs as the selection's keys change, which turns off the editor it shows, and as core says what the selection is now.",
                ["SplitPart": [.body: 2]]
            )
        ]
    )

    static let importPaneExceptions: [[Exception]] = [
        leaveAnImportedFolderForOneBeingReadExceptions,
        leaveFindOnlineForAFolderBeingReadExceptions,
        returnToFindOnlineFromADraftExceptions,
        returnToAFolderExceptions,
        dropCoverExceptions,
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
        importOverCancelledPickExceptions,
        pickOverCancelledPickExceptions,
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
        openFolderExceptions,
        openFolderUnderLightboxExceptions,
        deselectFolderExceptions,
        separateShownReleaseExceptions,
        openImportedFolderExceptions,
        openImportingFolderExceptions,
        retryImportedReleaseExceptions,
        askToClearSelectionMetadataExceptions,
        clearSelectionMetadataExceptions,
        importOverTitleOfReturnedFolderExceptions,
        refuseImportOverStoppedSelectionTitleExceptions,
    ]
}

extension WorkBudgets {
    static let openImportedFolderTurns = TurnException(
        interaction: .importPane(.openImportedFolder),
        turns: 4,
        reason:
            "The folder's read answers, then the release's editor opens and receives the form's parts in separate turns."
    )

    static let retryImportedReleaseTurns = TurnException(
        interaction: .importPane(.retryImportedRelease),
        turns: 3,
        reason:
            "The notice leaves, then the editor receives the form's parts in separate turns."
    )

    static let openFolderExceptions = exceptions(
        of: .importPane(.openFolder),
        [
            (
                "The list's split gives its pane the blank pane of a folder that core has yet to read, then the folder's pane.",
                ["SplitPart": [.body: 2]]
            )
        ]
    )

    static let openFolderUnderLightboxExceptions = exceptions(
        of: .importPane(.openFolderUnderLightbox),
        [
            (
                "The lightbox closes as the selection moves to the other folder, and the window and its pane run again as core's read of that folder answers, the pane also as the selection's keys change.",
                [
                    "MacImportWindow": [.body: 2],
                    "SplitPart": [.body: 3],
                ]
            )
        ]
    )

    static let deselectFolderExceptions = exceptions(
        of: .importPane(.deselectFolder),
        [
            (
                "The pane's part runs as the selection's keys change, which turns off the folder it shows, and as core says that nothing is selected.",
                ["SplitPart": [.body: 2]]
            )
        ]
    )

    static let separateShownReleaseExceptions = exceptions(
        of: .importPane(.separateShownRelease),
        [
            (
                "The pane's part runs as the selection's keys change to the releases made, which turns off the folder it shows, and as core says what the selection is now.",
                ["SplitPart": [.body: 2]]
            )
        ]
    )

    static let openImportedFolderExceptions = exceptions(
        of: .importPane(.openImportedFolder),
        [
            (
                "The list's split gives its pane the blank pane of a folder that core has yet to read, then the folder's pane.",
                ["SplitPart": [.body: 2]]
            ),
            (
                "The pane shows nothing under the folder's line until the release's form opens, then the editor, which receives the form's parts in separate turns.",
                [
                    "MacImportFolderImported": [.body: 2],
                    "ReleaseEditorView": [.body: 8],
                ]
            ),
        ]
    )

    static let openImportingFolderExceptions = exceptions(
        of: .importPane(.openImportingFolder),
        [
            (
                "The list's split gives its pane the blank pane of a folder that core has yet to read, then the import's progress.",
                ["SplitPart": [.body: 2]]
            )
        ]
    )

    static let askToClearSelectionMetadataExceptions = exceptions(
        of: .importPane(.askToClearSelectionMetadata),
        [
            (
                "The card's Clear metadata row redraws for its pressed state and release.",
                ["MacBulkActionRowButtonStyle.Row": [.body: 2]]
            )
        ]
    )

    static let clearSelectionMetadataExceptions = exceptions(
        of: .importPane(.clearSelectionMetadata),
        [
            (
                "The card turns its action off while the action runs, under its progress line and Cancel, and on again as it ends.",
                [
                    "MacBulkActionRow": [.body: 2],
                    "MacImportBulk": [.body: 2],
                    "MacImportSeveral": [.body: 2],
                ]
            )
        ]
    )

    static let retryImportedReleaseExceptions = exceptions(
        of: .importPane(.retryImportedRelease),
        [
            (
                "The pane takes the failure's notice away as Retry starts, then shows the editor, which receives the form's parts in separate turns.",
                [
                    "MacImportFolderImported": [.body: 2],
                    "ReleaseEditorView": [.body: 8],
                ]
            )
        ]
    )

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
                "The picker runs as it opens with no gallery, again when the gallery's read answers, and again when the lookup answers. Its pictures and buttons run again as they arrive, and each of its two tiles takes its picture as it comes near the view.",
                [
                    "Artwork": [.body: 10],
                    "ArtworkPicture": [.body: 10],
                    "MacAlbumChangeCover": [.body: 3],
                    "MacButton": [.body: 9],
                    "MacContentUnavailable": [.body: 2],
                    "MacCoverGallery": [.body: 3],
                    "MacCoverPreview": [.body: 2],
                    "MacCoverTile": [.body: 6],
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
                    "CommittedTextField": [.body: 8],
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
                    "CommittedTextField": [.body: 12],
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
                "The stopped command selects the refused folder, then the Import selects its own folder again: the window and the list's split take each, the split also as the selection's keys change.",
                ["MacImportWindow": [.body: 2], "SplitPart": [.body: 5]]
            ),
            (
                "The folder's pane turns its controls off while the refused folder is the selected one, and on again.",
                [
                    "CardHeader": [.body: 2],
                    "CommittedTextField": [.body: 8],
                    "IconHoverButtonStyle.Hovering": [.body: 2],
                    "ImportConfirmationBanners": [.body: 2],
                    "MacImportFolder": [.body: 2],
                    "MacInlineField": [.body: 8],
                    "MacReleaseEditor": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "RecordsSection": [.body: 2],
                    "ReleaseCoverWell": [.body: 2],
                    "ReleaseEditorCardView": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                ]
            ),
        ]
    )
}
