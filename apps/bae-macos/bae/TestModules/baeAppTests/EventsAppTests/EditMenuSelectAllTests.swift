import AppKit
import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport

/// Edit ▸ Select All and Command-A in the running app: in the import list they
/// select every row the list shows, past the rows its pages have loaded, and
/// in a text field they select the field's text.
@MainActor
@Suite("Select All")
struct EditMenuSelectAllTests {
    @Test("Select All reaches every listed row and still selects text")
    func selectAllReachesEveryListedRowAndStillSelectsText() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.focus()
            try await run.showImport()
            let selectedAll = "\(ImportFixture.total) selected"
            // The list draws only the rows on screen, and the count it
            // reaches with Select All is the check that it lists every
            // candidate.
            try await run.settled("the list to show its rows") {
                try run.texts()
                    .contains { ImportFixture.state(ofFolder: $0.text) != nil }
            }

            try run.clickTopRowOfImportList()
            try run.key(.a, modifiers: .command)
            try await run.settled("\(selectedAll) to show") {
                try run.lists(selectedAll)
            }

            // One row selected: the all-rows selection is gone. The click
            // waits for the table to draw the rows selected.
            try await run.settled("the table to draw the selection") {
                try run.importTable().selectedRowIndexes.count > 1
            }
            try run.clickTopRowOfImportList()
            try await run.settled(
                "\(selectedAll) to go; \(run.selectionState())"
            ) {
                try !run.lists(selectedAll)
            }
            try await run.settled("Select All to be enabled") {
                try run.enabled(["Select All"], in: "Edit") == [
                    "Select All": true
                ]
            }
            try run.choose("Select All", in: "Edit")
            try await run.settled("\(selectedAll) to show") {
                try run.lists(selectedAll)
            }

            // One row selected again: the import screen shows its filter
            // field beside the list, which it does not with several rows
            // selected.
            try await run.settled("the table to draw the selection") {
                try run.importTable().selectedRowIndexes.count > 1
            }
            try run.clickTopRowOfImportList()
            try await run.settled(
                "\(selectedAll) to go; \(run.selectionState())"
            ) {
                try !run.lists(selectedAll)
            }
            try await run.assertCommandAInTheFilterFieldSelectsItsText()
        }
    }
}

extension GridWindow {
    /// Command-A in the filter field selects the field's text, which the next
    /// key replaces; the field is emptied after.
    func assertCommandAInTheFilterFieldSelectsItsText() async throws {
        let field = try await filterField()
        try click(
            at: CGPoint(
                x: field.x + field.width / 2,
                y: field.y + field.height / 2
            )
        )
        try await settled("the filter field to take the keys") {
            isEditingText
        }
        try type("Album")
        try await commandA()
        try type("Z")
        let editor = try #require(window.firstResponder as? NSTextView)
        let held = editor.string
        if held != "Z" {
            Issue.record("the field holds \(held.debugDescription)")
        }
        // The filter belongs to the library, not to the window: it is
        // emptied for the tests that follow.
        try await commandA()
        try key(.delete)
        try await settled("the filter to empty") {
            try lists("0 of \(ImportFixture.total)") == false
                && editor.string.isEmpty
        }
    }

    /// The import screen's filter field, once it shows.
    func filterField() async throws -> AccessibilityTree.Node {
        var filter: AccessibilityTree.Node?
        try await settled("the filter field to show") {
            filter =
                try AccessibilityTree.read(
                    of: window,
                    subject: "the window"
                )
                .nodes
                .first {
                    $0.subrole == "AXSearchField"
                        && [$0.title, $0.description].contains("Filter")
                }
            return filter != nil
        }
        return try #require(filter)
    }

    /// The import list's table.
    func importTable() throws -> NSTableView {
        let content = try #require(window.contentView)
        return try #require(
            SnapshotTestSupport.descendants(of: content)
                .compactMap { $0 as? NSTableView }
                .first { $0.accessibilityIdentifier() == "import-list" },
            "the window has no import list"
        )
    }

    /// Command-A, once the Edit menu's Select All is enabled for the
    /// responder that has the keys: the menu takes the key only then.
    func commandA() async throws {
        try await settled("Select All to be enabled for the field") {
            try enabled(["Select All"], in: "Edit") == ["Select All": true]
        }
        try key(.a, modifiers: .command)
    }

    /// What the table and the window say of the selection, for a failure.
    func selectionState() -> String {
        let table = try? importTable()
        let top = table.map { $0.convert($0.rect(ofRow: 0), to: nil) }
        return
            "the table has \(String(describing: table?.selectedRowIndexes.count)) rows selected, its top row at \(String(describing: top)) of a window \(window.frame.size); the window lists \(String(describing: try? texts().map(\.text).filter { $0.contains("selected") }))"
    }

    /// Clicks the import list's top row.
    func clickTopRowOfImportList() throws {
        let table = try importTable()
        let row = table.convert(table.rect(ofRow: 0), to: nil)
        try click(
            at: CGPoint(x: row.minX + 120, y: window.frame.height - row.midY)
        )
    }
}
