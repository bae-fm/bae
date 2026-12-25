import AppKit
import SwiftUI

extension LayoutDirection {
    /// A paragraph that reads in this layout's direction.
    public var paragraphStyle: NSParagraphStyle {
        let style = NSMutableParagraphStyle()
        style.baseWritingDirection =
            self == .rightToLeft ? .rightToLeft : .leftToRight
        return style
    }

    /// Has the whole of `text` read in this layout's direction.
    public func setDirection(of text: NSMutableAttributedString) {
        text.addAttribute(
            .paragraphStyle,
            value: paragraphStyle,
            range: NSRange(location: 0, length: text.length)
        )
    }
}
