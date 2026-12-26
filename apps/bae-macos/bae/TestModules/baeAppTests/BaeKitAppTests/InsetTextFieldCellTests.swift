import AppKit
import BaeKit
import FakeCore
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

    @Test("an editor with no selection to colour reports a bug")
    func anEditorWithNoSelectionReportsABug() {
        let reporter = RecordingBugReporter()
        let cell = EditedInsetTextFieldCell(
            accent: .mint,
            bugs: EditBugs(reportingTo: BugReports(reporter), onBug: { _ in })
        )

        _ = cell.colouringSelection(of: PlainText(frame: .zero))

        #expect(reporter.operations == ["Colour a field's selection"])
    }

    /// The code field copies its cell to measure a code's lines, and the
    /// copy goes while the cell stays.
    @Test("a cell's reporter outlives a copy of the cell")
    func theReporterOutlivesACopyOfTheCell() {
        weak var reporter: RecordingBugReporter?
        let cell: EditedTextFieldCell
        do {
            let made = RecordingBugReporter()
            reporter = made
            cell = EditedTextFieldCell(
                accent: .mint,
                bugs: EditBugs(reportingTo: BugReports(made), onBug: { _ in })
            )
        }

        autoreleasepool { _ = cell.copy() }

        #expect(reporter != nil)
        withExtendedLifetime(cell) {}
    }
}

/// A field editor that is no `NSTextView`, so it has no selection to colour.
private final class PlainText: NSText {}
