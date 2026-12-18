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
        closeLibraryReleaseEditorTurns,
        closeEditorDocumentTurns,
        removeLibraryReleaseArtistTurns,
        addLibraryReleaseArtistTurns,
        cancelLibraryReleaseEditsTurns,
        saveLibraryReleaseEditTurns,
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
        acceptDropReleaseTrackDataTurns,
        refuseToResetReleaseFileTagsTurns,
        refuseStaleReleaseSaveTurns,
        addReleaseTrackArtistTurns,
        playTrackInReleaseEditorTurns,
        moveReleaseCueSheetTurns,
        rebindReleaseCueFileTurns,
        ignoreReleaseCueSheetTurns,
        setReleaseCountryTurns,
        setReleasePackagingTurns,
        addReleaseDiscogsDetailTurns,
        editReleaseAlbumYearTurns,
        editReleasePressingYearTurns,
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
        closeLibraryReleaseEditorExceptions,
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
    static let closeLibraryReleaseEditorTurns = TurnException(
        interaction: .releaseEditor(.closeLibraryReleaseEditor),
        turns: 3,
        reason:
            "The editor's sheet detaches and AppKit returns focus to the album."
    )

    static let moveReleaseCueSheetTurns = TurnException(
        interaction: .releaseEditor(.moveReleaseCueSheet),
        turns: 8,
        reason:
            "The menu closes and returns focus, the editor disables its controls, and the layout replaces the track rows under Disc 2."
    )

    static let moveReleaseCueSheetExceptions = exceptions(
        of: .releaseEditor(.moveReleaseCueSheet),
        [
            (
                "The editor restores focus after the menu closes and disables its fields during the change. The disc heading and tracks lay out at the new place before the editor enables its controls again.",
                [
                    "Artwork": [.body: 4],
                    "CardHeader": [.body: 4],
                    "CommittedTextField": [.body: 38],
                    "DiscogsDetailsEditor": [.body: 3],
                    "FilesSection": [.body: 3],
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "ImagesSection": [.body: 3],
                    "MacAlbumArtistField": [.body: 10],
                    "MacAlbumPicker": [.body: 3],
                    "MacButton": [.body: 69],
                    "MacFormHeading": [.body: 5],
                    "MacHairline": [.body: 10],
                    "MacIconButton": [.body: 10],
                    "MacIdentifyBar": [.body: 3],
                    "MacImportSheetCaption": [.body: 3],
                    "MacImportTable": [.body: 3],
                    "MacImportTrackRow": [.body: 6],
                    "MacInlineField": [.body: 27],
                    "MacMenuOpener": [.body: 25],
                    "MacPopUpButton": [.body: 3],
                    "MacReleaseEditor": [.body: 3],
                    "MacReleaseFields": [.body: 3],
                    "MacReleaseFileRow": [.body: 3],
                    "MacReleaseFiles": [.body: 3],
                    "MacReleaseIdentity": [.body: 4],
                    "MacStepper": [.body: 3],
                    "MediaCountsEditor": [.body: 3],
                    "OptionalFactPicker": [.body: 6],
                    "PrimaryButtonStyle.Face": [.body: 8],
                    "RecordsSection": [.body: 3],
                    "ReleaseAreaPicker": [.body: 3],
                    "ReleaseCoverWell": [.body: 4],
                    "ReleaseEditControls": [.body: 11],
                    "ReleaseEditorCardView": [.body: 3],
                    "ReleaseEditorView": [.body: 3],
                    "ReleaseMetadataHeader": [.body: 4],
                    "ReleaseMetadataTrackRow": [.body: 6],
                    "SaveRowControls": [.body: 11],
                    "SaveRowNotices": [.body: 4],
                    "SecondaryButtonStyle.Face": [.body: 34],
                    "SheetPlaceMenu": [.body: 3],
                    "TrackTableSection": [.body: 3],
                ]
            )
        ]
    )

    static let rebindReleaseCueFileTurns = TurnException(
        interaction: .releaseEditor(.rebindReleaseCueFile),
        turns: 10,
        reason:
            "The editor disables its controls while the binding changes. The new caption and the old audio's Files row arrive separately."
    )

    static let rebindReleaseCueFileExceptions = exceptions(
        of: .releaseEditor(.rebindReleaseCueFile),
        [
            (
                "The editor disables its controls while the binding changes. The new caption and the old audio's Files row arrive separately.",
                [
                    "Artwork": [.body: 5],
                    "CardHeader": [.body: 6],
                    "CommittedTextField": [.body: 32],
                    "FilesSection": [.body: 5],
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "ImagesSection": [.body: 5],
                    "MacAlbumArtistField": [.body: 15],
                    "MacAlbumPicker": [.body: 2],
                    "MacButton": [.body: 81],
                    "MacFormHeading": [.body: 4],
                    "MacHairline": [.body: 8],
                    "MacIdentifyBar": [.body: 5],
                    "MacImportSheetCaption": [.body: 5],
                    "MacImportTable": [.body: 5],
                    "MacImportTrackRow": [.body: 10],
                    "MacInlineField": [.body: 32],
                    "MacMenuOpener": [.body: 29],
                    "MacPopUpButton": [.body: 2],
                    "MacReleaseEditor": [.body: 5],
                    "MacReleaseFileRow": [.body: 6],
                    "MacReleaseFiles": [.body: 5],
                    "MacReleaseIdentity": [.body: 5],
                    "MacStepper": [.body: 2],
                    "PrimaryButtonStyle.Face": [.body: 8],
                    "RecordsSection": [.body: 5],
                    "ReleaseCoverWell": [.body: 5],
                    "ReleaseEditControls": [.body: 14],
                    "ReleaseEditorCardView": [.body: 5],
                    "ReleaseEditorView": [.body: 5],
                    "ReleaseMetadataHeader": [.body: 6],
                    "ReleaseMetadataTrackRow": [.body: 10],
                    "SaveRowControls": [.body: 14],
                    "SaveRowNotices": [.body: 5],
                    "SecondaryButtonStyle.Face": [.body: 32],
                    "SheetPlaceMenu": [.body: 5],
                    "TrackSourceCell": [.body: 4],
                    "TrackTableSection": [.body: 5],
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
                    "Artwork": [.body: 4],
                    "CardHeader": [.body: 5],
                    "CommittedTextField": [.body: 27],
                    "FilesSection": [.body: 4],
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "ImagesSection": [.body: 4],
                    "MacAlbumArtistField": [.body: 10],
                    "MacAlbumPicker": [.body: 2],
                    "MacButton": [.body: 48],
                    "MacIdentifyBar": [.body: 4],
                    "MacImportSheetCaption": [.body: 3],
                    "MacImportTable": [.body: 4],
                    "MacImportTrackRow": [.body: 6],
                    "MacInlineField": [.body: 26],
                    "MacMenuOpener": [.body: 16],
                    "MacPopUpButton": [.body: 2],
                    "MacReleaseEditor": [.body: 4],
                    "MacReleaseFileRow": [.body: 4],
                    "MacReleaseFiles": [.body: 4],
                    "MacReleaseIdentity": [.body: 4],
                    "MacStepper": [.body: 2],
                    "PrimaryButtonStyle.Face": [.body: 6],
                    "RecordsSection": [.body: 4],
                    "ReleaseCoverWell": [.body: 4],
                    "ReleaseEditControls": [.body: 10],
                    "ReleaseEditorCardView": [.body: 4],
                    "ReleaseEditorView": [.body: 4],
                    "ReleaseMetadataHeader": [.body: 4],
                    "ReleaseMetadataTrackRow": [.body: 6],
                    "SaveRowControls": [.body: 10],
                    "SaveRowNotices": [.body: 4],
                    "SheetPlaceMenu": [.body: 3],
                    "TrackTableSection": [.body: 4],
                ]
            )
        ]
    )

    static let addReleaseTrackArtistTurns = TurnException(
        interaction: .releaseEditor(.addReleaseTrackArtist),
        turns: 5,
        reason:
            "The picker closes, Cancel becomes enabled, and the track row lays out its explicit credit."
    )

    static let addReleaseTrackArtistExceptions = exceptions(
        of: .releaseEditor(.addReleaseTrackArtist),
        [
            (
                "The picker closes, Cancel becomes enabled, and the track row lays out its explicit credit.",
                [
                    "Artwork": [.body: 2],
                    "CardHeader": [.body: 2],
                    "CommittedTextField": [.body: 27],
                    "MacAlbumArtistField": [.body: 4],
                    "MacAlbumPicker": [.body: 2],
                    "MacButton": [.body: 29],
                    "MacInlineField": [.body: 7],
                    "MacMenuOpener": [.body: 7],
                    "MacPopUpButton": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "MacStepper": [.body: 2],
                    "ReleaseCoverWell": [.body: 2],
                    "ReleaseEditControls": [.body: 6],
                    "ReleaseMetadataHeader": [.body: 2],
                    "SaveRowControls": [.body: 6],
                    "SaveRowNotices": [.body: 2],
                ]
            )
        ]
    )

    static let playTrackInReleaseEditorTurns = TurnException(
        interaction: .releaseEditor(.playTrackInReleaseEditor),
        turns: 3,
        reason:
            "The playback read updates the main window's now-playing controls behind the editor."
    )

    static let playTrackInReleaseEditorExceptions = exceptions(
        of: .releaseEditor(.playTrackInReleaseEditor),
        [
            (
                "The playback read updates the main window's now-playing controls behind the editor.",
                [
                    "Artwork": [.body: 3]
                ]
            )
        ]
    )

    static let editReleaseAlbumYearTurns = TurnException(
        interaction: .releaseEditor(.editReleaseAlbumYear),
        turns: 4,
        reason:
            "The new year changes the identity's inline field and refreshes the release fields alongside it."
    )

    static let editReleaseAlbumYearExceptions = exceptions(
        of: .releaseEditor(.editReleaseAlbumYear),
        [
            (
                "The new year changes the identity's inline field and refreshes the release fields alongside it.",
                [
                    "Artwork": [.body: 2],
                    "CardHeader": [.body: 2],
                    "CommittedTextField": [.body: 11],
                    "DiscogsDetailsEditor": [.body: 2],
                    "MacAlbumArtistField": [.body: 2],
                    "MacButton": [.body: 21],
                    "MacFormHeading": [.body: 2],
                    "MacIconButton": [.body: 6],
                    "MacInlineField": [.body: 11],
                    "MacMenuOpener": [.body: 7],
                    "MacReleaseFields": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "MediaCountsEditor": [.body: 2],
                    "OptionalFactPicker": [.body: 4],
                    "ReleaseAreaPicker": [.body: 2],
                    "ReleaseCoverWell": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                ]
            )
        ]
    )

    static let pickExistingAlbumForReleaseTurns = TurnException(
        interaction: .releaseEditor(.pickExistingAlbumForRelease),
        turns: 5,
        reason:
            "The picker closes and the editor disables its controls while the live read reports the chosen album."
    )

    static let pickExistingAlbumForReleaseExceptions = exceptions(
        of: .releaseEditor(.pickExistingAlbumForRelease),
        [
            (
                "The picker closes and the editor disables its controls. The album pop-up measures the chosen album's title and credit line, and the editor enables its controls again. AppKit can return focus to the editor in a separate pass.",
                [
                    "Artwork": [.body: 4],
                    "CardHeader": [.body: 4],
                    "CommittedTextField": [.body: 44],
                    "FilesSection": [.body: 3],
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "ImagesSection": [.body: 3],
                    "MacAlbumArtistField": [.body: 10],
                    "MacAlbumPicker": [.body: 5],
                    "MacButton": [.body: 43],
                    "MacIdentifyBar": [.body: 3],
                    "MacImportTable": [.body: 3],
                    "MacImportTrackRow": [.body: 6],
                    "MacInlineField": [.body: 26],
                    "MacMenuOpener": [.body: 13],
                    "MacPopUpButton": [.body: 5],
                    "MacReleaseEditor": [.body: 3],
                    "MacReleaseFields": [.body: 2],
                    "MacReleaseFileRow": [.body: 6],
                    "MacReleaseFiles": [.body: 3],
                    "MacReleaseIdentity": [.body: 4],
                    "MacStepper": [.body: 4],
                    "PrimaryButtonStyle.Face": [.body: 6],
                    "RecordsSection": [.body: 3],
                    "ReleaseCoverWell": [.body: 4],
                    "ReleaseEditControls": [.body: 10],
                    "ReleaseEditorCardView": [.body: 3],
                    "ReleaseEditorView": [.body: 3],
                    "ReleaseMetadataHeader": [.body: 4],
                    "ReleaseMetadataTrackRow": [.body: 6],
                    "SaveRowControls": [.body: 10],
                    "SaveRowNotices": [.body: 4],
                    "TrackTableSection": [.body: 3],
                ]
            )
        ]
    )

    static let pickNewAlbumForReleaseTurns = TurnException(
        interaction: .releaseEditor(.pickNewAlbumForRelease),
        turns: 6,
        reason:
            "The editor disables its controls while the form changes and updates the album pop-up when the filed-album read answers."
    )

    static let pickNewAlbumForReleaseExceptions = exceptions(
        of: .releaseEditor(.pickNewAlbumForRelease),
        [
            (
                "The editor disables its controls while the form changes and updates the album pop-up when the filed-album read answers.",
                [
                    "Artwork": [.body: 3],
                    "CardHeader": [.body: 4],
                    "CommittedTextField": [.body: 24],
                    "FilesSection": [.body: 3],
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "ImagesSection": [.body: 3],
                    "MacAlbumArtistField": [.body: 9],
                    "MacAlbumPicker": [.body: 3],
                    "MacButton": [.body: 47],
                    "MacEyebrow": [.body: 10],
                    "MacFormHeading": [.body: 3],
                    "MacIdentifyBar": [.body: 3],
                    "MacImportTable": [.body: 3],
                    "MacImportTrackRow": [.body: 6],
                    "MacInlineField": [.body: 24],
                    "MacMenuOpener": [.body: 14],
                    "MacPopUpButton": [.body: 3],
                    "MacReleaseEditor": [.body: 3],
                    "MacReleaseFileRow": [.body: 6],
                    "MacReleaseFiles": [.body: 3],
                    "MacReleaseIdentity": [.body: 3],
                    "MacStepper": [.body: 2],
                    "PrimaryButtonStyle.Face": [.body: 7],
                    "RecordsSection": [.body: 3],
                    "ReleaseCoverWell": [.body: 3],
                    "ReleaseEditControls": [.body: 10],
                    "ReleaseEditorCardView": [.body: 3],
                    "ReleaseEditorView": [.body: 3],
                    "ReleaseMetadataHeader": [.body: 4],
                    "ReleaseMetadataTrackRow": [.body: 6],
                    "SaveRowControls": [.body: 10],
                    "SaveRowNotices": [.body: 4],
                    "SecondaryButtonStyle.Face": [.body: 21],
                    "TrackTableSection": [.body: 3],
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
                    "CardHeader": [.body: 2],
                    "MacButton": [.body: 10],
                    "ReleaseEditControls": [.body: 4],
                    "SaveRowControls": [.body: 4],
                    "SaveRowNotices": [.body: 2],
                ]
            )
        ]
    )

    static let addLibraryReleaseArtistTurns = TurnException(
        interaction: .releaseEditor(.addLibraryReleaseArtist),
        turns: 4,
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
                    "CommittedTextField": [.body: 32],
                    "MacAlbumArtistField": [.body: 4],
                    "MacAlbumPicker": [.body: 2],
                    "MacButton": [.body: 15],
                    "MacInlineField": [.body: 12],
                    "MacPopUpButton": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "MacStepper": [.body: 2],
                    "ReleaseEditControls": [.body: 5],
                    "ReleaseMetadataHeader": [.body: 2],
                    "SaveRowControls": [.body: 5],
                    "SaveRowNotices": [.body: 2],
                ]
            )
        ]
    )

    static let unlinkReleaseRecordsTurns = TurnException(
        interaction: .releaseEditor(.unlinkReleaseRecords),
        turns: 6,
        reason:
            "Unlink disables editing while the form changes, removes the records row, and enables editing again."
    )

    static let unlinkReleaseRecordsExceptions = exceptions(
        of: .releaseEditor(.unlinkReleaseRecords),
        [
            (
                "Unlink disables and re-enables the editor's controls. The head read removes the records row, which moves the sections below it.",
                [
                    "Artwork": [.body: 3],
                    "CardHeader": [.body: 4],
                    "CommittedTextField": [.body: 24],
                    "FilesSection": [.body: 3],
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "ImagesSection": [.body: 3],
                    "MacAlbumArtistField": [.body: 9],
                    "MacAlbumPicker": [.body: 2],
                    "MacButton": [.body: 45],
                    "MacFormHeading": [.body: 3],
                    "MacIdentifyBar": [.body: 3],
                    "MacImportTable": [.body: 3],
                    "MacImportTrackRow": [.body: 6],
                    "MacInlineField": [.body: 24],
                    "MacMenuOpener": [.body: 14],
                    "MacPopUpButton": [.body: 2],
                    "MacReleaseEditor": [.body: 3],
                    "MacReleaseFileRow": [.body: 6],
                    "MacReleaseFiles": [.body: 3],
                    "MacReleaseIdentity": [.body: 3],
                    "MacStepper": [.body: 2],
                    "PrimaryButtonStyle.Face": [.body: 7],
                    "RecordsSection": [.body: 3],
                    "ReleaseCoverWell": [.body: 3],
                    "ReleaseEditControls": [.body: 9],
                    "ReleaseEditorCardView": [.body: 3],
                    "ReleaseEditorView": [.body: 3],
                    "ReleaseMetadataHeader": [.body: 4],
                    "ReleaseMetadataTrackRow": [.body: 6],
                    "SaveRowControls": [.body: 9],
                    "SaveRowNotices": [.body: 4],
                    "SecondaryButtonStyle.Face": [.body: 21],
                    "TrackTableSection": [.body: 3],
                ]
            )
        ]
    )

    static let closeLibraryReleaseEditorExceptions = exceptions(
        of: .releaseEditor(.closeLibraryReleaseEditor),
        [
            (
                "The sheet's hosted content updates as the sheet detaches.",
                ["ModalHosted": [.body: 6]]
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
                    "CommittedTextField": [.body: 10],
                    "MacAlbumArtistField": [.body: 2],
                    "MacInlineField": [.body: 10],
                    "MacReleaseIdentity": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                ]
            )
        ]
    )

    static let openLibraryReleaseEditorTurns = TurnException(
        interaction: .releaseEditor(.openLibraryReleaseEditor),
        turns: 5,
        reason:
            "AppKit attaches the sheet while the editor receives the form and its separate live reads."
    )

    static let openLibraryReleaseEditorExceptions = exceptions(
        of: .releaseEditor(.openLibraryReleaseEditor),
        [
            (
                "The sheet's hosted content updates as the sheet attaches.",
                ["ModalHosted": [.body: 6]]
            ),
            (
                "The editor receives the form's parts in separate turns and installs its editable fields.",
                [
                    "CommittedTextField": [.body: 20],
                    "ReleaseEditorView": [.body: 8],
                ]
            ),
        ]
    )

    static let removeLibraryReleaseArtistTurns = TurnException(
        interaction: .releaseEditor(.removeLibraryReleaseArtist),
        turns: 6,
        reason:
            "The artist field and its popover lay out after the click, the changed credit read and the form's changed state."
    )

    static let removeLibraryReleaseArtistExceptions = exceptions(
        of: .releaseEditor(.removeLibraryReleaseArtist),
        [
            (
                "The field and dropdown update when the credit read changes. The shorter list repositions controls around the row that received the click.",
                [
                    "Artwork": [.body: 11],
                    "MacAlbumArtistField": [.body: 5],
                    "MacIconButton": [.body: 11],
                    "MacLibraryRow": [.body: 8],
                    "MacPeoplePicker": [.body: 3],
                    "MacPickList": [.body: 3],
                ]
            ),
            (
                "The editor replaces its form after the command. Its release fields receive the new form values and Cancel becomes enabled.",
                [
                    "CardHeader": [.body: 3],
                    "CommittedTextField": [.body: 15],
                    "DiscogsDetailsEditor": [.body: 2],
                    "MacButton": [.body: 34],
                    "MacFormHeading": [.body: 3],
                    "MacHairline": [.body: 2],
                    "MacInlineField": [.body: 15],
                    "MacMenuOpener": [.body: 10],
                    "MacReleaseFields": [.body: 2],
                    "MacReleaseIdentity": [.body: 3],
                    "MediaCountsEditor": [.body: 2],
                    "OptionalFactPicker": [.body: 4],
                    "ReleaseAreaPicker": [.body: 2],
                    "ReleaseCoverWell": [.body: 3],
                    "ReleaseEditControls": [.body: 7],
                    "ReleaseMetadataHeader": [.body: 3],
                    "SaveRowControls": [.body: 7],
                    "SaveRowNotices": [.body: 2],
                ]
            ),
        ]
    )
}
