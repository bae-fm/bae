import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// The import sidebar: the tabs with their counts, the filter row (the filter
/// field, then the controls the caller puts at its end), and the list beneath
/// them. The sidebar draws the values its caller passes in, except the tab counts,
/// which the tab bar reads from `listSlot`; `MacImportSidebarContainer`
/// reads the stores for it.
struct MacImportSidebar<Trailing: View, Content: View>: View {
    @CountsBody(MacImportSidebar.self)
    private var countsBody

    /// Reads the tab the list shows; the tab bar reads it, so a new tab
    /// redraws only the bar.
    let activeTab: () -> BridgeTriageTab
    /// Show the tab the person picks.
    let onSelectTab: (BridgeTriageTab) -> Void
    /// The list whose count holds every tab's count.
    let listSlot: ImportListSlot
    /// Reads the text the person typed in the filter field; the field reads
    /// it, so a new text redraws only the field.
    let filterText: () -> String
    /// Filter the list by the text the person leaves in the field.
    let onEditFilterText: (String) -> Void
    /// Reads the count for the filter the field holds now; `nil` while
    /// nothing narrows the list, and while core has not counted under this
    /// filter. The filter field reads it, so a new count redraws only the
    /// field.
    let narrowed: () -> BridgeNarrowedCount?
    @ViewBuilder
    let trailing: () -> Trailing
    @ViewBuilder
    let content: () -> Content

    var body: some View {
        ImportSidebarList {
            // Each row fills the sidebar's width, so the stack aligns them
            // by their frames, and no row answers for a guide inside it.
            VStack(spacing: 0) {
                MacImportTabs(
                    activeTab: activeTab,
                    onSelect: onSelectTab,
                    listSlot: listSlot
                )
                .padding(ThemeSpace.related)
                .stoppingAlignmentQuestions()

                // Separates choosing the tab from filtering it.
                MacDivider()
                    .stoppingAlignmentQuestions()

                MacImportFilterRow(
                    filterText: filterText,
                    onEditFilterText: onEditFilterText,
                    narrowed: narrowed,
                    trailing: trailing
                )
                .stoppingAlignmentQuestions()
            }
        } content: {
            content()
        }
        .countsLayout(countsBody)
    }
}
