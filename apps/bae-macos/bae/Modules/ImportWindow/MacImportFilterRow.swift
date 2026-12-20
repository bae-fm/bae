import BaeKit
import BaeKitViews
import SwiftUI

/// The import list's filter row: the filter field, then the status controls
/// the caller puts at its end. A click anywhere on the row puts the caret in
/// the field.
struct MacImportFilterRow<Trailing: View>: View {
    @CountsBody(MacImportFilterRow.self)
    private var countsBody

    let filterText: ImportFilterText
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
                text: filterText.binding,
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

/// The typed filter, which the filter field shows and edits. The sidebar and
/// the row pass it down inside this value and never read it, so SwiftUI
/// updates the binding in the field alone: a change of the window's
/// environment, such as the window becoming key, runs no view above the
/// field.
struct ImportFilterText {
    let binding: Binding<String>
}
