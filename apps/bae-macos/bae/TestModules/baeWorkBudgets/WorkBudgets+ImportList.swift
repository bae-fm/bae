import BaeKitViews

enum ImportListInteraction: Hashable {
    case open
    case openMenu
    case chooseFoundFilter
    case showImported
    case showSkipped
    case changeOrder
    case search
    case collapseGroup
    case expandGroup
    case collapseAllGroups
    case expandAllGroups
    case refreshFolder
    case removeFolder
    case selectAll
}

enum ImportSettingsInteraction: Hashable {
    case enableAutomatic
    case disableAutomatic
    case changeDestination
}

extension WorkBudgets {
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
        interaction: .importList(.collapseGroup),
        turns: 3,
        reason:
            "The window lays out the folded header and the rows that remain."
    )

    static let expandImportGroupExceptions = importGroupExpansion(.expandGroup)
    static let expandImportGroupsExceptions = importGroupExpansion(
        .expandAllGroups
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
        interaction: .importList(.collapseAllGroups),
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
        turns: 4,
        reason:
            "The window lays out the edited field and clears its placeholder, then lays out the narrowed count and rows."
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

    static let filterFoundImportsTurns = TurnException(
        interaction: .importList(.chooseFoundFilter),
        turns: 3,
        reason:
            "The window lays out as the menu closes, the filter changes and the narrowed list appears."
    )

    static let filterFoundImportsExceptions = exceptions(
        of: .importList(.chooseFoundFilter),
        [
            (
                "The filter field updates when the filter changes and when the new count arrives.",
                ["ImportListFilterField": [.body: 2]]
            )
        ]
    )
}
