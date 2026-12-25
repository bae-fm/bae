import BaeKit
import BaeKitViews
import FormFields
import MacComponents
import SwiftUI

/// The list's filter field: the typed text, and while the text or the filter
/// entry narrows the list, how many of the tab's rows it shows.
struct ImportListFilterField: View {
    @CountsBody(ImportListFilterField.self)
    private var countsBody

    /// Reads the typed text.
    let text: () -> String
    /// Filter the list by the text the person leaves in the field.
    let onEdit: (String) -> Void
    var focused: FocusState<Bool>.Binding
    /// Reads the count for the filter the field holds now; `nil` while
    /// nothing narrows the list, and while core has not counted under this
    /// filter. The field shows nothing in place of the count while core
    /// counts.
    let narrowed: () -> BridgeNarrowedCount?

    var body: some View {
        HStack(spacing: ThemeSpace.related) {
            MacSearchField(
                kind: .inline,
                // `Binding` reads its text as it is made, so the view that
                // makes it redraws with each new text.
                edits: TextEdits(Binding(get: text, set: onEdit)),
                prompt: "Filter",
                focused: focused
            )
            .equatable()
            if let narrowed = narrowed() {
                narrowedText(
                    shown: narrowed.shown.formatted(),
                    total: narrowed.total.formatted()
                )
            }
            if !text().isEmpty {
                Button {
                    onEdit("")
                } label: {
                    Image(systemName: "xmark.circle.fill")
                        .themeIcon(ImportFilterBarLayout.glyph)
                        .foregroundStyle(Theme.textTertiary)
                        .filterBarControl()
                }
                .buttonStyle(.accentPlain)
                .accessibilityLabel("Clear filter")
            }
        }
        .countsLayout(countsBody)
    }

    private func narrowedText(shown: String, total: String) -> some View {
        Text("\(shown) of \(total)")
            .themeText(.detail)
            .monospacedDigit()
            .foregroundStyle(Theme.textSecondary)
            .fixedSize()
    }
}
