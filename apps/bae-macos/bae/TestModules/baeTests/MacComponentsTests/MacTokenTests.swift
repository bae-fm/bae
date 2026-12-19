import AppKit
import BaeKit
import Testing

@testable import MacComponents

/// A token gives an assistive app its name with the look the chip draws it
/// in.
@Suite("MacToken")
@MainActor
struct MacTokenTests {
    @Test("the token's name reads in the body font and the accent")
    func nameReadsInItsFontAndAccent() throws {
        let accent = NSColor.systemPink
        let token = MacToken("Artist", accent: accent)
        let words = try #require(
            token.accessibilityAttributedString(
                for: NSRange(location: 0, length: 6)
            )
        )
        #expect(words.string == "Artist")
        let attributes = words.attributes(at: 0, effectiveRange: nil)
        let font = try #require(
            attributes[.accessibilityFont] as? [String: Any]
        )
        let body = ThemeText.body.nsFont
        #expect(
            font[NSAccessibility.FontAttributeKey.fontName.rawValue]
                as? String == body.fontName
        )
        #expect(
            (font[NSAccessibility.FontAttributeKey.fontSize.rawValue]
                as? NSNumber)?
                .doubleValue == Double(body.pointSize)
        )
        let color = try #require(attributes[.accessibilityForegroundColor])
        #expect(
            CFGetTypeID(color as CFTypeRef) == CGColor.typeID
                && CFEqual(color as CFTypeRef, accent.cgColor)
        )
    }

    @Test("a range past the name's end reads nothing")
    func rangePastTheEndReadsNothing() {
        let token = MacToken("Artist", accent: .systemPink)
        #expect(
            token.accessibilityAttributedString(
                for: NSRange(location: 2, length: 5)
            ) == nil
        )
    }
}
