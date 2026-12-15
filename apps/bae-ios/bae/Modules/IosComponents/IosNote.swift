import BaeKit
import BaeKitViews
import SwiftUI

/// A line of secondary text under a screen's content that belongs to no one
/// list, in from the list's text edge. A note about one list is that
/// `IosSection`'s `note`.
public struct IosNote: View {
    @CountsBody(IosNote.self)
    private var countsBody

    private let text: Text

    public init(_ text: Text) {
        self.text = text
    }

    public var body: some View {
        text
            .themeText(.detail)
            .foregroundStyle(Theme.textSecondary)
            .multilineTextAlignment(.leading)
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.top, ThemeSpace.related)
            .padding(.horizontal, ThemeSpace.page)
            .countsLayout(countsBody)
    }
}
