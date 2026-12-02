import AppKit
import BaeKit
import SwiftUI

/// Measures the heights of the rows that the column widths do not give, in
/// the layout pass that needs them: a placeholder card with and without an
/// artist line, whose height past its width every card shares, and an artist
/// heading, which every heading shares. A heading is measured whether or not
/// the grid groups by artist, so that the grid can lay out grouped rows in
/// the pass that first draws a grouped list.
@MainActor
final class AlbumGridRowProbes {
    private let card = NSHostingView(rootView: AnyView(EmptyView()))
    private let cardWithoutArtists = NSHostingView(
        rootView: AnyView(EmptyView())
    )
    private let heading = NSHostingView(rootView: AnyView(EmptyView()))
    private var measuredWidth: CGFloat?

    init() {
        for probe in [card, cardWithoutArtists, heading] {
            probe.sizingOptions = [.intrinsicContentSize]
            probe.safeAreaRegions = []
        }
    }

    /// Fills in the heights of `heights` for cards `cardWidth` wide.
    func measure(
        _ heights: inout AlbumGridRowHeights,
        cardWidth: CGFloat,
        hosted: HostedEnvironment?
    ) {
        guard cardWidth > 0, measuredWidth != cardWidth else { return }
        measuredWidth = cardWidth
        card.rootView = Self.root(
            AlbumCardPlaceholder(width: cardWidth),
            hosted
        )
        cardWithoutArtists.rootView = Self.root(
            AlbumCardPlaceholder(width: cardWidth, showsArtists: false),
            hosted
        )
        heading.rootView = Self.root(
            MacArtistGroupHeading(
                name: "Artist",
                picture: nil,
                countLabel: BridgeCountLabel(
                    key: "core.library.album_count",
                    count: 1
                )
            ),
            hosted
        )
        heights.cardText = card.fittingSize.height - cardWidth
        heights.cardTextWithoutArtists =
            cardWithoutArtists.fittingSize.height - cardWidth
        heights.heading = heading.fittingSize.height
    }

    private static func root(
        _ view: some View,
        _ hosted: HostedEnvironment?
    ) -> AnyView {
        guard let hosted else { return AnyView(view) }
        return hosted.install(on: AnyView(view))
    }
}
