import BaeKit
import BaeKitViews
import SwiftUI

/// The person editor's body: its fields, section labels, kept pictures, other
/// names and linked records in one column, with room for a source menu to
/// open over it. The sheet scrolls it.
public struct IosEditBody<Content: View>: View {
    @CountsBody(IosEditBody.self)
    private var countsBody

    private let content: Content

    public init(@ViewBuilder content: () -> Content) {
        self.content = content()
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.section) {
            content
        }
        .themeText(.body)
        .foregroundStyle(Theme.textPrimary)
        .multilineTextAlignment(.leading)
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.horizontal, ThemeSpace.section)
        .padding(.top, ThemeSpace.group)
        .padding(.bottom, ThemeSpace.page)
        .countsLayout(countsBody)
    }
}
