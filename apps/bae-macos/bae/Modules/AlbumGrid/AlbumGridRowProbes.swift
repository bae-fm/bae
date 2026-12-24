import AppKit
import BaeKit
import BaeKitViews
import SwiftUI

/// The heights of the album grid's rows that the column widths do not give,
/// as the grid measured them.
struct AlbumGridRowHeights: Equatable {
    /// A card's height past its width, the text under its cover, which is
    /// the same at every width: a placeholder card's, which keeps a line for
    /// each text a card shows.
    var cardText: CGFloat?
    /// The text under the cover of a card with no artist line: in a group
    /// of an artist's albums, a card whose album credits that artist alone.
    var cardTextWithoutArtists: CGFloat?
    /// An artist heading's height. Every heading has one picture and a
    /// single line, so every heading has this height.
    var heading: CGFloat?
    /// The pinned strip's height, which every artist's strip shares.
    var pinned: CGFloat?
    /// The height of each detail, by its key, as it was last laid out once it
    /// had what it shows.
    var details: [String: CGFloat] = [:]
}

/// Measures the heights of the rows that the column widths do not give, in
/// the layout pass that needs them: a card's height past its width with and
/// without an artist line, which every card shares, from the card's layout,
/// and an artist heading, which every heading shares. A heading is measured
/// whether or not the grid groups by artist, so that the grid can lay out
/// grouped rows in the pass that first draws a grouped list.
@MainActor
final class AlbumGridRowProbes {
    private let heading = NSHostingView<AnyView>.intrinsic()
    private let pinned = NSHostingView<AnyView>.intrinsic()
    private var measured = false

    /// Fills in the heights of `heights` once the grid has cards, `cardWidth`
    /// wide: a card's text and a heading have the same height at every
    /// width, so a change of the width, such as each step of a window
    /// resize, measures nothing.
    func measure(
        _ heights: inout AlbumGridRowHeights,
        cardWidth: CGFloat,
        hosted: HostedEnvironment?
    ) {
        guard cardWidth > 0, !measured else { return }
        measured = true
        heading.rootView = hosted.installed(
            on: MacArtistGroupHeading(
                name: "Artist",
                picture: nil
            )
        )
        pinned.rootView = hosted.installed(
            on: MacArtistGroupHeading(
                name: "Artist",
                picture: nil,
                pinned: true
            )
        )
        heights.pinned = pinned.fittingSize.height
        heights.cardText = AlbumCardLayout.textHeight(showsArtistLine: true)
        heights.cardTextWithoutArtists = AlbumCardLayout.textHeight(
            showsArtistLine: false
        )
        heights.heading = heading.fittingSize.height
    }
}
