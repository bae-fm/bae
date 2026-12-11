import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// The side pane's size, which the main window lays its content out beside.
public enum MacSidePaneLayout {
    public static let width: CGFloat = 420
}

/// The side pane docked at the window's right. Its top holds the tabs, centred,
/// and Close at its end, with `lead` at its start; the tab's content fills the
/// rest. `MacQueuePanelContainer` reads the stores for each tab.
struct MacQueuePanel<Content: View>: View {
    @CountsBody(MacQueuePanel.self)
    private var countsBody

    let tab: SidePaneTab
    let onSelectTab: (SidePaneTab) -> Void
    var lead: SidePaneLead = .none
    let onClose: () -> Void
    @ViewBuilder
    let content: () -> Content

    var body: some View {
        VStack(spacing: 0) {
            MacSidePaneHeader(
                tab: tab,
                onSelectTab: onSelectTab,
                lead: lead,
                onClose: onClose
            )
            content()
                .frame(
                    maxWidth: .infinity,
                    maxHeight: .infinity,
                    alignment: .top
                )
        }
        .frame(width: MacSidePaneLayout.width)
        .frame(maxHeight: .infinity)
        // Sidebar chrome: one surface step above the content beside it, and
        // a hairline on the docked edge.
        .background(Theme.surface)
        .overlay(alignment: .leading) {
            MacHairline(axis: .vertical)
        }
        .countsLayout(countsBody)
    }
}
