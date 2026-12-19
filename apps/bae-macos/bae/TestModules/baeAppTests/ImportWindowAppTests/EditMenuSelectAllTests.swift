import AppKit
import BaeKit
import FakeCore
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// Edit ▸ Select All and Command-A in the running app: in the import list they
/// select every row the list shows, past the rows its pages have loaded, and
/// in a text field they select the field's text.
@MainActor
@Suite("Select All")
struct EditMenuSelectAllTests {
    /// The candidates the list holds, past the rows of its first page.
    private static let total = 200

    /// A list of `titles` whose first page holds 32 of them, and which a
    /// filter narrows to no row.
    private static func fixture(titles: [String]) -> FakeImportList.Fixture {
        let rows = titles.prefix(32).map { ImportListFixture.item($0) }
        let total = UInt32(titles.count)
        return .init(
            summary: .init(hasWatchedFolders: true, hasGroups: false),
            entries: [.init(filter: .all, count: total, selectable: true)],
            list: { request in
                let narrowed = !request.view.filterText.isEmpty
                return .init(
                    rows: narrowed ? [] : rows,
                    count: .init(
                        rows: narrowed ? 0 : UInt64(total),
                        narrowed: narrowed
                            ? .init(shown: 0, total: total) : nil,
                        tabs: .init(pending: total, done: 0, skipped: 0)
                    )
                )
            },
            change: { _, _, _ in .init(opening: .top, left: []) }
        )
    }

    @Test("Select All reaches every listed row and still selects text")
    func selectAllReachesEveryListedRowAndStillSelectsText() async throws {
        let titles = (1...Self.total)
            .map { String(format: "Release %03d", $0) }
        let keys = titles.map { ImportListFixture.key(for: $0) }
        let prepare = { (fake: FakeImport) in
            fake.list.allKeys.change { $0 = { _ in keys } }
            fake.list.selectionSummary.change {
                $0 = { selected in
                    .init(
                        count: UInt64(selected.count),
                        single: nil,
                        offers: []
                    )
                }
            }
        }
        try await ImportListFixture.open(
            answers: Self.fixture(titles: titles),
            prepare: prepare
        ) { run in
            let selectedAll = "\(Self.total) selected"
            // The list draws only the rows on screen, and the count it
            // reaches with Select All is the check that it lists every
            // candidate.
            try await run.settled("the list to show its rows") {
                try run.lists("Release 001")
            }

            try await run.withKeyFocus {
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
                try await run.clickTopRowOfImportListToSelectItAlone()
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
                try await run.clickTopRowOfImportListToSelectItAlone()
                try await run.settled(
                    "\(selectedAll) to go; \(run.selectionState())"
                ) {
                    try !run.lists(selectedAll)
                }
                try await run.assertCommandAInTheFilterFieldSelectsItsText(
                    total: Self.total
                )
            }
        }
    }
}

extension HarnessWindow {
    /// Command-A in the filter field selects the field's text, which the next
    /// key replaces; the field is emptied after.
    func assertCommandAInTheFilterFieldSelectsItsText(total: Int)
        async throws
    {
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
        try await commandA()
        try key(.delete)
        try await settled("the filter to empty") {
            try !lists("0 of \(total)")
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

    /// Clicks the top row of a list with several rows selected, and returns
    /// once that row alone is selected: AppKit narrows the selection to it
    /// only when no drag or second click follows, some time after the click.
    func clickTopRowOfImportListToSelectItAlone() async throws {
        let table = try importTable()
        try clickTopRowOfImportList()
        try await Wait.until(
            "the table to select the top row alone",
            within: 5,
            notices: [
                Wait.Notice(
                    NSTableView.selectionDidChangeNotification,
                    of: table
                )
            ]
        ) {
            table.selectedRowIndexes == [0]
        }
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
