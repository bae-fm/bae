import BaeKitViews

enum ImportListFold: Hashable {
    case collapseGroup
    case expandGroup
    case collapseAllGroups
    case expandAllGroups
}

enum ImportListInteraction: Hashable {
    case open
    case openMenu
    case chooseFoundFilter
    case showImported
    case showSkipped
    case showFound
    case changeOrder
    case search
    case fold(ImportListFold)
    case refreshFolder
    case removeFolder
    case showListFailureDetails
    case retryFailedList
    case selectAll
    case selectRow
    case selectNextRow
    case selectPreviousRow
    case commandClickRow
    case shiftClickRow
    case shiftArrowRow
    case skipSelection
    case identifySelection
    case importSelection
    case separateRow
    case revealBrokenRow
    case revealImportedRow
    case showRowInLibrary
    /// A row's *Clear metadata*, which asks first.
    case askToClearRowMetadata
    /// Yes to the question a row's *Clear metadata* asks.
    case clearRowMetadata
    /// A row's *Reveal in Finder*.
    case revealRow
    /// Two rows' *Skip*, asked for at once.
    case skipTwoRows
    /// A row's *Reveal in Finder* and *Import*, then the Library tab before
    /// core answers either.
    case leaveImportWhileRevealingAndImporting
    /// A row's *Skip* while the typed album title is one core refuses.
    case skipRowOverRefusedTitle
    /// Combine as one release on a folder's header, then the Library tab
    /// before core combines it.
    case leaveImportWhileCombining
    case showAllFound
    case showNeedsYouFound
    case showIdentifiedFound
    case showUnmatchedFound
    case showNotLookedUpFound
    /// *Import folder…* in the empty Import tab.
    case chooseImportFolder
    /// A folder picker that fails says so.
    case failFolderPicker
    /// A click on the filter row, beside the field.
    case pressFilterRow
    case clearFilter
    /// A double click on an imported release's row.
    case openImportedAlbum
    /// A navigation asks for a release of the list.
    case revealCandidate
    case openImportsPopover
    case cancelImports
    case openIdentifyingPopover
    case goToIdentifying
    case cancelIdentification
    case openScansPopover
}

enum ImportSettingsInteraction: Hashable {
    case enableAutomatic
    case disableAutomatic
    case changeDestination
}

extension WorkBudgets {
    static let goToIdentifyingTurns = TurnException(
        interaction: .importList(.goToIdentifying),
        turns: 3,
        reason:
            "The click starts the reveal, then the window lays out the revealed list and the selected folder's pane as core's answers arrive."
    )

    static let goToIdentifyingExceptions = exceptions(
        of: .importList(.goToIdentifying),
        [
            (
                "The split's pane part draws the selected folder's pane, then draws it again as the folder's reads answer.",
                ["SplitPart": [.body: 2]]
            )
        ]
    )

    static let showFoundImportTurns = TurnException(
        interaction: .importList(.showFound),
        turns: 3,
        reason:
            "The window lays out the selected tab, then the candidate rows and their count as the reads arrive."
    )

    static let showFoundImportExceptions = exceptions(
        of: .importList(.showFound),
        [
            (
                "The tabs and filter field update with the selected tab and the count that arrives with its rows.",
                [
                    "ImportListFilterField": [.body: 2],
                    "MacImportTabs": [.body: 2],
                ]
            )
        ]
    )

    static let skipImportSelectionTurns = TurnException(
        interaction: .importList(.skipSelection),
        turns: 8,
        reason:
            "The click starts the bulk action, then the window lays out the progress controls, the empty list, the tab counts and the replacement offer as their answers arrive."
    )

    static let identifyImportSelectionTurns = TurnException(
        interaction: .importList(.identifySelection),
        turns: 6,
        reason:
            "The click starts the bulk action, then the window lays out the progress controls and the pane's Stop button as their answers arrive."
    )

    static let importImportSelectionTurns = TurnException(
        interaction: .importList(.importSelection),
        turns: 6,
        reason:
            "The click starts the bulk action, then the window lays out the progress controls and the pane's Cancel button as their answers arrive."
    )

    static let skipImportSelectionExceptions = bulkSelectionExceptions(
        .skipSelection,
        "The pane updates as the action starts and finishes, and Restore replaces Skip after the selection read answers."
    )

    static let identifyImportSelectionExceptions = bulkSelectionExceptions(
        .identifySelection,
        "The pane updates as the action starts, and Stop identifying replaces Identify after the selection read answers."
    )

    static let importImportSelectionExceptions = bulkSelectionExceptions(
        .importSelection,
        "The pane updates as the action starts, and Cancel import replaces Import after the selection read answers."
    )

    /// The bulk pane's body runs, which measured the same in Skip, Identify
    /// and Import on the Found selection.
    private static func bulkSelectionExceptions(
        _ interaction: ImportListInteraction,
        _ reason: String
    ) -> [Exception] {
        exceptions(
            of: .importList(interaction),
            [
                (
                    reason,
                    [
                        "MacImportSeveral": [.body: 3],
                        "MacBulkActionRow": [.body: 6],
                        "MacBulkActionRowButtonStyle.Row": [.body: 3],
                        "MacImportBulk": [.body: 3],
                    ]
                )
            ]
        )
    }

    static let separateImportRowTurns = TurnException(
        interaction: .importList(.separateRow),
        turns: 3,
        reason:
            "The window closes the context menu, then lays out the new rows and the updated Skipped count as the list reads arrive."
    )

    static let separateImportRowExceptions = exceptions(
        of: .importList(.separateRow),
        [
            (
                "The tabs show the new rows' counts, in some runs from two answers.",
                ["MacImportTabs": [.body: 2]]
            )
        ]
    )

    static let showImportedRowExceptions = exceptions(
        of: .importList(.showRowInLibrary),
        [
            (
                "The grid draws the library's card, then opens the release's album on it.",
                ["MacAlbumGrid": [.body: 2]]
            )
        ]
    )

    static let showImportListFailureDetailsExceptions = exceptions(
        of: .importList(.showListFailureDetails),
        [
            (
                "Details draws pressed and then released.",
                ["MacBorderlessButtonStyle.Face": [.body: 2]]
            )
        ]
    )

    static let retryImportListTurns = TurnException(
        interaction: .importList(.retryFailedList),
        turns: 3,
        reason:
            "The window replaces the failure with the sidebar, then lays out the rows and their count as the reads arrive."
    )

    static let retryImportListExceptions = exceptions(
        of: .importList(.retryFailedList),
        [
            (
                "The list, filter field and tabs draw with no count, then with the count that arrives after the sidebar shows.",
                [
                    "ImportCandidateListSwitch": [.body: 2],
                    "ImportListFilterField": [.body: 2],
                    "MacImportTabs": [.body: 2],
                ]
            )
        ]
    )

    static let clearImportRowExceptions = rowPaneExceptions(.clearRowMetadata)
    static let skipTwoImportRowsExceptions = rowPaneExceptions(.skipTwoRows)

    /// The body runs of an action of a row that no one had selected, which
    /// selects it.
    private static func rowPaneExceptions(_ interaction: ImportListInteraction)
        -> [Exception]
    {
        exceptions(
            of: .importList(interaction),
            [
                (
                    "The window selects the row and lays out its folder's pane in place of the empty one.",
                    ["SplitPart": [.body: 2]]
                )
            ]
        )
    }

    static let commandClickImportTurns = importRangeTurns(.commandClickRow)
    static let shiftClickImportTurns = importRangeTurns(.shiftClickRow)
    static let shiftArrowImportTurns = importRangeTurns(.shiftArrowRow)

    private static func importRangeTurns(_ interaction: ImportListInteraction)
        -> TurnException
    {
        TurnException(
            interaction: .importList(interaction),
            turns: 3,
            reason:
                "The table highlights the added rows and the bulk pane replaces the selected folder's detail."
        )
    }

    static let selectImportRowTurns = TurnException(
        interaction: .importList(.selectRow),
        turns: 4,
        reason:
            "The click moves focus and highlights the row, then the split pane replaces its placeholder and lays out the folder detail."
    )

    static let selectNextImportRowTurns = TurnException(
        interaction: .importList(.selectNextRow),
        turns: 4,
        reason:
            "The table moves the highlight and the split pane lays out as the next folder's reads arrive, in some runs in a turn more."
    )

    static let selectImportRowExceptions = exceptions(
        of: .importList(.selectRow),
        [
            (
                "The sidebar and its controls update as the table takes the click and the window changes from the empty pane to the folder detail.",
                [
                    "SplitPart": [.body: 2]
                ]
            )
        ]
    )

    static let selectNextImportRowExceptions = exceptions(
        of: .importList(.selectNextRow),
        [
            (
                "The folder pane refreshes its folder line and card when the next folder's detail arrives.",
                [
                    "SplitPart": [.body: 2]
                ]
            )
        ]
    )

    static let selectAllImportsTurns = TurnException(
        interaction: .importList(.selectAll),
        turns: 3,
        reason:
            "The table highlights the loaded rows and the window lays out the bulk pane when the selection summary arrives."
    )

    static let refreshImportFolderTurns = TurnException(
        interaction: .importList(.refreshFolder),
        turns: 3,
        reason:
            "The window lays out as the menu closes, the refresh starts, and the folder's status arrives."
    )

    static let refreshImportFolderExceptions = exceptions(
        of: .importList(.refreshFolder),
        [
            (
                "The controls update when the scan status arrives, and the menu updates when Refresh becomes available again.",
                [
                    "CandidateListMenu": [.body: 3],
                    "ImportListControls": [.body: 2],
                ]
            )
        ]
    )

    static let collapseImportGroupTurns = TurnException(
        interaction: .importList(.fold(.collapseGroup)),
        turns: 4,
        reason:
            "The window lays out the folded header and the rows that remain. The screen can then lay out its root once more, alone, in a turn of its own."
    )

    static let expandImportGroupTurns = TurnException(
        interaction: .importList(.fold(.expandGroup)),
        turns: 4,
        reason:
            "The window lays out the pressed header, then the open header and its members as the list answers. The screen can then lay out its root once more, alone, in a turn of its own."
    )

    static let expandImportGroupsTurns = TurnException(
        interaction: .importList(.fold(.expandAllGroups)),
        turns: 3,
        reason:
            "The window lays out as the menu closes and as the members arrive. The screen can then lay out its root once more, alone, in a turn of its own."
    )

    static let expandImportGroupExceptions = exceptions(
        of: .importList(.fold(.expandGroup)),
        [
            (
                "The filter controls update as the folder's members return to the list.",
                [
                    "CandidateListMenu": [.body: 2],
                    "IdentificationProgressSlot": [.body: 2],
                    "ImportListControls": [.body: 2],
                    "MacImportFilterRow": [.body: 2],
                ]
            )
        ]
    )
    static let expandImportGroupsExceptions = exceptions(
        of: .importList(.fold(.expandAllGroups)),
        [
            (
                "The filter row updates as the folders' members return to the list.",
                ["MacImportFilterRow": [.body: 2]]
            )
        ]
    )

    static let collapseImportGroupsTurns = TurnException(
        interaction: .importList(.fold(.collapseAllGroups)),
        turns: 3,
        reason:
            "The window lays out as the menu closes and as the folded rows arrive."
    )

    static let showImportedBudget = emptyImportTab(
        .showImported,
        listBodies: 2
    )
    static let showSkippedBudget = emptyImportTab(.showSkipped, listBodies: 2)

    private static func emptyImportTab(
        _ tab: ImportListInteraction,
        listBodies: Int
    ) -> (turns: TurnException, views: [Exception]) {
        let interaction = Interaction.importList(tab)
        return (
            TurnException(
                interaction: interaction,
                turns: 4,
                reason:
                    "The window lays out the selected tab and updates the sidebar as its list and count arrive."
            ),
            exceptions(
                of: interaction,
                [
                    (
                        "The sidebar replaces Found's table with the empty list.",
                        ["ImportCandidateListSwitch": [.body: listBodies]]
                    ),
                    (
                        "The tabs, filter field and menu controls update as the chosen tab changes and the replacement reads answer.",
                        [
                            "CandidateListMenu": [.body: 2],
                            "IdentificationProgressSlot": [.body: 2],
                            "ImportListControls": [.body: 2],
                            "ImportListFilterField": [.body: 3],
                            "MacImportFilterRow": [.body: 2],
                            "MacImportSidebar": [.body: 2],
                            "MacImportTabs": [.body: 3],
                        ]
                    ),
                ]
            )
        )
    }

    static let openImportExceptions = exceptions(
        of: .importList(.open),
        [
            (
                "The title bar and filter controls update as Import replaces the library and the window places its controls.",
                [
                    "CandidateListMenu": [.body: 2],
                    "IdentificationProgressSlot": [.body: 2],
                    "ImportListControls": [.body: 2],
                    "MacImportFilterRow": [.body: 2],
                    "MacTitleBar": [.body: 2],
                ]
            )
        ]
    )

    static let importSearchTurns = TurnException(
        interaction: .importList(.search),
        turns: 5,
        reason:
            "The window lays out the edited field and clears its placeholder, then lays out the narrowed count and rows. The screen can then lay out its root once more, alone, in a turn of its own."
    )

    static let importSearchExceptions = exceptions(
        of: .importList(.search),
        [
            (
                "The sidebar redraws as the typed text changes and as the narrowed count and rows arrive.",
                [
                    "CandidateListMenu": [.body: 2],
                    "IdentificationProgressSlot": [.body: 2],
                    "ImportCandidateListSwitch": [.body: 2],
                    "ImportListControls": [.body: 2],
                    "ImportListFilterField": [.body: 2],
                    "MacImportFilterRow": [.body: 2],
                    "MacImportTabs": [.body: 2],
                ]
            )
        ]
    )

    static let clearImportFilterExceptions = exceptions(
        of: .importList(.clearFilter),
        [
            (
                "The filter field and the tabs update as the text goes and as the whole list's count and rows arrive.",
                [
                    "ImportListFilterField": [.body: 2],
                    "MacImportTabs": [.body: 2],
                ]
            )
        ]
    )

    static let revealImportCandidateExceptions = exceptions(
        of: .importList(.revealCandidate),
        [
            (
                "A reveal reads a new list at the row and shows it in place of the one on screen, so the sidebar and its controls, which read the list, update, and again as the row is selected.",
                [
                    "CandidateListMenu": [.body: 2],
                    "IdentificationProgressSlot": [.body: 2],
                    "ImportCandidateListSwitch": [.body: 3],
                    "ImportListControls": [.body: 2],
                    "ImportListFilterField": [.body: 3],
                    "ImportSidebarList": [.body: 2],
                    "MacImportFilterRow": [.body: 2],
                    "MacImportSidebar": [.body: 2],
                    "MacImportSidebarContainer": [.body: 2],
                    "MacImportTabs": [.body: 3],
                ]
            )
        ]
    )

    static let importSortTurns = TurnException(
        interaction: .importList(.changeOrder),
        turns: 4,
        reason:
            "The window lays out as the menu closes, the order changes, the rows arrive and the table restores its scroll position."
    )

    static let openImportListMenuExceptions = exceptions(
        of: .importList(.openMenu),
        [
            (
                "The filter row and its controls update as the menu receives the click and takes focus.",
                [
                    "CandidateListMenu": [.body: 3],
                    "IdentificationProgressSlot": [.body: 3],
                    "ImportListControls": [.body: 3],
                    "MacImportFilterRow": [.body: 3],
                ]
            )
        ]
    )

    /// Each Found filter, with the turns its repeats lay the window out in.
    private static let foundEntryInteractions:
        [(interaction: ImportListInteraction, turns: Int)] = [
            (.chooseFoundFilter, 4), (.showAllFound, 4),
            (.showNeedsYouFound, 4), (.showIdentifiedFound, 4),
            (.showUnmatchedFound, 4), (.showNotLookedUpFound, 4),
        ]

    static let filterFoundImportsTurns = foundEntryInteractions.map {
        TurnException(
            interaction: .importList($0.interaction),
            turns: $0.turns,
            reason:
                "The window lays out as the menu closes, the filter changes and the replacement list appears. The screen can then lay out its root once more, alone, in a turn of its own."
        )
    }

    static let filterFoundImportsExceptions = foundEntryInteractions.flatMap {
        exceptions(
            of: .importList($0.interaction),
            [
                (
                    "The filter field updates when the filter changes and when the new count arrives.",
                    ["ImportListFilterField": [.body: 2]]
                )
            ]
        )
    }
}
