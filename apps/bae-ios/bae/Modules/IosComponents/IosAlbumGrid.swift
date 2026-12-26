import BaeKit
import BaeKitViews
import SwiftUI

/// The albums in two columns, 16 points in from the screen's edges: each a
/// tile, laid out as it scrolls into view.
public struct IosAlbumGrid<Content: View>: View {
    @CountsBody(IosAlbumGrid.self)
    private var countsBody

    private let content: Content

    private static var columns: [GridItem] {
        Array(
            repeating: GridItem(.flexible(), spacing: ThemeSpace.edge, alignment: .top),
            count: 2
        )
    }

    public init(@ViewBuilder content: () -> Content) {
        self.content = content()
    }

    public var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        LazyVGrid(columns: Self.columns, spacing: ThemeSpace.section) {
            content
        }
        .padding(.horizontal, ThemeSpace.edge)
        .padding(.vertical, ThemeSpace.related)
    }
}
