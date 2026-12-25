import AppKit
import Testing

extension NSTextView {
    /// The box of the character at `offset`, in this view's coordinates. In
    /// empty text, the box at `offset` 0 is where the caret shows.
    public func characterBox(at offset: Int) throws -> NSRect {
        let layout = try #require(layoutManager)
        let container = try #require(textContainer)
        layout.ensureLayout(for: container)
        let box: NSRect
        if string.isEmpty {
            box = layout.extraLineFragmentUsedRect
        }
        else {
            let glyphs = layout.glyphRange(
                forCharacterRange: NSRange(location: offset, length: 1),
                actualCharacterRange: nil
            )
            // The rectangle a selection of the character shows, which spans
            // its advance; a glyph's bounding rectangle can reach past it.
            var selected: NSRect?
            layout.enumerateEnclosingRects(
                forGlyphRange: glyphs,
                withinSelectedGlyphRange: NSRange(
                    location: NSNotFound,
                    length: 0
                ),
                in: container
            ) { rect, _ in selected = rect }
            box = try #require(selected)
        }
        return box.offsetBy(
            dx: textContainerOrigin.x,
            dy: textContainerOrigin.y
        )
    }
}
