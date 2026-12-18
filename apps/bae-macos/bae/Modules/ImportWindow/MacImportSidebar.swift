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

    @Binding
    var activeTab: BridgeTriageTab
    /// The list whose count holds every tab's count.
    let listSlot: ImportListSlot
    @Binding
    var filterText: String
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
            VStack(spacing: 0) {
                MacImportTabs(activeTab: $activeTab, listSlot: listSlot)
                    .padding(ThemeSpace.related)

                // Separates choosing the tab from filtering it.
                MacHairline()

                MacImportFilterRow(
                    filterText: $filterText,
                    narrowed: narrowed,
                    trailing: trailing
                )
            }
        } content: {
            content()
        }
        .countsLayout(countsBody)
    }
}
