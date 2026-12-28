import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// The candidate list's menu: its button, and the controller that the view
/// hands each new state.
///
/// Found's filter entries and the folder scans are read here from
/// `importStore`, so a count moving or a scan stepping reaches the menu, open
/// or not, and leaves the button and the rest of the list as they are.
struct CandidateListMenu: View {
    @CountsBody(CandidateListMenu.self)
    private var countsBody

    /// Roots with a refresh in flight; their Refresh entry is disabled.
    let refreshingFolders: Set<Data>
    /// Whether the queue has folder groups; without any, Expand all and
    /// Collapse all are disabled.
    let hasGroups: Bool
    let sortOrder: BridgeImportListOrder
    /// The entry Found's rows are narrowed to.
    let pendingFilter: BridgePendingFilter
    /// Holds Found's filter entries, with how many rows each holds, and where
    /// each watched root's scan stands.
    let importStore: ImportStore
    /// Whether the tab on show is Found, the one tab the filter applies to.
    let pendingFilterApplies: Bool
    let actions: CandidateListMenuActions

    @State
    private var slot = CandidateListMenuControllerSlot()

    private var state: CandidateListMenuState {
        CandidateListMenuState(
            // Until the folder scans query returns its first value, the menu
            // says it is reading the folders and shows no scan problem.
            folders: importStore.folderScans?.statuses,
            hasScanProblem: importStore.folderScans?.hasProblem == true,
            refreshingFolders: refreshingFolders,
            hasGroups: hasGroups,
            sortOrder: sortOrder,
            pendingFilter: pendingFilter,
            pendingFilterEntries: importStore.pendingFilterEntries,
            pendingFilterApplies: pendingFilterApplies
        )
    }

    var body: some View {
        let state = state
        let controller = slot.controller {
            CandidateListMenuController(
                state: state,
                actions: actions,
                scanShares: importStore.folderScanShares
            )
        }
        CandidateListMenuButton(
            hasScanProblem: state.hasScanProblem,
            isFiltered: pendingFilter != .all,
            controller: controller
        )
        .equatable()
        .onChange(of: state) { _, state in controller.show(state) }
        .countsLayout(countsBody)
    }
}

/// Makes the menu's controller from the first state its view shows, and keeps
/// it for as long as the view.
@MainActor
private final class CandidateListMenuControllerSlot {
    private var made: CandidateListMenuController?

    func controller(
        making make: () -> CandidateListMenuController
    ) -> CandidateListMenuController {
        if let made { return made }
        let controller = make()
        made = controller
        return controller
    }
}

/// The "more" glyph, marked when a scan failed or a filter hides Found's rows,
/// which opens the controller's menu. A change of the menu's lines alone runs
/// no body here.
private struct CandidateListMenuButton: View, Equatable {
    @CountsBody(CandidateListMenuButton.self)
    private var countsBody

    let hasScanProblem: Bool
    let isFiltered: Bool
    let controller: CandidateListMenuController

    nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.hasScanProblem == rhs.hasScanProblem
            && lhs.isFiltered == rhs.isFiltered
            && lhs.controller === rhs.controller
    }

    var body: some View {
        let name = String(localized: "Sorting, filtering and watched folders")
        MacButton(
            kind: .plain,
            menu: { controller.entries },
            opened: { controller.opened($0) }
        ) {
            Image(systemName: "ellipsis")
                .themeIcon(ImportFilterBarLayout.glyph)
                .overlay(alignment: .topTrailing) {
                    if hasScanProblem {
                        Image(systemName: "exclamationmark.circle")
                            .themeIcon(.badge)
                            .foregroundStyle(Theme.danger)
                            .offset(x: 3, y: -3)
                    }
                }
                .filterBarControl()
                .overlay(alignment: .topTrailing) {
                    // A filter hiding Found's rows marks the button, so a
                    // short list never reads as a short queue. The dot is in
                    // the corner of the button's square, clear of the glyph.
                    if isFiltered && !hasScanProblem {
                        Circle()
                            .fill(Theme.accent)
                            .frame(width: 6, height: 6)
                            .padding(5)
                    }
                }
                .foregroundStyle(Theme.textSecondary)
        }
        .help(name)
        .accessibilityLabel(name)
        .countsLayout(countsBody)
    }
}
