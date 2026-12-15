import BaeKit
import BaeKitViews
import SwiftUI

/// The chevron that ends what opens a screen, such as a row or a transfer
/// line; VoiceOver skips it, since the button it ends says it opens.
struct IosChevron: View {
    @CountsBody(IosChevron.self)
    private var countsBody

    var body: some View {
        Image(systemName: "chevron.forward")
            .themeIcon(.small)
            .foregroundStyle(Theme.textTertiary)
            .accessibilityHidden(true)
            .countsLayout(countsBody)
    }
}
