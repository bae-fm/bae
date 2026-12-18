import BaeKitViews

/// Actions the person can take in a library release's editor.
enum ReleaseEditorInteraction: Hashable, Sendable {
    /// Edit… opens the library release's form.
    case openLibraryReleaseEditor
    /// Remove drops a credit from the artist field and its open dropdown.
    case removeLibraryReleaseArtist
    /// Add credits a typed name in the artist dropdown.
    case addLibraryReleaseArtist
    /// Close dismisses the editor and leaves the release as it was.
    case closeLibraryReleaseEditor
    /// Return commits the typed album title to the form.
    case editReleaseAlbumTitle
    /// Cancel opens the library's saved form again.
    case cancelLibraryReleaseEdits
    /// Save writes the form and dismisses the editor.
    case saveLibraryReleaseEdit
    /// Save asks for consent when it would delete track data.
    case askToDropReleaseTrackData
    /// Confirmation retries Save with permission to drop track data.
    case acceptDropReleaseTrackData
    /// Cancel withdraws the warning and leaves the edited form open.
    case cancelDropReleaseTrackData
    /// Save refuses a cleared form with an empty album title.
    case refuseToSaveClearedRelease
    /// Save shows the stale-release error and keeps the edited form open.
    case refuseStaleReleaseSave
    /// The album pop-up files the release under a new album after Save.
    case pickNewAlbumForRelease
    /// Choosing a search result files the release under the library album.
    case pickExistingAlbumForRelease
    /// Return commits the album's year.
    case editReleaseAlbumYear
    /// Return commits the pressing's year.
    case editReleasePressingYear
    /// Picking a status changes that pressing fact.
    case setReleaseStatus
    /// Selecting a country changes the pressing's release area.
    case setReleaseCountry
    /// Selecting the packaging changes that pressing fact.
    case setReleasePackaging
    /// Add detail shows the Discogs detail beside its Remove control.
    case addReleaseDiscogsDetail
    case removeReleaseDiscogsDetail
    /// Return commits the pressing's label without changing its catalog number.
    case editReleaseLabel
    /// Return commits the pressing's barcode.
    case editReleaseBarcode
    case addReleaseLabel
    case removeReleaseLabel
    case addReleaseBarcode
    case removeReleaseBarcode
    case changeReleaseMediumCount
    case removeReleaseMedium
    /// Add medium adds the carrier the menu names.
    case addReleaseMedium
    /// Unlink removes the draft's catalog records.
    case unlinkReleaseRecords
    /// The Metadata confirmation applies what the release's files say.
    case resetReleaseToFileMetadata
    /// Reset keeps the form and shows the error for an unavailable original.
    case refuseToResetReleaseFileTags
    /// The Metadata confirmation clears the release's fields.
    case clearReleaseMetadata
    /// Return commits the track's title and keeps its audio assignment.
    case editReleaseTrackTitle
    /// Add credits a person on a track that used the album's artists.
    case addReleaseTrackArtist
    /// The track row's Play button plays the release from that track.
    case playTrackInReleaseEditor
    /// Moving a CUE sheet changes where it appears in the track table.
    case moveReleaseCueSheet
    /// Picking another audio file rebinds a CUE sheet's FILE reference.
    case rebindReleaseCueFile
    /// Choosing Ignored takes the CUE caption out of the track table.
    case ignoreReleaseCueSheet
    /// The CUE picker shows the reason it refuses a file and leaves the binding alone.
    case refuseCueAudioFile
    /// The editor's cover opens the cover picker.
    case openEditorCoverPicker
    case closeEditorCoverPicker
    /// Use as cover immediately changes the release's cover.
    case changeCoverInEditor
    /// A thumbnail in Images opens its picture in the lightbox.
    case openImageInEditor
    /// The lightbox's forward action shows the next picture.
    case advanceEditorLightbox
    /// Magnifying the lightbox shows a narrower region and requests its tiles.
    case zoomEditorLightbox
    case closeEditorLightbox
    /// A document in Files opens its text in the viewer.
    case readEditorDocument
    case closeEditorDocument
}

extension WorkBudgets {
    static let releaseEditorTurnExceptions: [TurnException] = [
        openLibraryReleaseEditorTurns,
        closeEditorDocumentTurns,
        removeLibraryReleaseArtistTurns,
        addLibraryReleaseArtistTurns,
        cancelLibraryReleaseEditsTurns,
        unlinkReleaseRecordsTurns,
        pickNewAlbumForReleaseTurns,
        addReleaseMediumTurns,
        openEditorCoverPickerTurns,
        openImageInEditorTurns,
        advanceEditorLightboxTurns,
        closeEditorLightboxTurns,
        readEditorDocumentTurns,
        resetReleaseToFileMetadataTurns,
        clearReleaseMetadataTurns,
        changeCoverInEditorTurns,
        refuseToResetReleaseFileTagsTurns,
        refuseStaleReleaseSaveTurns,
        addReleaseTrackArtistTurns,
        moveReleaseCueSheetTurns,
        rebindReleaseCueFileTurns,
        ignoreReleaseCueSheetTurns,
        setReleaseCountryTurns,
        setReleasePackagingTurns,
        addReleaseDiscogsDetailTurns,
        setReleaseStatusTurns,
        changeReleaseMediumCountTurns,
        removeReleaseMediumTurns,
        removeReleaseDiscogsDetailTurns,
        addReleaseLabelTurns,
        removeReleaseLabelTurns,
        addReleaseBarcodeTurns,
        removeReleaseBarcodeTurns,
        pickExistingAlbumForReleaseTurns,
    ]

    static let releaseEditorExceptions: [[Exception]] = [
        openLibraryReleaseEditorExceptions,
        removeLibraryReleaseArtistExceptions,
        addLibraryReleaseArtistExceptions,
        cancelLibraryReleaseEditsExceptions,
        saveLibraryReleaseEditExceptions,
        editReleaseAlbumTitleExceptions,
        askToDropReleaseTrackDataExceptions,
        unlinkReleaseRecordsExceptions,
        pickNewAlbumForReleaseExceptions,
        addReleaseMediumExceptions,
        editReleaseTrackTitleExceptions,
        changeReleaseMediumCountExceptions,
        removeReleaseMediumExceptions,
        removeReleaseDiscogsDetailExceptions,
        addReleaseLabelExceptions,
        removeReleaseLabelExceptions,
        addReleaseBarcodeExceptions,
        removeReleaseBarcodeExceptions,
        openEditorCoverPickerExceptions,
        openImageInEditorExceptions,
        advanceEditorLightboxExceptions,
        readEditorDocumentExceptions,
        acceptDropReleaseTrackDataExceptions,
        cancelDropReleaseTrackDataExceptions,
        resetReleaseToFileMetadataExceptions,
        clearReleaseMetadataExceptions,
        changeCoverInEditorExceptions,
        closeEditorCoverPickerExceptions,
        closeEditorDocumentExceptions,
        setReleaseCountryExceptions,
        setReleasePackagingExceptions,
        addReleaseDiscogsDetailExceptions,
        addReleaseTrackArtistExceptions,
        playTrackInReleaseEditorExceptions,
        moveReleaseCueSheetExceptions,
        rebindReleaseCueFileExceptions,
        ignoreReleaseCueSheetExceptions,
        refuseToSaveClearedReleaseExceptions,
        refuseToResetReleaseFileTagsExceptions,
        refuseStaleReleaseSaveExceptions,
        editReleaseLabelExceptions,
        editReleaseBarcodeExceptions,
        editReleaseAlbumYearExceptions,
        editReleasePressingYearExceptions,
        setReleaseStatusExceptions,
        pickExistingAlbumForReleaseExceptions,
    ]
}

extension WorkBudgets {

    static let moveReleaseCueSheetTurns = TurnException(
        interaction: .releaseEditor(.moveReleaseCueSheet),
        turns: 4,
        reason:
            "The menu closes and returns focus, the editor disables its controls, and the layout replaces the track rows under Disc 2."
    )

    static let moveReleaseCueSheetExceptions = exceptions(
        of: .releaseEditor(.moveReleaseCueSheet),
        [
            (
                "The editor disables its controls while the place changes and enables them once the form answers. The rows under Disc 2 arrive in the same turn as one of those changes or in a turn of their own, so the table runs its body two or three times.",
                [
                    "Artwork": [.body: 2],
                    "CardHeader": [.body: 3],
                    "CommittedTextField": [.body: 24],
                    "FilesSection": [.body: 2],
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "ImagesSection": [.body: 2],
                    "MacAlbumArtistField": [.body: 8],
                    "MacAlbumPicker": [.body: 2],
                    "MacButton": [.body: 29],
                    "MacIdentifyBar": [.body: 2],
                    "MacImportSheetCaption": [.body: 3],
                    "MacImportTable": [.body: 3],
                    "MacImportTrackRow": [.body: 6],
                    "MacInlineField": [.body: 22],
                    "MacMenuOpener": [.body: 11],
                    "MacPopUpButton": [.body: 2],
                    "MacReleaseEditor": [.body: 2],
                    "MacReleaseFileRow": [.body: 2],
                    "MacReleaseFiles": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "MacStepper": [.body: 2],
                    "PrimaryButtonStyle.Face": [.body: 5],
                    "RecordsSection": [.body: 2],
                    "ReleaseCoverWell": [.body: 2],
                    "ReleaseEditControls": [.body: 7],
                    "ReleaseEditorCardView": [.body: 2],
                    "ReleaseEditorView": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                    "ReleaseMetadataTrackRow": [.body: 6],
                    "SaveRowControls": [.body: 7],
                    "SaveRowNotices": [.body: 3],
                    "SheetPlaceMenu": [.body: 3],
                    "TrackTableSection": [.body: 3],
                ]
            )
        ]
    )

    static let rebindReleaseCueFileTurns = TurnException(
        interaction: .releaseEditor(.rebindReleaseCueFile),
        turns: 6,
        reason:
            "The editor disables its controls while the binding changes. The new caption and the old audio's Files row arrive separately."
    )

    static let rebindReleaseCueFileExceptions = exceptions(
        of: .releaseEditor(.rebindReleaseCueFile),
        [
            (
                "The editor disables its controls while the binding changes. The new caption and the old audio's Files row arrive separately.",
                [
                    "Artwork": [.body: 2],
                    "CardHeader": [.body: 3],
                    "CommittedTextField": [.body: 20],
                    "FilesSection": [.body: 3],
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "ImagesSection": [.body: 2],
                    "MacAlbumArtistField": [.body: 6],
                    "MacAlbumPicker": [.body: 2],
                    "MacButton": [.body: 34],
                    "MacHairline": [.body: 1],
                    "MacIdentifyBar": [.body: 2],
                    "MacImportSheetCaption": [.body: 3],
                    "MacImportTable": [.body: 3],
                    "MacImportTrackRow": [.body: 4],
                    "MacInlineField": [.body: 20],
                    "MacMenuOpener": [.body: 12],
                    "MacPopUpButton": [.body: 2],
                    "MacReleaseEditor": [.body: 2],
                    "MacReleaseFileRow": [.body: 4],
                    "MacReleaseFiles": [.body: 3],
                    "MacReleaseIdentity": [.body: 2],
                    "MacStepper": [.body: 2],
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
                    "SecondaryButtonStyle.Face": [.body: 8],
                    "SheetPlaceMenu": [.body: 3],
                    "TrackTableSection": [.body: 3],
                ]
            )
        ]
    )

    static let ignoreReleaseCueSheetTurns = TurnException(
        interaction: .releaseEditor(.ignoreReleaseCueSheet),
        turns: 6,
        reason:
            "The editor disables its controls while the sheet moves to Files and its replacement track appears."
    )

    static let ignoreReleaseCueSheetExceptions = exceptions(
        of: .releaseEditor(.ignoreReleaseCueSheet),
        [
            (
                "The editor disables its controls while the sheet moves to Files and the whole-file track replaces the old rows with its own controls.",
                [
                    "Artwork": [.body: 2],
                    "CardHeader": [.body: 3],
                    "CommittedTextField": [.body: 22],
                    "FilesSection": [.body: 3],
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "ImagesSection": [.body: 2],
                    "MacAlbumArtistField": [.body: 7],
                    "MacAlbumPicker": [.body: 2],
                    "MacButton": [.body: 34],
                    "MacIdentifyBar": [.body: 2],
                    "MacImportSheetCaption": [.body: 3],
                    "MacImportTable": [.body: 3],
                    "MacImportTrackRow": [.body: 5],
                    "MacInlineField": [.body: 21],
                    "MacMenuOpener": [.body: 12],
                    "MacPopUpButton": [.body: 2],
                    "MacReleaseEditor": [.body: 2],
                    "MacReleaseFileRow": [.body: 3],
                    "MacReleaseFiles": [.body: 3],
                    "MacReleaseIdentity": [.body: 2],
                    "MacStepper": [.body: 2],
                    "PrimaryButtonStyle.Face": [.body: 6],
                    "RecordsSection": [.body: 2],
                    "ReleaseCoverWell": [.body: 2],
                    "ReleaseEditControls": [.body: 8],
                    "ReleaseEditorCardView": [.body: 2],
                    "ReleaseEditorView": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                    "ReleaseMetadataTrackRow": [.body: 5],
                    "SaveRowControls": [.body: 8],
                    "SaveRowNotices": [.body: 3],
                    "SheetPlaceMenu": [.body: 3],
                    "TrackTableSection": [.body: 3],
                ]
            )
        ]
    )

    static let addReleaseTrackArtistTurns = TurnException(
        interaction: .releaseEditor(.addReleaseTrackArtist),
        turns: 3,
        reason:
            "The picker closes, Cancel becomes enabled, and the track row lays out its explicit credit."
    )

    static let addReleaseTrackArtistExceptions = exceptions(
        of: .releaseEditor(.addReleaseTrackArtist),
        [
            (
                "The picker closes, Cancel becomes enabled, and the track row lays out its explicit credit.",
                [
                    "CardHeader": [.body: 1],
                    "CommittedTextField": [.body: 21],
                    "MacAlbumArtistField": [.body: 1],
                    "MacAlbumPicker": [.body: 2],
                    "MacButton": [.body: 7],
                    "MacInlineField": [.body: 1],
                    "MacMenuOpener": [.body: 1],
                    "MacPopUpButton": [.body: 2],
                    "MacStepper": [.body: 2],
                    "ReleaseEditControls": [.body: 3],
                    "SaveRowControls": [.body: 3],
                    "SaveRowNotices": [.body: 1],
                ]
            )
        ]
    )

    static let playTrackInReleaseEditorExceptions = exceptions(
        of: .releaseEditor(.playTrackInReleaseEditor),
        [
            (
                "The playback read updates the main window's now-playing controls behind the editor.",
                [
                    "Artwork": [.body: 1]
                ]
            )
        ]
    )

    static let editReleaseAlbumYearExceptions = exceptions(
        of: .releaseEditor(.editReleaseAlbumYear),
        [
            (
                "The new year changes the identity's inline field and refreshes the release fields alongside it.",
                [
                    "CardHeader": [.body: 2],
                    "CommittedTextField": [.body: 8],
                    "MacAlbumArtistField": [.body: 1],
                    "MacButton": [.body: 2],
                    "MacIconButton": [.body: 3],
                    "MacInlineField": [.body: 8],
                    "MacReleaseFields": [.body: 1],
                    "MacReleaseIdentity": [.body: 1],
                    "ReleaseMetadataHeader": [.body: 1],
                ]
            )
        ]
    )

    static let pickExistingAlbumForReleaseTurns = TurnException(
        interaction: .releaseEditor(.pickExistingAlbumForRelease),
        turns: 4,
        reason:
            "The picker closes and the editor disables its controls while the live read reports the chosen album."
    )

    static let pickExistingAlbumForReleaseExceptions = exceptions(
        of: .releaseEditor(.pickExistingAlbumForRelease),
        [
            (
                "The picker closes and the editor disables its controls. The album pop-up measures the chosen album's title and credit line, and the editor enables its controls again. AppKit can return focus to the editor in a separate pass.",
                [
                    "Artwork": [.body: 2],
                    "CardHeader": [.body: 3],
                    "CommittedTextField": [.body: 40],
                    "FilesSection": [.body: 2],
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "ImagesSection": [.body: 2],
                    "MacAlbumArtistField": [.body: 6],
                    "MacAlbumPicker": [.body: 5],
                    "MacButton": [.body: 23],
                    "MacIdentifyBar": [.body: 2],
                    "MacImportTable": [.body: 2],
                    "MacImportTrackRow": [.body: 4],
                    "MacInlineField": [.body: 20],
                    "MacMenuOpener": [.body: 5],
                    "MacPopUpButton": [.body: 5],
                    "MacReleaseEditor": [.body: 2],
                    "MacReleaseFileRow": [.body: 4],
                    "MacReleaseFiles": [.body: 2],
                    "MacReleaseIdentity": [.body: 3],
                    "MacStepper": [.body: 4],
                    "PrimaryButtonStyle.Face": [.body: 5],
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

    static let pickNewAlbumForReleaseTurns = TurnException(
        interaction: .releaseEditor(.pickNewAlbumForRelease),
        turns: 4,
        reason:
            "The editor disables its controls while the form changes and updates the album pop-up when the filed-album read answers."
    )

    static let pickNewAlbumForReleaseExceptions = exceptions(
        of: .releaseEditor(.pickNewAlbumForRelease),
        [
            (
                "The editor disables its controls while the form changes and updates the album pop-up when the filed-album read answers.",
                [
                    "Artwork": [.body: 2],
                    "CardHeader": [.body: 3],
                    "CommittedTextField": [.body: 20],
                    "FilesSection": [.body: 2],
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "ImagesSection": [.body: 2],
                    "MacAlbumArtistField": [.body: 6],
                    "MacAlbumPicker": [.body: 3],
                    "MacButton": [.body: 23],
                    "MacIdentifyBar": [.body: 2],
                    "MacImportTable": [.body: 2],
                    "MacImportTrackRow": [.body: 4],
                    "MacInlineField": [.body: 20],
                    "MacMenuOpener": [.body: 5],
                    "MacPopUpButton": [.body: 3],
                    "MacReleaseEditor": [.body: 2],
                    "MacReleaseFileRow": [.body: 4],
                    "MacReleaseFiles": [.body: 2],
                    "MacReleaseIdentity": [.body: 3],
                    "MacStepper": [.body: 2],
                    "PrimaryButtonStyle.Face": [.body: 5],
                    "RecordsSection": [.body: 2],
                    "ReleaseCoverWell": [.body: 2],
                    "ReleaseEditControls": [.body: 7],
                    "ReleaseEditorCardView": [.body: 2],
                    "ReleaseEditorView": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                    "ReleaseMetadataTrackRow": [.body: 4],
                    "SaveRowControls": [.body: 7],
                    "SaveRowNotices": [.body: 3],
                    "SecondaryButtonStyle.Face": [.body: 4],
                    "TrackTableSection": [.body: 2],
                ]
            )
        ]
    )

    static let editReleaseTrackTitleExceptions = exceptions(
        of: .releaseEditor(.editReleaseTrackTitle),
        [
            (
                "The form's changed state enables Cancel after the new track title is committed.",
                [
                    "CardHeader": [.body: 1],
                    "MacButton": [.body: 2],
                    "ReleaseEditControls": [.body: 2],
                    "SaveRowControls": [.body: 2],
                    "SaveRowNotices": [.body: 1],
                ]
            )
        ]
    )

    static let addLibraryReleaseArtistTurns = TurnException(
        interaction: .releaseEditor(.addLibraryReleaseArtist),
        turns: 3,
        reason:
            "The dropdown closes as the new credit reaches the field and the changed form enables Cancel."
    )

    static let addLibraryReleaseArtistExceptions = exceptions(
        of: .releaseEditor(.addLibraryReleaseArtist),
        [
            (
                "The dropdown closes as the new credit reaches the field and the changed form enables Cancel.",
                [
                    "CardHeader": [.body: 3],
                    "CommittedTextField": [.body: 30],
                    "MacAlbumArtistField": [.body: 2],
                    "MacAlbumPicker": [.body: 2],
                    "MacButton": [.body: 7],
                    "MacInlineField": [.body: 10],
                    "MacPopUpButton": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "MacStepper": [.body: 2],
                    "ReleaseEditControls": [.body: 3],
                    "ReleaseMetadataHeader": [.body: 2],
                    "SaveRowControls": [.body: 3],
                    "SaveRowNotices": [.body: 1],
                ]
            )
        ]
    )

    static let unlinkReleaseRecordsTurns = TurnException(
        interaction: .releaseEditor(.unlinkReleaseRecords),
        turns: 4,
        reason:
            "Unlink disables editing while the form changes, removes the records row, and enables editing again."
    )

    static let unlinkReleaseRecordsExceptions = exceptions(
        of: .releaseEditor(.unlinkReleaseRecords),
        [
            (
                "Unlink disables and re-enables the editor's controls. The head read removes the records row, which moves the sections below it.",
                [
                    "Artwork": [.body: 2],
                    "CardHeader": [.body: 3],
                    "CommittedTextField": [.body: 20],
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
                    "MacReleaseIdentity": [.body: 3],
                    "MacStepper": [.body: 2],
                    "PrimaryButtonStyle.Face": [.body: 5],
                    "RecordsSection": [.body: 3],
                    "ReleaseCoverWell": [.body: 2],
                    "ReleaseEditControls": [.body: 7],
                    "ReleaseEditorCardView": [.body: 2],
                    "ReleaseEditorView": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                    "ReleaseMetadataTrackRow": [.body: 4],
                    "SaveRowControls": [.body: 7],
                    "SaveRowNotices": [.body: 3],
                    "SecondaryButtonStyle.Face": [.body: 4],
                    "TrackTableSection": [.body: 2],
                ]
            )
        ]
    )

    static let editReleaseAlbumTitleExceptions = exceptions(
        of: .releaseEditor(.editReleaseAlbumTitle),
        [
            (
                "The fields receive the replacement form after Return ends editing.",
                [
                    "CardHeader": [.body: 2],
                    "CommittedTextField": [.body: 8],
                    "MacAlbumArtistField": [.body: 1],
                    "MacInlineField": [.body: 8],
                    "MacReleaseIdentity": [.body: 1],
                    "ReleaseMetadataHeader": [.body: 1],
                ]
            )
        ]
    )

    static let openLibraryReleaseEditorTurns = TurnException(
        interaction: .releaseEditor(.openLibraryReleaseEditor),
        turns: 3,
        reason:
            "AppKit attaches the sheet while the editor receives the form and its separate live reads."
    )

    static let openLibraryReleaseEditorExceptions = exceptions(
        of: .releaseEditor(.openLibraryReleaseEditor),
        [
            (
                "The editor receives the form's parts in separate turns and installs its editable fields.",
                [
                    "CommittedTextField": [.body: 20],
                    "ReleaseEditorView": [.body: 8],
                ]
            )
        ]
    )

    static let removeLibraryReleaseArtistTurns = TurnException(
        interaction: .releaseEditor(.removeLibraryReleaseArtist),
        turns: 5,
        reason:
            "The artist field and its popover lay out after the click, the changed credit read and the form's changed state."
    )

    static let removeLibraryReleaseArtistExceptions = exceptions(
        of: .releaseEditor(.removeLibraryReleaseArtist),
        [
            (
                "The field and dropdown update when the credit read changes. The shorter list repositions controls around the row that received the click.",
                [
                    "Artwork": [.body: 5],
                    "MacAlbumArtistField": [.body: 2],
                    "MacIconButton": [.body: 8],
                    "MacLibraryRow": [.body: 5],
                    "MacPeoplePicker": [.body: 2],
                    "MacPickList": [.body: 2],
                ]
            ),
            (
                "The editor replaces its form after the command. Its release fields receive the new form values and Cancel becomes enabled.",
                [
                    "CardHeader": [.body: 3],
                    "CommittedTextField": [.body: 10],
                    "MacButton": [.body: 7],
                    "MacInlineField": [.body: 10],
                    "MacMenuOpener": [.body: 1],
                    "MacReleaseFields": [.body: 1],
                    "MacReleaseIdentity": [.body: 2],
                    "ReleaseEditControls": [.body: 3],
                    "ReleaseMetadataHeader": [.body: 2],
                    "SaveRowControls": [.body: 3],
                    "SaveRowNotices": [.body: 1],
                ]
            ),
        ]
    )
}
