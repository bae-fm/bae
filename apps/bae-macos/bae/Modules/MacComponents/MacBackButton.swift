import BaeKit
import BaeKitViews
import SwiftUI

/// The round button back to the page before, at a page's top left, named for
/// that page to VoiceOver, or plain Back while the page's title is unknown.
public struct MacBackButton: View {
    @CountsBody(MacBackButton.self)
    private var countsBody

    let backTitle: String?
    let onBack: () -> Void

    public static var side: CGFloat { BoxedIconButtonStyle.Size.back.side }

    public init(
        backTitle: String?,
        onBack: @escaping () -> Void
    ) {
        self.backTitle = backTitle
        self.onBack = onBack
    }

    public var body: some View {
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
