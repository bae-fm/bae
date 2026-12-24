import AppKit
import Testing

extension NSWindow {
    /// Runs `act`, which makes this window's sheet close, then lays the window
    /// out and expects the sheet to still be up. AppKit runs a run loop of its
    /// own to close a sheet, and can crash when a layout pass starts one.
    func closeSheet(_ act: () throws -> Void) throws {
        let sheet = try #require(attachedSheet)
        try act()
        layoutIfNeeded()
        #expect(
            attachedSheet === sheet,
            "the window's layout closed its sheet"
        )
    }
}
