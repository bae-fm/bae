import BaeKit
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// The side pane's head: the tabs centred, Close at the end, and the shown
/// tab's `lead` at the start.
struct MacSidePaneHeader<Lead: View>: View {
    @CountsBody(MacSidePaneHeader.self)
    private var countsBody

    let tab: SidePaneTab
    let onSelectTab: (SidePaneTab) -> Void
    @ViewBuilder
    let lead: () -> Lead
    let onClose: () -> Void

    /// Where `tab` sits among the control's segments, which list every tab.
    private static func index(of tab: SidePaneTab) -> Int {
        guard let index = SidePaneTab.allCases.firstIndex(of: tab) else {
            preconditionFailure("the side pane's control lists every tab")
        }
        return index
    }

    var body: some View {
        ZStack {
            MacSegmentedControl(
                selectedIndex: Binding(
                    get: { Self.index(of: tab) },
                    set: { onSelectTab(SidePaneTab.allCases[$0]) }
                ),
                segments: SidePaneTab.allCases.map {
                    MacSegmentedControl.Segment(
                        label: $0.title,
                        systemImage: nil
                    )
                }
            )
            HStack(spacing: 0) {
                lead()
                Spacer(minLength: 0)
                MacCloseButton(onClose: onClose)
            }
        }
        .padding(.horizontal, ThemeSpace.edge)
        .padding(.top, ThemeSpace.edge)
        .padding(.bottom, ThemeSpace.group)
        .countsLayout(countsBody)
    }
}
