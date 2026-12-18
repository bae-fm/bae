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
    case selectAll
    case selectRow
    case selectNextRow
    case commandClickRow
    case shiftClickRow
    case shiftArrowRow
    case skipSelection
    case separateRow
    case showAllFound
    case showNeedsYouFound
    case showIdentifiedFound
    case showUnmatchedFound
    case showNotLookedUpFound
}

enum ImportSettingsInteraction: Hashable {
    case enableAutomatic
    case disableAutomatic
    case changeDestination
}

extension WorkBudgets {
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
        turns: 10,
        reason:
            "The click starts the bulk action, then the window lays out the progress controls, the empty list, the tab counts and the replacement offer as their answers arrive."
    )

    static let skipImportSelectionExceptions = exceptions(
        of: .importList(.skipSelection),
        [
            (
                "The pane updates as the action starts and finishes, and Restore replaces Skip after the selection read answers.",
                [
                    "ImportCandidateBulkSelectionCard": [.body: 3],
                    "MacBulkActionRow": [.body: 6],
                    "MacBulkActionRowButtonStyle.Row": [.body: 3],
                    "MacImportBulk": [.body: 3],
                ]
            )
        ]
    )

    static let separateImportRowTurns = TurnException(
        interaction: .importList(.separateRow),
        turns: 6,
        reason:
            "The window closes the context menu, then lays out the new rows and the updated Skipped count as the list reads arrive."
    )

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

    static let commandClickImportExceptions = importRangeExceptions(
        .commandClickRow
    )
    static let shiftClickImportExceptions = importRangeExceptions(
        .shiftClickRow
    )
    static let shiftArrowImportExceptions = importRangeExceptions(
        .shiftArrowRow
    )

    private static func importRangeExceptions(
        _ interaction: ImportListInteraction
    ) -> [Exception] {
        exceptions(
            of: .importList(interaction),
            [
                (
                    "The import window updates its selection and clears the previous folder's detail.",
                    ["MacImportWindow": [.body: 2]]
                )
            ]
        )
    }

    static let selectImportRowTurns = TurnException(
        interaction: .importList(.selectRow),
        turns: 5,
        reason:
            "The click moves focus and highlights the row, then the split pane replaces its placeholder and lays out the folder detail."
    )

    static let selectNextImportRowTurns = TurnException(
        interaction: .importList(.selectNextRow),
        turns: 3,
        reason:
            "The table moves the highlight and the split pane lays out as the next folder's reads arrive."
    )

    static let selectImportRowExceptions = exceptions(
        of: .importList(.selectRow),
        [
            (
                "The sidebar and its controls update as the table takes the click and the window changes from the empty pane to the folder detail.",
                [
                    "CandidateListMenu": [.body: 2],
                    "IdentificationProgressSlot": [.body: 2],
                    "ImportListControls": [.body: 2],
                    "ImportListFilterField": [.body: 2],
                    "MacImportFilterRow": [.body: 2],
                    "MacImportSidebar": [.body: 2],
                    "MacImportTabs": [.body: 2],
                    "MacImportWindow": [.body: 2],
                    "MacSearchField": [.body: 3],
                    "ModalHosted": [.body: 9],
                    "SplitPart": [.body: 5],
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
                    "InvalidCandidatePane": [.body: 2],
                    "MacImportFolderLine": [.body: 2],
                    "MacInvalidCandidateCard": [.body: 2],
                    "SplitPart": [.body: 2],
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

    static let selectAllImportsExceptions = exceptions(
        of: .importList(.selectAll),
        [
            (
                "The split pane changes content and lays out the bulk card for the selected rows.",
                [
                    "ImportCandidateBulkSelectionCard": [.body: 2],
                    "MacImportBulk": [.body: 2],
                    "SplitPart": [.body: 2],
                ]
            )
        ]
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

    static let expandImportGroupExceptions = importGroupExpansion(
        .fold(.expandGroup)
    )
    static let expandImportGroupsExceptions = importGroupExpansion(
        .fold(.expandAllGroups)
    )

    private static func importGroupExpansion(
        _ interaction: ImportListInteraction
    ) -> [Exception] {
        exceptions(
            of: .importList(interaction),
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
    }

    static let collapseImportGroupsTurns = TurnException(
        interaction: .importList(.fold(.collapseAllGroups)),
        turns: 3,
        reason:
            "The window lays out as the menu closes and as the folded rows arrive."
    )

    static let showImportedBudget = emptyImportTab(
        .showImported,
        listBodies: 3
    )
    static let showSkippedBudget = emptyImportTab(.showSkipped, listBodies: 2)

    private static func emptyImportTab(
        _ tab: ImportListInteraction,
        listBodies: Int
    ) -> (turns: TurnException, views: [Exception]) {
        let interaction = Interaction.importList(tab)
        var listViews: [String: [ViewWork: Int]] = [
            "ImportCandidateListSwitch": [.body: listBodies]
        ]
        if tab == .showImported {
            listViews["ImportSidebarList"] = [.body: 2]
        }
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
                        listViews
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
                            "MacSearchField": [.body: 2],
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
                    "FolderScanActivitySlot": [.body: 2],
                    "IdentificationProgressSlot": [.body: 2],
                    "ImportActivitySlot": [.body: 2],
                    "ImportListControls": [.body: 2],
                    "ImportListFilterField": [.body: 2],
                    "MacImportFilterRow": [.body: 2],
                    "MacSearchField": [.body: 4],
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

    private static let foundEntryInteractions: [ImportListInteraction] = [
        .chooseFoundFilter, .showAllFound, .showNeedsYouFound,
        .showIdentifiedFound, .showUnmatchedFound, .showNotLookedUpFound,
    ]

    static let filterFoundImportsTurns = foundEntryInteractions.map {
        TurnException(
            interaction: .importList($0),
            turns: 4,
            reason:
                "The window lays out as the menu closes, the filter changes and the replacement list appears. The screen can then lay out its root once more, alone, in a turn of its own."
        )
    }

    static let filterFoundImportsExceptions = foundEntryInteractions.flatMap {
        exceptions(
            of: .importList($0),
            [
                (
                    "The filter field updates when the filter changes and when the new count arrives.",
                    ["ImportListFilterField": [.body: 2]]
                )
            ]
        )
    }
}
