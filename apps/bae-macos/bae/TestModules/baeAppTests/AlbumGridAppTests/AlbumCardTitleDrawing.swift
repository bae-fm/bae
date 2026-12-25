import AppKit
import BaeKit
import BaeKitServices
import SwiftUI
import Testing

@testable import AlbumGrid

/// A grid card's title line as its tile draws it, in a card whose title
/// line is as wide as a given cut of the title needs.
@MainActor
enum AlbumCardTitleDrawing {
    /// Whether a card titled `title` with no cover draws its title line as a
    /// card titled `cut` does, in a title line at least a point wider than
    /// `cut`, too little for one more letter.
    static func draws(
        _ title: String,
        asCutTo cut: String,
        direction: LayoutDirection
    ) throws -> Bool {
        let role = ThemeText.rowTitle
        let words = NSAttributedString(
            string: cut,
            attributes: [.font: role.nsFont, .kern: role.macOSTracking]
        )
        let width =
            words.size().width.rounded(.up) + 1 + 2 * AlbumCardLayout.padding
        let drawn = try pixels(of: title, width: width, direction: direction)
        let expected = try pixels(of: cut, width: width, direction: direction)
        return drawn == expected
    }

    /// The pixels of the title line of a card `width` wide.
    private static func pixels(
        of title: String,
        width: CGFloat,
        direction: LayoutDirection
    ) throws -> Data {
        let layout = AlbumCardLayout(width: width, showsArtistLine: false)
        let tile = tile(titled: title, width: width)
        // A tile draws once it is in a window, which need not show.
        let window = NSWindow(
            contentRect: CGRect(
                x: 0,
                y: 0,
                width: width,
                height: layout.height
            ),
            styleMask: .borderless,
            backing: .buffered,
            defer: true
        )
        window.contentView = tile
        tile.colors = AlbumCardColors(in: EnvironmentValues())
        tile.layoutDirection = direction
        tile.finalWidth = width
        tile.layoutSubtreeIfNeeded()

        let scale = window.backingScaleFactor
        let size = tile.title.bounds.size
        let context = try #require(
            CGContext(
                data: nil,
                width: Int((size.width * scale).rounded(.up)),
                height: Int((size.height * scale).rounded(.up)),
                bitsPerComponent: 8,
                bytesPerRow: 0,
                space: CGColorSpaceCreateDeviceRGB(),
                bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
            )
        )
        context.scaleBy(x: scale, y: scale)
        tile.title.draw(in: context)
        let pixels = Data(
            bytes: try #require(context.data),
            count: context.bytesPerRow * context.height
        )
        try #require(pixels.contains { $0 != 0 }, "\(title) drew nothing")
        return pixels
    }

    /// A tile with no cover and no line but its title.
    private static func tile(
        titled title: String,
        width: CGFloat
    ) -> MacAlbumTile {
        MacAlbumTile(
            MacAlbumTile.Props(
                title: title,
                artist: nil,
                year: nil,
                cover: nil,
                open: false,
                selected: false,
                unplayable: false,
                hover: false
            ),
            actions: MacAlbumTile.Actions(
                tap: { _ in },
                menu: {
                    AlbumCardMenu(
                        targetCount: 1,
                        onPlay: {},
                        onAddToQueue: {},
                        onAddNext: {},
                        onDelete: {}
                    )
                },
                payload: { "" }
            ),
            decodeSide: albumCoverSide(cardWidth: width),
            images: .stub()
        )
    }
}
