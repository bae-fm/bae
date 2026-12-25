import AppKit
import BaeKit
import Testing

@Suite("Inset text field cell")
@MainActor
struct InsetTextFieldCellTests {
    /// A frame exactly as tall as a line of body type is the frame a `Text`
    /// draws that line in, so the cell draws in it as it is.
    @Test("a frame as tall as its body line is not moved")
    func aFrameAsTallAsItsLineIsNotMoved() throws {
        let cell = InsetTextFieldCell(textCell: "")
        cell.font = ThemeText.body.nsFont
        let font = try #require(cell.font)
        let line = (font.ascender - font.descender + font.leading)
            .rounded(.up)
        let frame = NSRect(x: 0, y: 0, width: 100, height: line)

        #expect(cell.inset(frame, in: NSTextField()) == frame)
    }
}
