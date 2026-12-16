import AlbumGrid
import BaeKit
import BaeKitViews
import SwiftUI

/// The artist and composer modes' two panes: the master list at a fixed
/// width, inset and on the background colour, with no rule beside it, and the
/// detail pane filling the rest as a `MacLibraryPage`.
public struct MacBrowseSplit<ListPane: View, Detail: View>: View {
    @CountsBody(MacBrowseSplit.self)
    private var countsBody
    @Environment(\.slideFills)
    private var fills

    private static var listWidth: CGFloat { 320 }

    @ViewBuilder
    let list: ListPane
    @ViewBuilder
    let detail: Detail

    public init(
        @ViewBuilder list: () -> ListPane,
        @ViewBuilder detail: () -> Detail
    ) {
        self.list = list()
        self.detail = detail()
    }

    public var body: some View {
        HStack(spacing: 0) {
            list
                .safeAreaPadding(.horizontal, ThemeSpace.related)
                .safeAreaPadding(.top, ThemeSpace.inline)
                .safeAreaPadding(.bottom, ThemeSpace.section)
                .frame(width: Self.listWidth)
                .frame(maxHeight: .infinity, alignment: .top)
                .background {
                    if fills == nil { PageBackground() }
                }
            MacLibraryPage { detail }
        }
        .countsLayout(countsBody)
    }
}
