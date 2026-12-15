import AppKit
import BaeKit
import CoreText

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

    @MainActor
    init(_ words: String, role: ThemeText, color: CGColor, width: CGFloat) {
        self.words = words
        font = role.nsFont
        kern = role.macOSTracking
        baseline = role.macOSLineBox.baseline
        self.color = color
        self.width = width
    }
}

/// A layer that draws one line of a card's words once, cut short with an
/// ellipsis where they pass the line's width, as SwiftUI cuts a line of
/// text. It draws again only when its line changes.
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
        context.textPosition = CGPoint(x: 0, y: bounds.height - line.baseline)
        CTLineDraw(shown, context)
    }
}
