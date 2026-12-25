import BaeKit
import BaeKitViews
import SwiftUI

/// The import list's filter row: the filter field, then the status controls
/// the caller puts at its end. A click anywhere on the row puts the caret in
/// the field.
struct MacImportFilterRow<Trailing: View>: View {
    @CountsBody(MacImportFilterRow.self)
    private var countsBody

    /// Reads the text the person typed; the filter field reads it, so a new
    /// text redraws only the field.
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

    @FocusState
    private var filterFocused: Bool

    var body: some View {
        HStack(spacing: ThemeSpace.related) {
            ImportListFilterField(
                text: filterText,
                onEdit: onEditFilterText,
                focused: $filterFocused,
                narrowed: narrowed
            )
            trailing()
        }
        .padding(.horizontal, ThemeSpace.group)
        .frame(height: ImportFilterBarLayout.rowHeight)
        // The controls at the end keep their own clicks.
        .contentShape(Rectangle())
        .onTapGesture { filterFocused = true }
        .countsLayout(countsBody)
    }
}
