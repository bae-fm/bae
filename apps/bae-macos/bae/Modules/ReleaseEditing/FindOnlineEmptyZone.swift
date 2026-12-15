import BaeKit
import BaeKitViews
import SwiftUI

/// A section with nothing to list: in the middle, one line saying what
/// happened with the one thing to do about it, stacked.
struct FindOnlineEmptyZone<Content: View>: View {
    @CountsBody(FindOnlineEmptyZone.self)
    private var countsBody

    @ViewBuilder
    let content: Content

    var body: some View {
        VStack(spacing: ThemeSpace.related) {
            content
        }
        .themeText(.body)
        .padding(.horizontal, ThemeSpace.edge)
        .padding(.vertical, ThemeSpace.section)
        .frame(maxWidth: .infinity)
        .countsLayout(countsBody)
    }
}
