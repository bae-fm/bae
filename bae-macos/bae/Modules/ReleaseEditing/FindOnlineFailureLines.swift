import BaeKit
import BaeKitViews
import SwiftUI

/// The catalogs behind the failures no cell of the band shows, each with its
/// reason, and the retry no cell offers for them.
struct FindOnlineFailureLines: View {
    @CountsBody(FindOnlineFailureLines.self)
    private var countsBody

    let failures: [BridgeCatalogFailure]
    /// Whether the band and its rule are drawn above the lines, which then
    /// sit a section space below the rule; with no band they head the
    /// section's body, an edge space down.
    let followsBand: Bool
    let onRetry: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.compact) {
            ForEach(failures, id: \.line) { failure in
                HStack(alignment: .top, spacing: ThemeSpace.related) {
                    StatusGlyph(.warning, name: Text("Failed"))
                        .themeIcon(.small)
                    Text(failure.line)
                    Spacer(minLength: 0)
                }
            }
            MacButton("Retry", kind: .borderless, action: onRetry)
        }
        .themeText(.body)
        .padding(.horizontal, ThemeSpace.edge)
        .padding(.top, followsBand ? ThemeSpace.section : ThemeSpace.edge)
        .padding(.bottom, ThemeSpace.section)
        .frame(maxWidth: .infinity, alignment: .topLeading)
        .countsLayout(countsBody)
    }
}
