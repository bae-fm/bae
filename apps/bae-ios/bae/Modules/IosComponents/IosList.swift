import BaeKit
import BaeKitViews
import SwiftUI

/// An inset list of `IosRow`s and `IosTextField`s on the grouped background,
/// its corners rounded, with no line between its rows.
///
/// bae draws its own because the system's inset grouped list rounds its
/// corners wider than the design system's card, and is a scroll view of its
/// own where a screen's lists share one.
public struct IosList<Content: View>: View {
    @CountsBody(IosList.self)
    private var countsBody

    private let content: Content

    public init(@ViewBuilder content: () -> Content) {
        self.content = content()
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            content
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(Theme.surface)
        .clipShape(.rect(cornerRadius: ThemeRadius.card))
        .countsLayout(countsBody)
    }
}
