import BaeKit
import SwiftUI

/// The round button back to the page before, at a page's top left, named for
/// that page to VoiceOver, or plain Back while the page's title is unknown.
struct MacBackButton: View {
    @CountsBody(MacBackButton.self)
    private var countsBody

    let backTitle: String?
    let onBack: () -> Void

    var body: some View {
        Button(action: onBack) {
            Image(systemName: "chevron.backward")
                .themeIcon(.small)
        }
        .buttonStyle(BoxedIconButtonStyle(size: .back).focused)
        .accessibilityLabel(
            backTitle.map { Text("Back to \($0)") } ?? Text("Back")
        )
        .countsLayout(countsBody)
    }
}
