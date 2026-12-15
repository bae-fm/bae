import BaeKit
import BaeKitViews
import SwiftUI

/// The label that heads a section of search results, such as Albums or
/// Tracks.
public struct MacSearchSection: View {
    @CountsBody(MacSearchSection.self)
    private var countsBody

    let title: LocalizedStringKey

    public init(_ title: LocalizedStringKey) {
        self.title = title
    }

    public var body: some View {
        MacEyebrow(title)
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.horizontal, ThemeSpace.related)
            .padding(.top, ThemeSpace.group)
            .padding(.bottom, ThemeSpace.related)
            .countsLayout(countsBody)
    }
}
