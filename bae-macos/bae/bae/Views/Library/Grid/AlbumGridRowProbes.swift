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
    private let card = NSHostingView<AnyView>.intrinsic()
    private let cardWithoutArtists = NSHostingView<AnyView>.intrinsic()
    private let heading = NSHostingView<AnyView>.intrinsic()
    private var measured = false

    /// Fills in the heights of `heights` once, from cards `cardWidth` wide: a
    /// card's text and a heading have the same height at every width, so a
    /// change of the width, such as each step of a window resize, measures
    /// nothing.
    func measure(
        _ heights: inout AlbumGridRowHeights,
        cardWidth: CGFloat,
        hosted: HostedEnvironment?
    ) {
        guard cardWidth > 0, !measured else { return }
        measured = true
        card.rootView = hosted.installed(
            on: AlbumCardPlaceholder().frame(width: cardWidth)
        )
        cardWithoutArtists.rootView = hosted.installed(
            on: AlbumCardPlaceholder(showsArtists: false)
                .frame(width: cardWidth)
        )
        heading.rootView = hosted.installed(
            on: MacArtistGroupHeading(
                name: "Artist",
                picture: nil,
                countLabel: BridgeCountLabel(
                    key: "core.library.album_count",
                    count: 1
                )
            )
        )
        heights.cardText = card.fittingSize.height - cardWidth
        heights.cardTextWithoutArtists =
            cardWithoutArtists.fittingSize.height - cardWidth
        heights.heading = heading.fittingSize.height
    }
}
