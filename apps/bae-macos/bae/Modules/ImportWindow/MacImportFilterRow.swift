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
                text: filterText,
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

/// The typed filter, which the filter field shows and edits. The views pass
/// it down inside this value, and the field reads it, so a new filter runs
/// the field alone. SwiftUI updates a binding that a view holds at each
/// change of the window's environment, such as the window becoming key, and
/// never finds a binding made of closures unchanged, so no view holds this
/// one as a binding of its own.
struct ImportFilterText {
    let binding: Binding<String>
}
