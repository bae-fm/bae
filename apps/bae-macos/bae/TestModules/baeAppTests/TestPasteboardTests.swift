import AppKit
import Testing

/// The test app's general pasteboard is one of its own (`TestPasteboard`).
@MainActor
@Suite("The test app's pasteboard")
struct TestPasteboardTests {
    /// Reads only the pasteboard's name, so that a failing run leaves the
    /// clipboard of the Mac's person alone.
    @Test("the general pasteboard is not the Mac's")
    func generalPasteboardIsNotTheMacs() {
        #expect(NSPasteboard.general.name != NSPasteboard.Name.general)
    }
}
