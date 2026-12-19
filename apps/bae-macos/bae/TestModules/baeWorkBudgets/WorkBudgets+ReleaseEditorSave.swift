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
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "MacButton": [.body: 10],
                    "MacInlineField": [.body: 20],
                    "ReleaseEditControls": [.body: 5],
                    "SaveRowControls": [.body: 5],
                    "SaveRowNotices": [.body: 2],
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
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "MacButton": [.body: 9],
                    "MacInlineField": [.body: 20],
                    "ReleaseEditControls": [.body: 5],
                    "SaveRowControls": [.body: 5],
                    "SaveRowNotices": [.body: 2],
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
                    "MacButton": [.body: 4],
                    "MacInlineField": [.body: 10],
                    "ReleaseEditControls": [.body: 4],
                    "SaveRowControls": [.body: 4],
                    "SaveRowNotices": [.body: 2],
                ]
            )
        ]
    )

    static let acceptDropReleaseTrackDataExceptions = exceptions(
        of: .releaseEditor(.acceptDropReleaseTrackData),
        [
            (
                "Closing the warning returns focus to the form. The editor redraws the changed track and the CUE caption in Files. The Save controls and notices redraw as the write starts and finishes, then the sheet detaches.",
                [
                    "CardHeader": [.body: 2],
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "MacButton": [.body: 14],
                    "MacInlineField": [.body: 18],
                    "ReleaseEditControls": [.body: 6],
                    "SaveRowControls": [.body: 6],
                    "SaveRowNotices": [.body: 3],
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
                    "CardHeader": [.body: 2],
                    "CommittedTextField": [.body: 9],
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "MacButton": [.body: 11],
                    "MacInlineField": [.body: 28],
                    "ReleaseEditControls": [.body: 7],
                    "SaveRowControls": [.body: 7],
                    "SaveRowNotices": [.body: 3],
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
                    "CardHeader": [.body: 3],
                    "CommittedTextField": [.body: 13],
                    "MacAlbumArtistField": [.body: 4],
                    "MacButton": [.body: 29],
                    "MacInlineField": [.body: 23],
                    "MacMenuOpener": [.body: 7],
                    "MacReleaseFields": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "MediaCountsEditor": [.body: 2],
                    "ReleaseEditControls": [.body: 10],
                    "ReleaseMetadataHeader": [.body: 3],
                    "SaveRowControls": [.body: 10],
                    "SaveRowNotices": [.body: 3],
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
                    "CardHeader": [.body: 3],
                    "CommittedTextField": [.body: 11],
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "MacAlbumArtistField": [.body: 2],
                    "MacButton": [.body: 16],
                    "MacInlineField": [.body: 22],
                    "MacReleaseIdentity": [.body: 2],
                    "ReleaseEditControls": [.body: 8],
                    "ReleaseMetadataHeader": [.body: 2],
                    "SaveRowControls": [.body: 8],
                    "SaveRowNotices": [.body: 3],
                ]
            )
        ]
    )

    static let saveLibraryReleaseEditTurns = TurnException(
        interaction: .releaseEditor(.saveLibraryReleaseEdit),
        turns: 3,
        reason:
            "Saving disables the form. The album page receives the new credit line, and the closing sheet's views are laid out once more as it detaches."
    )

    static let saveLibraryReleaseEditExceptions = exceptions(
        of: .releaseEditor(.saveLibraryReleaseEdit),
        [
            (
                "Saving disables the form. The album page receives the new credit line and the editor sheet detaches.",
                [
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "MacButton": [.body: 9],
                    "MacInlineField": [.body: 20],
                    "ReleaseEditControls": [.body: 6],
                    "SaveRowControls": [.body: 6],
                    "SaveRowNotices": [.body: 3],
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
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "MacButton": [.body: 12],
                    "MacInlineField": [.body: 18],
                    "ReleaseEditControls": [.body: 4],
                    "SaveRowControls": [.body: 4],
                    "SaveRowNotices": [.body: 2],
                ]
            )
        ]
    )
}
