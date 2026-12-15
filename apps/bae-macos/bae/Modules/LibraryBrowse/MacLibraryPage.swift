import AlbumGrid
import BaeKit
import BaeKitViews
import SwiftUI

/// A person's or a work's page as the Library shows it: a card with the
/// panel radius on the surface colour, on the window's background, inset
/// from the window's edges, its content padded by the section gap. Beside the
/// artists or composers list it is the page of `MacBrowseSplit`; opened in
/// place it fills the Library's column under the heading.
public struct MacLibraryPage<Content: View>: View {
    @CountsBody(MacLibraryPage.self)
    private var countsBody

    /// Whether the page shows beside the artists or composers list. Opened in
    /// place, the card is centred in the column, a section gap in from each
    /// side and above the bottom, and at most 1240 points less two gaps wide.
    var besideList = true
    @ViewBuilder
    let content: Content

    public init(
        besideList: Bool = true,
        @ViewBuilder content: () -> Content
    ) {
        self.besideList = besideList
        self.content = content()
    }

    public var body: some View {
        Group {
            let card =
                content
                .safeAreaPadding(ThemeSpace.section)
                .frame(
                    maxWidth: .infinity,
                    maxHeight: .infinity,
                    alignment: .topLeading
                )
                // The card's fill is a layer behind the window's views, and
                // text that SwiftUI draws over nothing draws heavier than
                // text drawn over a fill. This fill of the same colour, at
                // 2% opacity, is the fill the text draws over. Over the
                // layer's colour it changes no visible colour, even where
                // the two stand apart during the slide.
                .background(Theme.surface.opacity(0.02))
                .background {
                    SlideFillBackground(
                        fill: Theme.surface,
                        radius: ThemeRadius.panel
                    )
                }
                .clipShape(RoundedRectangle(cornerRadius: ThemeRadius.panel))
            if besideList {
                card
                    .padding(.leading, ThemeSpace.hairline)
                    .padding([.trailing, .bottom], ThemeSpace.section)
            }
            else {
                card
                    .frame(maxWidth: 1240 - 2 * ThemeSpace.section)
                    .frame(maxWidth: .infinity)
                    .padding(.horizontal, ThemeSpace.section)
                    .padding(.bottom, ThemeSpace.section)
            }
        }
        .countsLayout(countsBody)
    }
}
