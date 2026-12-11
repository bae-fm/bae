import BaeKit
import BaeKitViews
import SwiftUI

/// The filter row's signal that imports are waiting or running, whoever
/// started them. Its popover says how many and offers to cancel them all; an
/// import already writing its release completes regardless.
struct ImportActivityIndicator: View {
    @CountsBody(ImportActivityIndicator.self)
    private var countsBody

    let count: UInt32
    /// Cancel every import that has not begun writing its release.
    let onCancelAll: () -> Void

    @State
    private var detailsShown = false

    var body: some View {
        Button {
            detailsShown = true
        } label: {
            Image(systemName: "square.and.arrow.down")
                .themeIcon(ImportFilterBarLayout.glyph)
                .foregroundStyle(Theme.textSecondary)
                .filterBarControl()
        }
        .buttonStyle(.accentPlain)
        .help(String(localized: "Importing\u{2026}"))
        .accessibilityLabel(Text("Importing\u{2026}"))
        .macPopover(isPresented: $detailsShown, arrowEdge: .bottom) {
            VStack(alignment: .trailing, spacing: ThemeSpace.related) {
                HStack {
                    Text("Importing\u{2026}")
                    Spacer(minLength: ThemeSpace.group)
                    Text(verbatim: count.formatted())
                        .monospacedDigit()
                        .foregroundStyle(Theme.textSecondary)
                }
                MacButton("Cancel all") {
                    detailsShown = false
                    onCancelAll()
                }
                .controlSize(.small)
                .help(
                    "Cancel every import that has not begun writing to the library"
                )
            }
            .themeText(.body)
            .frame(width: 220)
            .padding(ThemeSpace.group)
        }
        .countsLayout(countsBody)
    }
}
