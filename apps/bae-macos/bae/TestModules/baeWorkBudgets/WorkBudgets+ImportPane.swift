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
    /// Use as cover in Change cover makes the picture the draft's cover.
    case changeCover
    /// Import starts the import, and the pane shows its progress.
    case startImport
}

extension WorkBudgets {
    static let importPaneTurnExceptions: [TurnException] = [
        identifyImportFolderTurns,
        searchImportFolderTurns,
        pickImportPressingTurns,
        editImportAlbumTitleTurns,
        changeImportCoverTurns,
        startImportTurns,
    ]

    static let importPaneExceptions: [[Exception]] = [
        identifyImportFolderExceptions,
        searchImportFolderExceptions,
        pickImportPressingExceptions,
        changeImportCoverExceptions,
    ]
}

extension WorkBudgets {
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
            "The picked row shows the catalog read it waits on, the search closes as the apply returns, and the draft's card reads the picked title when the summary answers."
    )

    static let pickImportPressingExceptions = exceptions(
        of: .importPane(.pickPressing),
        [
            (
                "The picked row shows the catalog read it waits on and the apply's step, then the search closes as the apply returns.",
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
                ]
            ),
            (
                "The pane shows the apply's step, then the draft's card as the search closes, then the picked album title when the summary answers.",
                [
                    "CardHeader": [.body: 2],
                    "ImportMappingPane": [.body: 3],
                    "MacReleaseEditor": [.body: 3],
                    "MacReleaseFields": [.body: 2],
                    "MacReleaseIdentity": [.body: 2],
                    "ReleaseEditorCardView": [.body: 2],
                    "ReleaseMetadataHeader": [.body: 2],
                    "SplitPart": [.body: 3],
                ]
            ),
            (
                "These views run with each of the pane's three changes, though most of the runs show no change: the pane hands them closures that SwiftUI cannot compare, so each pane run reruns them.",
                [
                    "Artwork": [.body: 2],
                    "CommittedTextField": [.body: 10],
                    "FilesSection": [.body: 3],
                    "ImagesSection": [.body: 3],
                    "ImportCommitRow": [.body: 2],
                    "ImportConfirmationBanners": [.body: 2],
                    "ImportConfirmationCardAction": [.body: 2],
                    "MacAlbumArtistField": [.body: 2],
                    "MacButton": [.body: 15],
                    "MacIdentifyBar": [.body: 2],
                    "MacImportFolderLine": [.body: 3],
                    "MacInlineField": [.body: 6],
                    "MacMenuOpener": [.body: 7],
                    "RecordsSection": [.body: 2],
                    "ReleaseCoverWell": [.body: 2],
                    "SubscriptionReader": [.body: 3],
                    "TrackTableSection": [.body: 3],
                ]
            ),
        ]
    )

    static let changeImportCoverTurns = TurnException(
        interaction: .importPane(.changeCover),
        turns: 7,
        reason:
            "The cover picker shows the write in progress and closes, and the pane receives and loads the new cover. As the picker closes, the window becomes key again and the sheet ends, and SwiftUI updates the window for the two in one turn of the main run loop or in two."
    )

    static let changeImportCoverExceptions = exceptions(
        of: .importPane(.changeCover),
        [
            (
                "The cover picker shows the write in progress and closes, and the new cover loads.",
                [
                    "Artwork": [.body: 9],
                    "CoverSheetView": [.body: 2],
                    "MacButton": [.body: 7],
                    "MacCoverGallery": [.body: 2],
                    "MacCoverPreview": [.body: 2],
                    "MacCoverTile": [.body: 4],
                    "MacModalHeader": [.body: 2],
                ]
            ),
            (
                "As the picker closes, the window becomes key again and the sheet ends, and each changes the window's environment. The import list's split hands its two sides new root views at each change, and the sidebar and the pane hold bindings made of closures, which SwiftUI counts as changed at each change of their window's environment, so these views run at each of the two though they show no change; the pane's third run shows the new cover. The search field runs a second time for the focus the picker takes.",
                [
                    "CandidateListMenu": [.body: 2],
                    "IdentificationProgressSlot": [.body: 2],
                    "ImportListControls": [.body: 2],
                    "ImportListFilterField": [.body: 2],
                    "ImportMappingPane": [.body: 3],
                    "MacImportFilterRow": [.body: 2],
                    "MacImportSidebar": [.body: 2],
                    "MacImportTabs": [.body: 2],
                    "MacSearchField": [.body: 2],
                    "ModalHosted": [.body: 6],
                ]
            ),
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
}
