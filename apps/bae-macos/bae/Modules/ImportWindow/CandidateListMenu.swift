import AppKit
import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// The candidate list's menu trigger: the "more" glyph, marked when a filter
/// hides Found's rows or a scan failed, opening
/// `CandidateListMenuController`'s menu on a press.
///
/// Found's filter entries and the folder scans are read here from
/// `importStore`, so a count moving or a scan stepping re-renders the trigger
/// alone and reaches the menu, open or not.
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

    @Environment(\.surfaceTone)
    private var tone
    @Environment(\.accentChoice)
    private var accent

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
        Image(systemName: "ellipsis")
            .themeIcon(ImportFilterBarLayout.glyph)
            .overlay(alignment: .topTrailing) {
                if state.hasScanProblem {
                    Image(systemName: "exclamationmark.circle")
                        .themeIcon(.badge)
                        .foregroundStyle(Theme.danger)
                        .offset(x: 3, y: -3)
                }
            }
            .filterBarControl()
            .overlay(alignment: .topTrailing) {
                // A filter hiding Found's rows marks the trigger, so a short
                // list never reads as a short queue. The dot is in the
                // corner of the button's square, clear of the glyph.
                if pendingFilter != .all && !state.hasScanProblem {
                    Circle()
                        .fill(Theme.accent)
                        .frame(width: 6, height: 6)
                        .padding(5)
                }
            }
            .foregroundStyle(Theme.textSecondary)
            // The trigger above it is the element a person and VoiceOver
            // press.
            .accessibilityHidden(true)
            .overlay {
                CandidateListMenuTrigger(
                    state: state,
                    actions: actions,
                    appearance: HostedAppearance(tone: tone, accent: accent)
                )
            }
            .countsLayout(countsBody)
    }
}

/// The view a press on opens the menu from, below itself, keeping the menu's
/// controller across renders and handing it each new state.
private struct CandidateListMenuTrigger: NSViewRepresentable {
    let state: CandidateListMenuState
    let actions: CandidateListMenuActions
    let appearance: HostedAppearance

    func makeCoordinator() -> CandidateListMenuController {
        CandidateListMenuController(state: state, actions: actions)
    }

    func makeNSView(context: Context) -> TriggerView {
        TriggerView(
            controller: context.coordinator,
            appearance: appearance,
            layoutDirection: context.environment.layoutDirection
        )
    }

    func updateNSView(_ view: TriggerView, context: Context) {
        view.menuAppearance = appearance
        view.menuLayoutDirection = context.environment.layoutDirection
        context.coordinator.actions = actions
        context.coordinator.show(state)
    }

    /// Opens the menu on mouse down, as a pull-down button does, and to
    /// VoiceOver presents itself as one.
    final class TriggerView: NSView {
        private let controller: CandidateListMenuController
        var menuAppearance: HostedAppearance
        var menuLayoutDirection: LayoutDirection

        init(
            controller: CandidateListMenuController,
            appearance: HostedAppearance,
            layoutDirection: LayoutDirection
        ) {
            self.controller = controller
            menuAppearance = appearance
            menuLayoutDirection = layoutDirection
            super.init(frame: .zero)
            let label = String(
                localized: "Sorting, filtering and watched folders"
            )
            toolTip = label
            setAccessibilityElement(true)
            setAccessibilityRole(.menuButton)
            setAccessibilityLabel(label)
        }

        @available(*, unavailable)
        required init?(coder: NSCoder) {
            fatalError("init(coder:) has not been implemented")
        }

        override func mouseDown(with _: NSEvent) {
            popUp()
        }

        override func accessibilityPerformPress() -> Bool {
            popUp()
            return true
        }

        override func accessibilityPerformShowMenu() -> Bool {
            popUp()
            return true
        }

        private func popUp() {
            controller.present(
                from: self,
                appearance: menuAppearance,
                layoutDirection: menuLayoutDirection
            )
        }
    }
}
