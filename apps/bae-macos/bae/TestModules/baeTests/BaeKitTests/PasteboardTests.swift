import AppKit
import BaeKitViews
import Testing

@Suite("Pasteboard")
struct PasteboardTests {
    @Test("copied text comes back as it was, as one plain text entry")
    func clipboardPreservesOneTokenPlainTextRoundTrip() throws {
        let pasteboard = NSPasteboard.withUniqueName()
        defer { pasteboard.releaseGlobally() }
        let text = "  Example file\nCafé  "

        #expect(Pasteboard.copy(text, to: pasteboard))

        let items = try #require(pasteboard.pasteboardItems)
        #expect(items.count == 1)
        #expect(items.first?.types == [.string])
        #expect(items.first?.string(forType: .string) == text)
    }
}
