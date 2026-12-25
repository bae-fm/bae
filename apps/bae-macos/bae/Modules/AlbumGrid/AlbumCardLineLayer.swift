import AppKit
import BaeKit
import CoreText
import SwiftUI

/// One line of an album card's words in its text role and colour, as wide
/// as the card's lines are at the width the card ends at.
struct AlbumCardLine: Equatable {
    let words: String
    let font: NSFont
    let kern: CGFloat
    /// How far below the line's top its baseline stands.
    let baseline: CGFloat
    let color: CGColor
    let width: CGFloat
    /// The direction of the card, at whose leading side the line starts.
    let direction: LayoutDirection

    @MainActor
    init(
        _ words: String,
        role: ThemeText,
        color: CGColor,
        width: CGFloat,
        direction: LayoutDirection
    ) {
        self.words = words
        font = role.nsFont
        kern = role.macOSTracking
        baseline = role.macOSLineBox.baseline
        self.color = color
        self.width = width
        self.direction = direction
    }
}

/// A layer that draws one line of a card's words once, at its card's leading
/// side, cut short at the words' end with an ellipsis where they pass the
/// line's width, as SwiftUI cuts a line of text. It draws again only when its
/// line changes.
final class AlbumCardLineLayer: CALayer {
    var line: AlbumCardLine? {
        didSet {
            if line != oldValue { setNeedsDisplay() }
        }
    }

    override func draw(in context: CGContext) {
        guard let line else { return }
        let attributes: [NSAttributedString.Key: Any] = [
            .font: line.font,
            .kern: line.kern,
            NSAttributedString.Key(kCTForegroundColorAttributeName as String):
                line.color,
        ]
        let whole = CTLineCreateWithAttributedString(
            NSAttributedString(string: line.words, attributes: attributes)
        )
        let ellipsis = CTLineCreateWithAttributedString(
            NSAttributedString(string: "…", attributes: attributes)
        )
        // A line narrower than the ellipsis shows the ellipsis, which the
        // card's text clips.
        let shown =
            CTLineCreateTruncatedLine(
                whole,
                Double(line.width),
                .end,
                ellipsis
            ) ?? ellipsis
        context.saveGState()
        defer { context.restoreGState() }
        // Core Text draws in a context whose y runs up.
        if contentsAreFlipped() {
            context.translateBy(x: 0, y: bounds.height)
            context.scaleBy(x: 1, y: -1)
        }
        context.textMatrix = .identity
        let start =
            line.direction == .rightToLeft
            ? bounds.width - CTLineGetTypographicBounds(shown, nil, nil, nil)
            : 0
        context.textPosition = CGPoint(
            x: start,
            y: bounds.height - line.baseline
        )
        CTLineDraw(shown, context)
    }
}
