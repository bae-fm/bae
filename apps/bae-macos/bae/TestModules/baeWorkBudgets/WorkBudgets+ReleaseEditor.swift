import BaeKitViews

/// Actions the person can take in a library release's editor.
enum ReleaseEditorInteraction: Hashable, Sendable {
    /// Edit… opens the library release's form.
    case openLibraryReleaseEditor
    /// Remove drops a credit from the artist field and its open dropdown.
    case removeLibraryReleaseArtist
    /// A row of the artist dropdown credits a person: a found one, or the
    /// typed name.
    case addLibraryReleaseArtist
    /// A suggested person's row credits them in place of a new one.
    case creditSuggestedPerson
    /// A click on Discogs' notice under the catalogs' people opens its search
    /// page.
    case openCatalogPeopleDiscogsNotice
    /// The artist dropdown's loading row gives way to the line that says
    /// MusicBrainz is busy.
    case showCatalogPeopleBusy
    /// The loading row takes the busy line's place again.
    case hideCatalogPeopleBusy
    /// Details in the artist dropdown opens why the catalogs' read failed.
    case openArtistCatalogsFailureDetails
    /// Details in the album picker opens why its search failed.
    case openAlbumSearchFailureDetails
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
    /// Save sends nothing when core refuses a field's text.
    case refuseSaveOverRefusedField
    /// Save refuses a cleared form with an empty album title.
    case refuseToSaveClearedRelease
    /// Save that the library's close ends.
    case endReleaseSaveByClose
    /// The Metadata confirmation's clear, which the library's close ends.
    case endReleaseClearByClose
    /// Save, then Close, then core refuses the save.
    case closeReleaseEditorWhileSaving
    /// Two texts in one label field, then Save, before the first one's list.
    case saveOverAReplacedLabelList
    /// Add label twice, then Save, where core refuses the first list.
    case saveAfterARefusedLabelList
    /// Use as cover, then the sheets close, then core refuses the cover.
    case closeCoverPickerWhileSaving
    /// Change cover opens again while an earlier pick still saves, and **Use
    /// as cover** waits for that save.
    case pickCoverWhileAnEarlierPickSaves
    /// Save shows the stale-release error and keeps the edited form open.
    case refuseStaleReleaseSave
    /// Save while core refuses the second of two typed track titles.
    case refuseSaveOverRefusedTrackTitle
    /// The album pop-up files the release under a new album after Save.
    case pickNewAlbumForRelease
    /// Choosing a search result files the release under the library album.
    case pickExistingAlbumForRelease
    /// The album pop-up files the release under its records' album again.
    case pickReleasesAlbumAgain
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
    /// Return on the text of a label row that the form no longer has.
    case refuseGoneReleaseLabel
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
    /// The Discogs data notice under the records opens the page with the data.
    case openDiscogsNotice
    /// The Metadata confirmation applies what the release's files say.
    case resetReleaseToFileMetadata
    /// Reset keeps the form and shows the error for an unavailable original.
    case refuseToResetReleaseFileTags
    /// The Metadata confirmation clears the release's fields.
    case clearReleaseMetadata
    /// Return commits the track's title and keeps its audio assignment.
    case editReleaseTrackTitle
    /// Save pressed before a changed track title reaches its row goes to core
    /// once the row shows the title.
    case saveBeforeTrackTitleRow
    /// Save pressed while the wait for the track rows has not answered goes
    /// to core once the wait fails, and the editor shows the failure.
    case saveAfterFailedTrackTitleWait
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
    /// A press on the artist field of a track that a save adds opens nothing.
    case pressAddedTrackArtist
    /// The CUE picker shows the reason it refuses a file and leaves the binding alone.
    case refuseCueAudioFile
    /// Return in the search form searches the catalog and lists the releases
    /// it finds.
    case searchCatalog
    /// Automatic opens the search and asks core to identify the release from
    /// its files.
    case identifyReleaseAutomatically
    /// Back closes the search and shows the release summary again.
    case leaveReleaseSearch
    /// A pressing in the search's results applies its release to the form.
    case pickReleasePressing
    /// A document that can't be read leaves the editor as it was, under an
    /// alert that says why.
    case refuseEditorDocument
    /// Core refuses a label's removal; text then typed in another label's row
    /// goes to that label after the last row leaves the list.
    case typeInALabelAfterARefusedRemoval
    /// The accepted save that deletes track data fails, and the editor keeps
    /// the edited form.
    case refuseSaveDroppingTrackData
    /// Search opens on the releases an earlier search found.
    case openSearchOnEarlierResults
    /// Find release… closes the cover picker and shows the search.
    case findReleaseFromCover
    /// Close dismisses the editor while it applies a pressing.
    case closeReleaseEditorWhileApplying
    /// MusicBrainz starts to keep the apply's read waiting, which the line
    /// under the action row says.
    case showReleaseApplyBusy
    /// MusicBrainz starts to keep the save's lookup waiting, which the line
    /// under the action row says, and Cancel turns on to stop the save.
    case showReleaseSaveBusy
    /// Cancel stops the save that waits, and the editor keeps the changes.
    case stopWaitingReleaseSave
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
    /// A double-click on the lightbox's picture zooms it about that point.
    case doubleClickEditorLightbox
    /// A double-click on the lightbox's zoomed picture fits it again.
    case doubleClickZoomedEditorLightbox
    case closeEditorLightbox
    /// A document in Files opens its text in the viewer.
    case readEditorDocument
    case closeEditorDocument
}

extension WorkBudgets {
    static let releaseEditorTurnExceptions: [TurnException] = [
        openLibraryReleaseEditorTurns,
        openEditorCoverPickerTurns,
        openImageInEditorTurns,
        clearReleaseMetadataTurns,
        resetReleaseToFileMetadataTurns,
        changeCoverInEditorTurns,
        closeCoverPickerWhileSavingTurns,
        rebindReleaseCueFileTurns,
        ignoreReleaseCueSheetTurns,
        searchCatalogTurns,
        openSearchOnEarlierResultsTurns,
        typeInALabelAfterARefusedRemovalTurns,
        identifyReleaseAutomaticallyTurns,
        pickReleasePressingTurns,
        refuseSaveOverRefusedTrackTitleTurns,
        saveAfterARefusedLabelListTurns,
    ]

    static let releaseEditorExceptions: [[Exception]] = [
        openLibraryReleaseEditorExceptions,
        removeLibraryReleaseArtistExceptions,
        addLibraryReleaseArtistExceptions,
        showCatalogPeopleBusyExceptions,
        hideCatalogPeopleBusyExceptions,
        openArtistCatalogsFailureDetailsExceptions,
        openAlbumSearchFailureDetailsExceptions,
        creditSuggestedPersonExceptions,
        refuseSaveOverRefusedFieldExceptions,
        pickReleasesAlbumAgainExceptions,
        addReleaseTrackArtistExceptions,
        searchCatalogExceptions,
        openSearchOnEarlierResultsExceptions,
        typeInALabelAfterARefusedRemovalExceptions,
        refuseSaveDroppingTrackDataExceptions,
        identifyReleaseAutomaticallyExceptions,
        pickReleasePressingExceptions,
        cancelLibraryReleaseEditsExceptions,
        saveLibraryReleaseEditExceptions,
        saveBeforeTrackTitleRowExceptions,
        saveAfterFailedTrackTitleWaitExceptions,
        closeReleaseEditorWhileSavingExceptions,
        saveOverAReplacedLabelListExceptions,
        saveAfterARefusedLabelListExceptions,
        closeCoverPickerWhileSavingExceptions,
        editReleaseAlbumTitleExceptions,
        askToDropReleaseTrackDataExceptions,
        unlinkReleaseRecordsExceptions,
        pickNewAlbumForReleaseExceptions,
        addReleaseMediumExceptions,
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
        acceptDropReleaseTrackDataExceptions,
        resetReleaseToFileMetadataExceptions,
        clearReleaseMetadataExceptions,
        changeCoverInEditorExceptions,
        setReleaseCountryExceptions,
        setReleasePackagingExceptions,
        addReleaseDiscogsDetailExceptions,
        moveReleaseCueSheetExceptions,
        rebindReleaseCueFileExceptions,
        ignoreReleaseCueSheetExceptions,
        endReleaseSaveByCloseExceptions,
        endReleaseClearByCloseExceptions,
        refuseToSaveClearedReleaseExceptions,
        refuseToResetReleaseFileTagsExceptions,
        refuseStaleReleaseSaveExceptions,
        refuseSaveOverRefusedTrackTitleExceptions,
        editReleaseLabelExceptions,
        editReleaseBarcodeExceptions,
        editReleaseAlbumYearExceptions,
        editReleasePressingYearExceptions,
        setReleaseStatusExceptions,
        pickExistingAlbumForReleaseExceptions,
    ]
}

extension WorkBudgets {

    static let showCatalogPeopleBusyExceptions = exceptions(
        of: .releaseEditor(.showCatalogPeopleBusy),
        [
            (
                "The dropdown's list runs for the busy line and again as the line's height sizes it",
                ["ContentSizedScrollView": [.body: 2]]
            )
        ]
    )

    static let hideCatalogPeopleBusyExceptions = exceptions(
        of: .releaseEditor(.hideCatalogPeopleBusy),
        [
            (
                "The dropdown's list runs for the loading row and again as the row's height sizes it",
                ["ContentSizedScrollView": [.body: 2]]
            )
        ]
    )

    static let moveReleaseCueSheetExceptions = exceptions(
        of: .releaseEditor(.moveReleaseCueSheet),
        [
            (
                "The editor disables its controls while the place changes and enables them once the form answers. The rows under Disc 2 arrive in the same turn as one of those changes or in a turn of their own.",
                [
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "MacButton": [.body: 13],
                    "MacInlineField": [.body: 20],
                    "ReleaseEditControls": [.body: 7],
                    "SaveRowControls": [.body: 7],
                    "SaveRowNotices": [.body: 3],
                ]
            )
        ]
    )

    static let rebindReleaseCueFileTurns = TurnException(
        interaction: .releaseEditor(.rebindReleaseCueFile),
        turns: 4,
        reason:
            "The editor disables its controls while the binding changes. The new caption and the old audio's Files row arrive separately."
    )

    static let rebindReleaseCueFileExceptions = exceptions(
        of: .releaseEditor(.rebindReleaseCueFile),
        [
            (
                "The editor disables its controls while the binding changes. The new caption and the old audio's Files row arrive separately.",
                [
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "MacButton": [.body: 18],
                    "MacInlineField": [.body: 20],
                    "ReleaseEditControls": [.body: 8],
                    "SaveRowControls": [.body: 8],
                    "SaveRowNotices": [.body: 3],
                ]
            )
        ]
    )

    static let ignoreReleaseCueSheetTurns = TurnException(
        interaction: .releaseEditor(.ignoreReleaseCueSheet),
        turns: 4,
        reason:
            "The editor disables its controls while the sheet moves to Files and its replacement track appears."
    )

    static let ignoreReleaseCueSheetExceptions = exceptions(
        of: .releaseEditor(.ignoreReleaseCueSheet),
        [
            (
                "The editor disables its controls while the sheet moves to Files and the whole-file track replaces the old rows with its own controls.",
                [
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "MacButton": [.body: 18],
                    "MacInlineField": [.body: 21],
                    "ReleaseEditControls": [.body: 8],
                    "SaveRowControls": [.body: 8],
                    "SaveRowNotices": [.body: 3],
                ]
            )
        ]
    )

    static let addReleaseTrackArtistExceptions = exceptions(
        of: .releaseEditor(.addReleaseTrackArtist),
        [
            (
                "The track's artist field closes the box it draws while its picker is open, then shows the explicit credit.",
                [
                    "MacAlbumArtistField": [.body: 2]
                ]
            )
        ]
    )

    static let searchCatalogTurns = TurnException(
        interaction: .releaseEditor(.searchCatalog),
        turns: 4,
        reason:
            "The search's head, sources and cards reach the pane as three reads."
    )

    static let identifyReleaseAutomaticallyTurns = TurnException(
        interaction: .releaseEditor(.identifyReleaseAutomatically),
        turns: 4,
        reason:
            "The search opens, then its runtime read answers, and the Automatic section follows the run's state."
    )

    static let identifyReleaseAutomaticallyExceptions = exceptions(
        of: .releaseEditor(.identifyReleaseAutomatically),
        [
            (
                "The pane runs as the search opens, then again when its runtime read answers.",
                [
                    "CandidateRuntimeReader": [.body: 2],
                    "FindOnlineAutomaticSection": [.body: 2],
                    "MacFindOnline": [.body: 2],
                    "MacFindOnlineContainer": [.body: 2],
                ]
            )
        ]
    )

    static let pickReleasePressingTurns = TurnException(
        interaction: .releaseEditor(.pickReleasePressing),
        turns: 6,
        reason:
            "The search closes, the form disables its controls while the apply runs, and each part of the form (summary, fields, artists, tracks) reads the applied values."
    )

    static let pickReleasePressingExceptions = exceptions(
        of: .releaseEditor(.pickReleasePressing),
        [
            (
                "The form's fields run for the closing search, the disabled controls and the applied values; the Save row runs for each of those changes.",
                [
                    "MacInlineField": [.body: 21],
                    "MacButton": [.body: 34],
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "MacIconButton": [.body: 7],
                    "ReleaseEditControls": [.body: 9],
                    "SaveRowControls": [.body: 9],
                    "SaveRowNotices": [.body: 3],
                ]
            ),
            (
                "The summary reads the applied album, artists and title after the apply returns. The card returns as the search closes, so the album title and year fields run as new views, and the title field runs again as the applied title replaces the form's.",
                [
                    "ReleaseTextField": [.body: 9],
                    "CardHeader": [.body: 3],
                    "CommittedTextField": [.body: 9],
                    "MacAlbumArtistField": [.body: 4],
                    "MacReleaseFields": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                    "SubscriptionReader": [.body: 2],
                ]
            ),
        ]
    )

    static let openSearchOnEarlierResultsTurns = TurnException(
        interaction: .releaseEditor(.openSearchOnEarlierResults),
        turns: 4,
        reason:
            "The search pane lays out as it opens, and as the earlier search's rows reach it."
    )

    static let openSearchOnEarlierResultsExceptions = exceptions(
        of: .releaseEditor(.openSearchOnEarlierResults),
        [
            (
                "The search pane runs as it opens, and again as the earlier search's rows reach it.",
                [
                    "CandidateRuntimeReader": [.body: 2],
                    "MacFindOnline": [.body: 2],
                    "MacFindOnlineContainer": [.body: 2],
                ]
            )
        ]
    )

    static let searchCatalogExceptions = exceptions(
        of: .releaseEditor(.searchCatalog),
        [
            (
                "The pane runs as the form starts the search, then once for each of the search's three reads (head, sources, cards), which it reads as one value.",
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

    static let editReleaseAlbumYearExceptions = exceptions(
        of: .releaseEditor(.editReleaseAlbumYear),
        [
            (
                "The new year changes the identity's inline field and refreshes the release fields alongside it.",
                [
                    "CardHeader": [.body: 2]
                ]
            )
        ]
    )

    static let pickExistingAlbumForReleaseExceptions = exceptions(
        of: .releaseEditor(.pickExistingAlbumForRelease),
        [
            (
                "The picker closes and the editor disables its controls. The album pop-up measures the chosen album's title and credit line, and the editor enables its controls again. AppKit can return focus to the editor in a separate pass.",
                [
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "MacAlbumPicker": [.body: 2],
                    "MacButton": [.body: 11],
                    "MacInlineField": [.body: 20],
                    "MacPopUpButton": [.body: 2],
                    "ReleaseEditControls": [.body: 7],
                    "SaveRowControls": [.body: 7],
                    "SaveRowNotices": [.body: 3],
                ]
            )
        ]
    )

    static let pickNewAlbumForReleaseExceptions = exceptions(
        of: .releaseEditor(.pickNewAlbumForRelease),
        [
            (
                "The editor disables its controls while the form changes and updates the album pop-up when the filed-album read answers.",
                [
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "MacButton": [.body: 11],
                    "MacInlineField": [.body: 20],
                    "ReleaseEditControls": [.body: 7],
                    "SaveRowControls": [.body: 7],
                    "SaveRowNotices": [.body: 3],
                ]
            )
        ]
    )

    static let addLibraryReleaseArtistExceptions = exceptions(
        of: .releaseEditor(.addLibraryReleaseArtist),
        [
            (
                "The dropdown closes as the new credit reaches the field and the changed form enables Cancel. The artist field draws its box while its dropdown is open, so it runs once more as the dropdown closes.",
                [
                    "CardHeader": [.body: 3],
                    "MacAlbumArtistField": [.body: 3],
                    "MacReleaseIdentity": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                ]
            )
        ]
    )

    static let unlinkReleaseRecordsExceptions = exceptions(
        of: .releaseEditor(.unlinkReleaseRecords),
        [
            (
                "Unlink disables and re-enables the editor's controls. The head read removes the records row, which moves the sections below it.",
                [
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    // Repeats count from 9 to 11.
                    "MacButton": [.body: 11],
                    "MacInlineField": [.body: 20],
                    "ReleaseEditControls": [.body: 7],
                    "SaveRowControls": [.body: 7],
                    "SaveRowNotices": [.body: 3],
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
                    "CardHeader": [.body: 2]
                ]
            )
        ]
    )

    static let refuseSaveOverRefusedTrackTitleTurns = TurnException(
        interaction: .releaseEditor(.refuseSaveOverRefusedTrackTitle),
        turns: 3,
        reason:
            "The window lays out the disabled editor, then the enabled one and the error row's refusal."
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
                    "ReleaseEditorView": [.body: 8]
                ]
            )
        ]
    )

    static let openArtistCatalogsFailureDetailsExceptions = exceptions(
        of: .releaseEditor(.openArtistCatalogsFailureDetails),
        [
            (
                "the Details button redraws for its pressed state and release",
                [
                    "MacBorderlessButtonStyle.Face": [.body: 2]
                ]
            )
        ]
    )
    static let openAlbumSearchFailureDetailsExceptions = exceptions(
        of: .releaseEditor(.openAlbumSearchFailureDetails),
        [
            (
                "the Details button redraws for its pressed state and release",
                [
                    "MacBorderlessButtonStyle.Face": [.body: 2]
                ]
            )
        ]
    )

    static let creditSuggestedPersonExceptions = exceptions(
        of: .releaseEditor(.creditSuggestedPerson),
        [
            (
                "The dropdown closes as the replacing person reaches the field and the changed form enables Cancel.",
                [
                    "CardHeader": [.body: 2],
                    "MacAlbumArtistField": [.body: 2],
                ]
            )
        ]
    )

    static let refuseSaveOverRefusedFieldExceptions = exceptions(
        of: .releaseEditor(.refuseSaveOverRefusedField),
        [
            (
                "Save takes the focus from the title and disables the editor while it sends the title, and the editor enables again with the refusal in the error row.",
                [
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "MacButton": [.body: 10],
                    "MacInlineField": [.body: 20],
                    "ReleaseEditControls": [.body: 5],
                    "SaveRowControls": [.body: 5],
                    "SaveRowNotices": [.body: 3],
                ]
            )
        ]
    )

    static let pickReleasesAlbumAgainExceptions = exceptions(
        of: .releaseEditor(.pickReleasesAlbumAgain),
        [
            (
                "The editor disables its controls while the form changes and updates the album pop-up when the filed-album read answers. Each inline field runs as the editor disables and enables.",
                [
                    "IconHoverButtonStyle.Hovering": [.body: 8],
                    "MacButton": [.body: 11],
                    "MacInlineField": [.body: 20],
                    "ReleaseEditControls": [.body: 7],
                    "SaveRowControls": [.body: 7],
                    "SaveRowNotices": [.body: 3],
                ]
            )
        ]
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
                    "MacReleaseIdentity": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                ]
            ),
        ]
    )
}
