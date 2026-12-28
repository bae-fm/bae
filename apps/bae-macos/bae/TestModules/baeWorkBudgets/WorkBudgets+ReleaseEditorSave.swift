import BaeKitViews

extension WorkBudgets {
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

    static let refuseSaveOverRefusedTrackTitleExceptions = exceptions(
        of: .releaseEditor(.refuseSaveOverRefusedTrackTitle),
        [
            (
                "Save takes the focus from the second title and disables the editor while it sends both titles, and the editor enables again with the refusal in the error row.",
                [
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "MacButton": [.body: 17],
                    "MacInlineField": [.body: 21],
                    "ReleaseEditControls": [.body: 8],
                    "SaveRowControls": [.body: 8],
                    "SaveRowNotices": [.body: 4],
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

    static let endReleaseSaveByCloseExceptions = exceptions(
        of: .releaseEditor(.endReleaseSaveByClose),
        [
            (
                "Save disables the editor until the close's answer returns and the form enables editing again. The two buttons draw 3 or 4 times between them, as the two states reach them in one run-loop turn or two.",
                [
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "MacButton": [.body: 4],
                    "MacInlineField": [.body: 20],
                    "ReleaseEditControls": [.body: 4],
                    "SaveRowControls": [.body: 4],
                    "SaveRowNotices": [.body: 2],
                ]
            )
        ]
    )

    static let endReleaseClearByCloseExceptions = exceptions(
        of: .releaseEditor(.endReleaseClearByClose),
        [
            (
                "The confirmation closes and the editor disables input until the close's answer returns, then enables the form.",
                [
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "MacButton": [.body: 4],
                    "MacInlineField": [.body: 20],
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
                "The editor disables the fields while it saves, and the save of a form that ignores a sheet shows its ring, which the identify bar measures in both of its arrangements. The controls and notices update when Save starts, when the form answers and when Save finishes before the sheet closes.",
                [
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "MacButton": [.body: 21],
                    "MacInlineField": [.body: 18],
                    "ReleaseEditControls": [.body: 9],
                    "SaveRowControls": [.body: 9],
                    "SaveRowNotices": [.body: 3],
                ]
            )
        ]
    )

    static let askToDropReleaseTrackDataTurns = TurnException(
        interaction: .releaseEditor(.askToDropReleaseTrackData),
        turns: 3,
        reason:
            "The window lays out the save's ring as Save starts, then the row without it as core refuses, and the warning."
    )

    static let resetReleaseToFileMetadataTurns = TurnException(
        interaction: .releaseEditor(.resetReleaseToFileMetadata),
        turns: 4,
        reason:
            "The window lays out the replaced form, then the card without Discogs' data notice as the head read reaches it."
    )

    static let resetReleaseToFileMetadataExceptions = exceptions(
        of: .releaseEditor(.resetReleaseToFileMetadata),
        [
            (
                "The warning closes and the editor disables its fields while the file tags reach the form. The replaced form enables editing again. The head read then removes Discogs' data notice, which shortens the card, so the identify bar measures its row again and builds Cancel, Save and its own buttons anew.",
                [
                    "CardHeader": [.body: 2],
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "MacButton": [.body: 16],
                    "MacInlineField": [.body: 21],
                    "ReleaseEditControls": [.body: 8],
                    "SaveRowControls": [.body: 8],
                    "SaveRowNotices": [.body: 3],
                ]
            )
        ]
    )

    static let clearReleaseMetadataTurns = TurnException(
        interaction: .releaseEditor(.clearReleaseMetadata),
        turns: 5,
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
                    "MacAlbumArtistField": [.body: 4],
                    "MacButton": [.body: 29],
                    "MacInlineField": [.body: 20],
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

    static let cancelLibraryReleaseEditsExceptions = exceptions(
        of: .releaseEditor(.cancelLibraryReleaseEdits),
        [
            (
                "Cancel disables editing while the library opens the saved form. The title and the wider artist field lay out as the form and artist read arrive. The editor then enables editing again.",
                [
                    "CardHeader": [.body: 3],
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "MacAlbumArtistField": [.body: 2],
                    "MacButton": [.body: 16],
                    "MacInlineField": [.body: 21],
                    "MacReleaseIdentity": [.body: 2],
                    "ReleaseEditControls": [.body: 8],
                    "ReleaseMetadataHeader": [.body: 2],
                    "SaveRowControls": [.body: 8],
                    "SaveRowNotices": [.body: 3],
                ]
            )
        ]
    )

    static let saveOverAReplacedLabelListExceptions = exceptions(
        of: .releaseEditor(.saveOverAReplacedLabelList),
        [
            (
                "The label field runs as each of the two texts is typed, as it loses the focus and as the stored name reaches it, and the stored list redraws the form. The editor turns its controls off as the save starts, and closes once it succeeds. Whether the save ends in the run-loop turn that stores the list or the one after varies from run to run.",
                [
                    "CommittedTextField": [.body: 5],
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "MacButton": [.body: 13],
                    "MacInlineField": [.body: 21],
                    "ReleaseEditControls": [.body: 5],
                    "SaveRowControls": [.body: 5],
                    "SaveRowNotices": [.body: 2],
                ]
            )
        ]
    )

    static let saveAfterARefusedLabelListTurns = TurnException(
        interaction: .releaseEditor(.saveAfterARefusedLabelList),
        turns: 4,
        reason:
            "The window lays out the save's start, the refusal, the second change's rows and the save's end."
    )

    static let saveAfterARefusedLabelListExceptions = exceptions(
        of: .releaseEditor(.saveAfterARefusedLabelList),
        [
            (
                "The editor turns its controls off as the save starts and on again as it stops, the refusal shows under the action row and the second change adds two rows: its own, and the first change's, which the form took before its reads failed. Whether the refusal and those rows arrive in one run-loop turn or two varies from run to run.",
                [
                    "IconHoverButtonStyle.Hovering": [.body: 12],
                    "MacButton": [.body: 15],
                    "MacInlineField": [.body: 28],
                    "ReleaseEditControls": [.body: 6],
                    "SaveRowControls": [.body: 6],
                    "SaveRowNotices": [.body: 3],
                ]
            )
        ]
    )

    static let refuseSaveDroppingTrackDataExceptions = exceptions(
        of: .releaseEditor(.refuseSaveDroppingTrackData),
        [
            (
                "The editor turns its controls off as the accepted save starts, and on again as core refuses it and the failure's line shows.",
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

    static let closeReleaseEditorWhileSavingExceptions = exceptions(
        of: .releaseEditor(.closeReleaseEditorWhileSaving),
        [
            (
                "The editor turns its controls off as the save starts, and Close dismisses it. A refusal that arrives before SwiftUI drops the closed sheet's views turns the save row's controls back on.",
                [
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "MacButton": [.body: 4],
                    "MacInlineField": [.body: 20],
                    "ReleaseEditControls": [.body: 4],
                    "SaveRowControls": [.body: 4],
                    "SaveRowNotices": [.body: 2],
                ]
            )
        ]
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

    static let saveBeforeTrackTitleRowExceptions = exceptions(
        of: .releaseEditor(.saveBeforeTrackTitleRow),
        [
            (
                "Save disables the form while it waits. The title's row arrives with the new title, the album page receives the saved credit line and the editor sheet detaches.",
                [
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "MacButton": [.body: 9],
                    "MacInlineField": [.body: 21],
                    "ReleaseEditControls": [.body: 6],
                    "SaveRowControls": [.body: 6],
                    "SaveRowNotices": [.body: 3],
                ]
            )
        ]
    )

    static let saveAfterFailedTrackTitleWaitExceptions = exceptions(
        of: .releaseEditor(.saveAfterFailedTrackTitleWait),
        [
            (
                "Save clears the notices as it disables the form, and the failed wait then shows its error there.",
                [
                    "SaveRowNotices": [.body: 2]
                ]
            )
        ]
    )

    static let askToDropReleaseTrackDataExceptions = exceptions(
        of: .releaseEditor(.askToDropReleaseTrackData),
        [
            (
                "Saving disables the form, including the CUE caption in Files, and the save of a form that ignores a sheet shows its ring, which the identify bar measures in both of its arrangements. The refusal takes the ring away, enables the controls and presents the warning. Repeats count 17 or 18 MacButton bodies.",
                [
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "MacButton": [.body: 18],
                    "MacInlineField": [.body: 18],
                    "ReleaseEditControls": [.body: 7],
                    "SaveRowControls": [.body: 7],
                    "SaveRowNotices": [.body: 2],
                ]
            )
        ]
    )
}
