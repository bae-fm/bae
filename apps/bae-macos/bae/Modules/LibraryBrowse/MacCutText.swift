import BaeKit
import BaeKitViews
import SwiftUI

/// A paragraph cut at `lines` lines, with **More** under it only when the
/// text is cut, which shows all of it.
struct MacCutText: View {
    @CountsBody(MacCutText.self)
    private var countsBody

    let text: String
    let lines: Int

    @State
    private var expanded = false
    /// The height the text takes cut at `lines` lines, and the height it
    /// takes whole.
    @State
    private var cutHeight: CGFloat = 0
    @State
    private var fullHeight: CGFloat = 0

    private var isCut: Bool { fullHeight > cutHeight + 1 }

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.inline) {
            Text(text)
                .themeText(.body)
                .foregroundStyle(Theme.textSecondary)
                .lineLimit(expanded ? nil : lines)
                .onGeometryChange(for: CGFloat.self, of: { $0.size.height }) {
                    // Once the whole text shows, the body shows nothing that
                    // depends on this height, so it stays as it was.
                    if !expanded { cutHeight = $0 }
                }
                .background {
                    // The whole text, drawn nowhere, to tell whether the cut
                    // one leaves any out.
                    Text(text)
                        .themeText(.body)
                        .fixedSize(horizontal: false, vertical: true)
                        .hidden()
                        .onGeometryChange(
                            for: CGFloat.self,
                            of: { $0.size.height }
                        ) { fullHeight = $0 }
                }
            if isCut && !expanded {
                Button("More") { expanded = true }
                    .buttonStyle(.accentBorderless)
                    .foregroundStyle(.tint)
            }
        }
        .countsLayout(countsBody)
    }
}
