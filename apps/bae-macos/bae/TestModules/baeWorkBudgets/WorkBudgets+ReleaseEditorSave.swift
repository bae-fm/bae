import BaeKitViews

extension WorkBudgets {
    static let refuseToResetReleaseFileTagsTurns = TurnException(
        interaction: .releaseEditor(.refuseToResetReleaseFileTags),
        turns: 3,
        reason:
            "The confirmation closes. The editor disables input while the file read runs, then shows the refusal and enables the form."
    )

    static let refuseToResetReleaseFileTagsExceptions = exceptions(
        of: .releaseEditor(.refuseToResetReleaseFileTags),
        [
            (
                "The confirmation closes. The editor disables input while the file read runs, then shows the refusal and enables the form.",
                [
                    "Artwork": [.body: 2],
                    "CardHeader": [.body: 3],
                    "CommittedTextField": [.body: 50],
                    "FilesSection": [.body: 2],
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "ImagesSection": [.body: 2],
                    "MacAlbumArtistField": [.body: 6],
                    "MacAlbumPicker": [.body: 5],
                    "MacButton": [.body: 36],
                    "MacIdentifyBar": [.body: 2],
                    "MacImportTable": [.body: 2],
                    "MacImportTrackRow": [.body: 4],
                    "MacInlineField": [.body: 20],
                    "MacMenuOpener": [.body: 11],
                    "MacPopUpButton": [.body: 5],
                    "MacReleaseEditor": [.body: 2],
                    "MacReleaseFileRow": [.body: 4],
                    "MacReleaseFiles": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "MacStepper": [.body: 5],
                    "PrimaryButtonStyle.Face": [.body: 6],
                    "RecordsSection": [.body: 2],
                    "ReleaseCoverWell": [.body: 2],
                    "ReleaseEditControls": [.body: 8],
                    "ReleaseEditorCardView": [.body: 2],
                    "ReleaseEditorView": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                    "ReleaseMetadataTrackRow": [.body: 4],
                    "SaveRowControls": [.body: 8],
                    "SaveRowNotices": [.body: 3],
                    "TrackTableSection": [.body: 2],
                ]
            )
        ]
    )

    static let refuseStaleReleaseSaveTurns = TurnException(
        interaction: .releaseEditor(.refuseStaleReleaseSave),
        turns: 3,
        reason:
            "Save leaves the form disabled until the refusal arrives and the error row lays out."
    )

    static let refuseStaleReleaseSaveExceptions = exceptions(
        of: .releaseEditor(.refuseStaleReleaseSave),
        [
            (
                "Save leaves the form disabled until the refusal arrives and the error row lays out.",
                [
                    "Artwork": [.body: 2],
                    "CardHeader": [.body: 3],
                    "CommittedTextField": [.body: 21],
                    "FilesSection": [.body: 2],
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "ImagesSection": [.body: 2],
                    "MacAlbumArtistField": [.body: 6],
                    "MacAlbumPicker": [.body: 2],
                    "MacButton": [.body: 23],
                    "MacIdentifyBar": [.body: 2],
                    "MacImportTable": [.body: 2],
                    "MacImportTrackRow": [.body: 4],
                    "MacInlineField": [.body: 20],
                    "MacMenuOpener": [.body: 5],
                    "MacPopUpButton": [.body: 2],
                    "MacReleaseEditor": [.body: 2],
                    "MacReleaseFileRow": [.body: 4],
                    "MacReleaseFiles": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "MacStepper": [.body: 2],
                    "PrimaryButtonStyle.Face": [.body: 7],
                    "RecordsSection": [.body: 2],
                    "ReleaseCoverWell": [.body: 2],
                    "ReleaseEditControls": [.body: 7],
                    "ReleaseEditorCardView": [.body: 2],
                    "ReleaseEditorView": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                    "ReleaseMetadataTrackRow": [.body: 4],
                    "SaveRowControls": [.body: 7],
                    "SaveRowNotices": [.body: 3],
                    "TrackTableSection": [.body: 2],
                ]
            )
        ]
    )

    static let refuseToSaveClearedReleaseExceptions = exceptions(
        of: .releaseEditor(.refuseToSaveClearedRelease),
        [
            (
                "Save disables the editor until the refusal returns and the form enables editing again.",
                [
                    "Artwork": [.body: 2],
                    "CardHeader": [.body: 3],
                    "CommittedTextField": [.body: 10],
                    "FilesSection": [.body: 2],
                    "IconHoverButtonStyle.Hovering": [.body: 2],
                    "ImagesSection": [.body: 2],
                    "MacAlbumArtistField": [.body: 6],
                    "MacAlbumPicker": [.body: 2],
                    "MacButton": [.body: 18],
                    "MacIdentifyBar": [.body: 2],
                    "MacImportTable": [.body: 2],
                    "MacImportTrackRow": [.body: 4],
                    "MacInlineField": [.body: 10],
                    "MacMenuOpener": [.body: 4],
                    "MacPopUpButton": [.body: 2],
                    "MacReleaseEditor": [.body: 2],
                    "MacReleaseFileRow": [.body: 4],
                    "MacReleaseFiles": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "MacStepper": [.body: 2],
                    "PrimaryButtonStyle.Face": [.body: 6],
                    "RecordsSection": [.body: 2],
                    "ReleaseCoverWell": [.body: 2],
                    "ReleaseEditControls": [.body: 6],
                    "ReleaseEditorCardView": [.body: 2],
                    "ReleaseEditorView": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                    "ReleaseMetadataTrackRow": [.body: 4],
                    "SaveRowControls": [.body: 6],
                    "SaveRowNotices": [.body: 3],
                    "TrackTableSection": [.body: 2],
                ]
            )
        ]
    )

    static let acceptDropReleaseTrackDataTurns = TurnException(
        interaction: .releaseEditor(.acceptDropReleaseTrackData),
        turns: 3,
        reason:
            "The warning closes before the accepted write finishes and the editor sheet detaches."
    )

    static let acceptDropReleaseTrackDataExceptions = exceptions(
        of: .releaseEditor(.acceptDropReleaseTrackData),
        [
            (
                "Closing the warning returns focus to the form. The editor redraws the changed track and the CUE caption in Files. The Save controls and notices redraw as the write starts and finishes, then the sheet detaches.",
                [
                    "Artwork": [.body: 4],
                    "CardHeader": [.body: 5],
                    "CommittedTextField": [.body: 90],
                    "FilesSection": [.body: 4],
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "ImagesSection": [.body: 4],
                    "MacAlbumArtistField": [.body: 8],
                    "MacAlbumPicker": [.body: 9],
                    "MacButton": [.body: 34],
                    "MacIdentifyBar": [.body: 4],
                    "MacImportSheetCaption": [.body: 4],
                    "MacImportTable": [.body: 4],
                    "MacImportTrackRow": [.body: 4],
                    "MacInlineField": [.body: 24],
                    "MacMenuOpener": [.body: 14],
                    "MacPopUpButton": [.body: 9],
                    "MacReleaseEditor": [.body: 4],
                    "MacReleaseFileRow": [.body: 4],
                    "MacReleaseFiles": [.body: 4],
                    "MacReleaseIdentity": [.body: 4],
                    "MacStepper": [.body: 9],
                    "ModalHosted": [.body: 12],
                    "PrimaryButtonStyle.Face": [.body: 5],
                    "RecordsSection": [.body: 4],
                    "ReleaseCoverWell": [.body: 4],
                    "ReleaseEditControls": [.body: 8],
                    "ReleaseEditorCardView": [.body: 4],
                    "ReleaseEditorView": [.body: 4],
                    "ReleaseMetadataHeader": [.body: 4],
                    "ReleaseMetadataTrackRow": [.body: 4],
                    "SaveRowControls": [.body: 8],
                    "SaveRowNotices": [.body: 5],
                    "SheetPlaceMenu": [.body: 4],
                    "TrackTableSection": [.body: 4],
                ]
            )
        ]
    )

    static let cancelDropReleaseTrackDataExceptions = exceptions(
        of: .releaseEditor(.cancelDropReleaseTrackData),
        [
            (
                "The warning closes and the editor's fields redraw as keyboard focus returns.",
                [
                    "CommittedTextField": [.body: 34],
                    "MacAlbumPicker": [.body: 3],
                    "MacPopUpButton": [.body: 3],
                    "MacStepper": [.body: 3],
                ]
            )
        ]
    )

    static let resetReleaseToFileMetadataTurns = TurnException(
        interaction: .releaseEditor(.resetReleaseToFileMetadata),
        turns: 4,
        reason:
            "The warning closes and the editor disables its fields while the file tags reach the form. The replaced form enables editing again."
    )

    static let resetReleaseToFileMetadataExceptions = exceptions(
        of: .releaseEditor(.resetReleaseToFileMetadata),
        [
            (
                "The warning closes and the editor disables its fields while the file tags reach the form. The replaced form enables editing again.",
                [
                    "Artwork": [.body: 2],
                    "CardHeader": [.body: 4],
                    "CommittedTextField": [.body: 59],
                    "FilesSection": [.body: 2],
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "ImagesSection": [.body: 2],
                    "MacAlbumArtistField": [.body: 7],
                    "MacAlbumPicker": [.body: 5],
                    "MacButton": [.body: 23],
                    "MacIdentifyBar": [.body: 2],
                    "MacImportTable": [.body: 2],
                    "MacImportTrackRow": [.body: 4],
                    "MacInlineField": [.body: 28],
                    "MacMenuOpener": [.body: 5],
                    "MacPopUpButton": [.body: 5],
                    "MacReleaseEditor": [.body: 2],
                    "MacReleaseFileRow": [.body: 4],
                    "MacReleaseFiles": [.body: 2],
                    "MacReleaseIdentity": [.body: 3],
                    "MacStepper": [.body: 5],
                    "PrimaryButtonStyle.Face": [.body: 5],
                    "RecordsSection": [.body: 2],
                    "ReleaseCoverWell": [.body: 2],
                    "ReleaseEditControls": [.body: 7],
                    "ReleaseEditorCardView": [.body: 2],
                    "ReleaseEditorView": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 3],
                    "ReleaseMetadataTrackRow": [.body: 4],
                    "SaveRowControls": [.body: 7],
                    "SaveRowNotices": [.body: 3],
                    "TrackTableSection": [.body: 2],
                ]
            )
        ]
    )

    static let clearReleaseMetadataTurns = TurnException(
        interaction: .releaseEditor(.clearReleaseMetadata),
        turns: 10,
        reason:
            "The warning closes, the old form disables its fields, and the empty fields and validation notice lay out once the clear answers."
    )

    static let clearReleaseMetadataExceptions = exceptions(
        of: .releaseEditor(.clearReleaseMetadata),
        [
            (
                "The warning closes and the editor disables its fields. The pressing's carrier rows disappear, the header shows the empty artist field, and the validation notice appears.",
                [
                    "Artwork": [.body: 4],
                    "CardHeader": [.body: 6],
                    "CommittedTextField": [.body: 71],
                    "FilesSection": [.body: 4],
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "ImagesSection": [.body: 4],
                    "MacAlbumArtistField": [.body: 13],
                    "MacAlbumPicker": [.body: 6],
                    "MacButton": [.body: 65],
                    "MacIdentifyBar": [.body: 4],
                    "MacImportTable": [.body: 4],
                    "MacImportTrackRow": [.body: 8],
                    "MacInlineField": [.body: 32],
                    "MacMenuOpener": [.body: 19],
                    "MacPopUpButton": [.body: 6],
                    "MacReleaseEditor": [.body: 4],
                    "MacReleaseFileRow": [.body: 8],
                    "MacReleaseFields": [.body: 2],
                    "MacReleaseFiles": [.body: 4],
                    "MacReleaseIdentity": [.body: 5],
                    "MacStepper": [.body: 6],
                    "MediaCountsEditor": [.body: 2],
                    "PrimaryButtonStyle.Face": [.body: 9],
                    "RecordsSection": [.body: 4],
                    "ReleaseAreaPicker": [.body: 2],
                    "ReleaseCoverWell": [.body: 4],
                    "ReleaseEditControls": [.body: 13],
                    "ReleaseEditorCardView": [.body: 4],
                    "ReleaseEditorView": [.body: 4],
                    "ReleaseMetadataHeader": [.body: 6],
                    "ReleaseMetadataTrackRow": [.body: 8],
                    "SaveRowControls": [.body: 13],
                    "SaveRowNotices": [.body: 5],
                    "TrackTableSection": [.body: 4],
                ]
            )
        ]
    )

    static let cancelLibraryReleaseEditsTurns = TurnException(
        interaction: .releaseEditor(.cancelLibraryReleaseEdits),
        turns: 5,
        reason:
            "Cancel disables editing while the library opens the saved form. The title and the wider artist field lay out as the form and artist read arrive. The editor then enables editing again."
    )

    static let cancelLibraryReleaseEditsExceptions = exceptions(
        of: .releaseEditor(.cancelLibraryReleaseEdits),
        [
            (
                "Cancel disables editing while the library opens the saved form. The title and the wider artist field lay out as the form and artist read arrive. The editor then enables editing again.",
                [
                    "Artwork": [.body: 3],
                    "CardHeader": [.body: 4],
                    "CommittedTextField": [.body: 25],
                    "FilesSection": [.body: 3],
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "ImagesSection": [.body: 3],
                    "MacAlbumArtistField": [.body: 9],
                    "MacAlbumPicker": [.body: 2],
                    "MacButton": [.body: 36],
                    "MacIdentifyBar": [.body: 3],
                    "MacImportTable": [.body: 3],
                    "MacImportTrackRow": [.body: 6],
                    "MacInlineField": [.body: 24],
                    "MacMenuOpener": [.body: 8],
                    "MacPopUpButton": [.body: 2],
                    "MacReleaseEditor": [.body: 3],
                    "MacReleaseFileRow": [.body: 6],
                    "MacReleaseFiles": [.body: 3],
                    "MacReleaseIdentity": [.body: 3],
                    "MacStepper": [.body: 2],
                    "PrimaryButtonStyle.Face": [.body: 6],
                    "RecordsSection": [.body: 3],
                    "ReleaseCoverWell": [.body: 3],
                    "ReleaseEditControls": [.body: 10],
                    "ReleaseEditorCardView": [.body: 3],
                    "ReleaseEditorView": [.body: 3],
                    "ReleaseMetadataHeader": [.body: 3],
                    "ReleaseMetadataTrackRow": [.body: 6],
                    "SaveRowControls": [.body: 10],
                    "SaveRowNotices": [.body: 4],
                    "TrackTableSection": [.body: 3],
                ]
            )
        ]
    )

    static let saveLibraryReleaseEditTurns = TurnException(
        interaction: .releaseEditor(.saveLibraryReleaseEdit),
        turns: 7,
        reason:
            "Saving disables the form. The album page receives the new credit line and the editor sheet detaches."
    )

    static let saveLibraryReleaseEditExceptions = exceptions(
        of: .releaseEditor(.saveLibraryReleaseEdit),
        [
            (
                "Saving disables the form. The album page receives the new credit line and the editor sheet detaches.",
                [
                    "Artwork": [.body: 3],
                    "CardHeader": [.body: 3],
                    "CommittedTextField": [.body: 30],
                    "FilesSection": [.body: 2],
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "ImagesSection": [.body: 2],
                    "MacAlbumArtistField": [.body: 6],
                    "MacAlbumPicker": [.body: 3],
                    "MacButton": [.body: 22],
                    "MacIdentifyBar": [.body: 2],
                    "MacImportTable": [.body: 2],
                    "MacImportTrackRow": [.body: 4],
                    "MacInlineField": [.body: 20],
                    "MacMenuOpener": [.body: 5],
                    "MacPopUpButton": [.body: 3],
                    "MacReleaseEditor": [.body: 2],
                    "MacReleaseFileRow": [.body: 4],
                    "MacReleaseFiles": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "MacStepper": [.body: 3],
                    "ModalHosted": [.body: 6],
                    "PrimaryButtonStyle.Face": [.body: 6],
                    "RecordsSection": [.body: 2],
                    "ReleaseCoverWell": [.body: 2],
                    "ReleaseEditControls": [.body: 6],
                    "ReleaseEditorCardView": [.body: 2],
                    "ReleaseEditorView": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                    "ReleaseMetadataTrackRow": [.body: 4],
                    "SaveRowControls": [.body: 6],
                    "SaveRowNotices": [.body: 3],
                    "TrackTableSection": [.body: 2],
                ]
            )
        ]
    )

    static let askToDropReleaseTrackDataExceptions = exceptions(
        of: .releaseEditor(.askToDropReleaseTrackData),
        [
            (
                "Saving disables the form, including the CUE caption in Files. The refusal enables the controls and presents the warning.",
                [
                    "Artwork": [.body: 2],
                    "CardHeader": [.body: 3],
                    "CommittedTextField": [.body: 51],
                    "FilesSection": [.body: 2],
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "ImagesSection": [.body: 2],
                    "MacAlbumArtistField": [.body: 6],
                    "MacAlbumPicker": [.body: 5],
                    "MacButton": [.body: 22],
                    "MacIdentifyBar": [.body: 2],
                    "MacImportSheetCaption": [.body: 2],
                    "MacImportTable": [.body: 2],
                    "MacImportTrackRow": [.body: 4],
                    "MacInlineField": [.body: 20],
                    "MacMenuOpener": [.body: 8],
                    "MacPopUpButton": [.body: 5],
                    "MacReleaseEditor": [.body: 2],
                    "MacReleaseFileRow": [.body: 4],
                    "MacReleaseFiles": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "MacStepper": [.body: 5],
                    "PrimaryButtonStyle.Face": [.body: 6],
                    "RecordsSection": [.body: 2],
                    "ReleaseCoverWell": [.body: 2],
                    "ReleaseEditControls": [.body: 6],
                    "ReleaseEditorCardView": [.body: 2],
                    "ReleaseEditorView": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                    "ReleaseMetadataTrackRow": [.body: 4],
                    "SaveRowControls": [.body: 6],
                    "SaveRowNotices": [.body: 3],
                    "SheetPlaceMenu": [.body: 2],
                    "TrackTableSection": [.body: 2],
                ]
            )
        ]
    )
}
