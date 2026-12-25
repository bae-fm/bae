import AppKit
import BaeKit
import BaeKitServices
import Testing

@testable import AlbumGrid

/// A card's line elements give an assistive app their words with the look
/// the tile draws them in. No case opens a window: each sets the line a
/// tile's layout would draw.
@Suite("AlbumCardElement")
@MainActor
struct AlbumCardElementTests {
    private func tile() -> MacAlbumTile {
        MacAlbumTile(
            MacAlbumTile.Props(
                title: "Low Tide Hours",
                artist: "Mara Quill",
                year: 1992,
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
            decodeSide: 160,
            images: .stub()
        )
    }

    @Test("a drawn line reads in the font and colour the tile draws it in")
    func drawnLineReadsInItsLook() throws {
        let tile = tile()
        let color = CGColor(srgbRed: 0.9, green: 0.9, blue: 0.95, alpha: 1)
        tile.title.line = AlbumCardLine(
            "Low Tide Hours",
            role: .rowTitle,
            color: color,
            width: 160,
            direction: .leftToRight
        )
        let title = try #require(tile.elements?.lines.first)
        // The accessibility API asks for the words by AppKit's selector.
        #expect(
            title.responds(
                to: #selector(
                    NSAccessibilityProtocol.accessibilityAttributedString(for:)
                )
            )
        )
        let words = try #require(
            title.accessibilityAttributedString(
                for: NSRange(location: 0, length: 14)
            )
        )
        #expect(words.string == "Low Tide Hours")
        let attributes = words.attributes(at: 0, effectiveRange: nil)
        let font = try #require(
            attributes[.accessibilityFont] as? [String: Any]
        )
        let drawn = ThemeText.rowTitle.nsFont
        #expect(
            font[NSAccessibility.FontAttributeKey.fontName.rawValue]
                as? String == drawn.fontName
        )
        #expect(
            (font[NSAccessibility.FontAttributeKey.fontSize.rawValue]
                as? NSNumber)?
                .doubleValue == Double(drawn.pointSize)
        )
        let drawnColor = try #require(
            attributes[.accessibilityForegroundColor]
        )
        #expect(CFEqual(drawnColor as CFTypeRef, color))
    }

    @Test("a line reads its new words before the tile draws them again")
    func changedLineReadsItsNewWords() throws {
        let tile = tile()
        tile.title.line = AlbumCardLine(
            "Low Tide Hours",
            role: .rowTitle,
            color: CGColor(gray: 1, alpha: 1),
            width: 160,
            direction: .leftToRight
        )
        // The new props remake the elements at once; the line layer takes
        // the new words only at the next layout, which no case runs.
        tile.props.title = "Glass Harbour Evenings"
        let title = try #require(tile.elements?.lines.first)
        let words = try #require(
            title.accessibilityAttributedString(
                for: NSRange(location: 0, length: 22)
            )
        )
        #expect(words.string == "Glass Harbour Evenings")
    }

    @Test("a line the tile has not drawn reads no look")
    func undrawnLineReadsNoLook() throws {
        let tile = tile()
        let artist = try #require(tile.elements?.lines.dropFirst().first)
        #expect(
            artist.accessibilityAttributedString(
                for: NSRange(location: 0, length: 10)
            ) == nil
        )
    }
}
