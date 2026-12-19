import AppKit

extension NSAttributedString {
    /// The part `range` of `words`, drawn in `font` and `color`, as the
    /// accessibility API gives a text's words with their look: the font's
    /// name, family and size, and the colour. An element that draws its own
    /// words gives them so, as AppKit's text views do, so that an assistive
    /// app reads their look. Nil for a range past the words' end.
    public static func accessibilityWords(
        _ words: String,
        font: NSFont,
        color: CGColor,
        in range: NSRange
    ) -> NSAttributedString? {
        let whole = NSRange(location: 0, length: (words as NSString).length)
        guard NSIntersectionRange(whole, range) == range else { return nil }
        var described: [String: Any] = [
            NSAccessibility.FontAttributeKey.fontName.rawValue: font.fontName,
            NSAccessibility.FontAttributeKey.fontSize.rawValue:
                NSNumber(value: Double(font.pointSize)),
        ]
        if let family = font.familyName {
            described[NSAccessibility.FontAttributeKey.fontFamily.rawValue] =
                family
        }
        if let name = font.displayName {
            described[NSAccessibility.FontAttributeKey.visibleName.rawValue] =
                name
        }
        return NSAttributedString(
            string: (words as NSString).substring(with: range),
            attributes: [
                .accessibilityFont: described,
                .accessibilityForegroundColor: color,
            ]
        )
    }
}
