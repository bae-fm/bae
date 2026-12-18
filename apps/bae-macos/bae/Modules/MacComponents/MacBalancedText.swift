import AppKit
import BaeKit
import SwiftUI

/// Wrapping text in an AppKit text view, since SwiftUI's `Text` has
/// neither a line break strategy nor line balancing to set. A balanced text
/// takes the narrowest width that keeps its number of lines, so the lines
/// come out near equal. Other text keeps its last line from holding one word
/// alone.
public struct MacBalancedText: NSViewRepresentable {
    private let text: String
    private let role: ThemeText
    private let color: NSColor
    private let alignment: NSTextAlignment
    private let maxWidth: CGFloat
    private let balances: Bool

    public init(
        text: String,
        role: ThemeText,
        color: NSColor,
        alignment: NSTextAlignment,
        maxWidth: CGFloat,
        balances: Bool
    ) {
        self.text = text
        self.role = role
        self.color = color
        self.alignment = alignment
        self.maxWidth = maxWidth
        self.balances = balances
    }

    public func makeNSView(context: Context) -> NSTextField {
        let field = NSTextField(wrappingLabelWithString: "")
        field.isSelectable = false
        field.setContentCompressionResistancePriority(
            .defaultLow,
            for: .horizontal
        )
        return field
    }

    public func updateNSView(_ field: NSTextField, context: Context) {
        let style = NSMutableParagraphStyle()
        style.alignment = alignment
        style.lineBreakStrategy = .pushOut
        field.attributedStringValue = NSAttributedString(
            string: text,
            attributes: [
                .font: role.nsFont,
                .kern: role.macOSTracking,
                .foregroundColor: color,
                .paragraphStyle: style,
            ]
        )
    }

    public func sizeThatFits(
        _ proposal: ProposedViewSize,
        nsView field: NSTextField,
        context: Context
    ) -> CGSize? {
        var width = min(proposal.width ?? maxWidth, maxWidth)
        guard let cell = field.cell else {
            preconditionFailure("a text field made with a label has a cell")
        }
        func size(at width: CGFloat) -> NSSize {
            field.preferredMaxLayoutWidth = width
            return cell.cellSize(
                forBounds: NSRect(
                    x: 0,
                    y: 0,
                    width: width,
                    height: .greatestFiniteMagnitude
                )
            )
        }
        // No wider than the text on one line, which also bounds the search
        // below when neither the parent nor the caller sets a width.
        width = min(width, ceil(size(at: .greatestFiniteMagnitude).width))
        if balances {
            let height = size(at: width).height
            var narrow: CGFloat = 0
            while width - narrow > 0.5 {
                let middle = (narrow + width) / 2
                if size(at: middle).height > height {
                    narrow = middle
                }
                else {
                    width = middle
                }
            }
        }
        let fitted = size(at: width)
        // The view is as wide as its widest line, so the parent aligns the
        // text and its box matches the text it holds, as the board's does.
        return CGSize(
            width: min(ceil(fitted.width), width),
            height: ceil(fitted.height)
        )
    }
}
