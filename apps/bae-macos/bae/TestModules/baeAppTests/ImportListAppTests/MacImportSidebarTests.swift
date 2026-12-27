import AppKit
import BaeKit
import BaeKitServices
import Combine
import FakeCore
import Foundation
import Testing

@testable import ImportWindow
@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("The import sidebar")
struct MacImportSidebarTests {
    @Test("A double click on an imported release opens its album")
    func aDoublePressOpensAnImportedRowsAlbum() async throws {
        try await ImportListFixture.open(
            answers: ImportPaneFixture.fixture(rows: [
                Self.imported("Release 01", as: "album")
            ]),
            prepare: Self.answerSelections
        ) { run in
            let table = try ImportListFixture.table(in: run)

            // A table in a window that isn't key drops the press.
            try await run.withKeyFocus {
                let over = try await run.overBudget(
                    .importList(.openImportedAlbum),
                    settling: "the imported release's album to open",
                    until: { run.target.uiStore.activeSection == .library }
                ) {
                    try HostedInput.doubleClick(row: 0, in: table)
                }

                #expect(run.target.uiStore.selectedAlbumId == "album")
                #expect(
                    run.target.uiStore.selectedReleaseIdByAlbum["album"]
                        == "album pressing"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Typing letters that name no release keeps the selection")
    func typingLettersThatNameNoReleaseKeepsTheSelection() async throws {
        func answer(_ fake: FakeImport) {
            Self.answerSelections(fake)
            fake.list.releaseTypedAnswer.change { $0 = { _, _, _, _ in nil } }
        }
        try await ImportListFixture.open(prepare: answer) { run in
            let table = try ImportListFixture.table(in: run)
            let writes = run.handle.fakeImport.list.selectionWrites

            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: 1, in: table)
                try await run.settled("the second release to be selected") {
                    table.selectedRowIndexes == [1]
                }
                let before = writes.all
                let over = try await run.overBudget(
                    .importList(.typeUnmatchedLetters),
                    settling: "core to be asked for the letters",
                    until: {
                        run.calls("importList.releaseTyped").last?
                            .hasSuffix(", xq, false") == true
                    }
                ) {
                    try HostedInput.type("xq", in: run.window)
                }

                #expect(table.selectedRowIndexes == [1])
                #expect(writes.all == before)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// The release the letters name is far below the rows in view, so only
    /// core can say which one it is.
    @Test("Typing the start of a release's name selects it alone")
    func typingAReleasesNameSelectsItAlone() async throws {
        let releases =
            (1...60).map { ImportListFixture.item("Release \($0)") }
            + [ImportListFixture.item("Third release")]
        let named = ImportListFixture.key(for: "Third release")
        func answer(_ fake: FakeImport) {
            Self.answerSelections(fake)
            fake.list.releaseTypedAnswer.change {
                $0 = { _, _, _, _ in
                    BridgeImportListRelease(candidateKey: named, position: 60)
                }
            }
        }
        try await ImportListFixture.open(
            answers: ImportPaneFixture.fixture(rows: releases),
            prepare: answer
        ) { run in
            let table = try ImportListFixture.table(in: run)
            let writes = run.handle.fakeImport.list.selectionWrites

            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: 0, in: table)
                try await run.settled("the first release to be selected") {
                    table.selectedRowIndexes == [0]
                }
                let before = writes.all.count
                let over = try await run.overBudget(
                    .importList(.typeReleaseName),
                    settling: "the typed release to be selected and shown",
                    until: {
                        run.calls("importList.releaseTyped").last?
                            .hasSuffix(", thi, true") == true
                            && table.selectedRowIndexes == [60]
                            && table.rows(in: table.visibleRect).contains(60)
                    }
                ) {
                    try HostedInput.type("thi", in: run.window)
                }

                #expect(writes.all.dropFirst(before) == [[named]])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// A release arrives above the clicked one between the two clicks, and
    /// the table has not drawn it yet.
    @Test("A double click on a row that moved opens the album of the row seen")
    func aDoublePressOnARowThatMovedOpensTheAlbumThePersonSaw() async throws {
        try await Self.openSecondTable { second in
            try HostedInput.click(row: 0, in: second.table)
            try await second.moveTheRowsDown()
            try HostedInput.click(row: 0, in: second.table, count: 2)

            #expect(
                second.opened.map(\.albumId) == ["album"],
                second.drawsImportedRelease(at: 0)
                    ? "AppKit sent the table no double action"
                    : "the double action found no imported release on the row"
            )
        }
    }

    /// A release arrives above a row before the click on it, and the table
    /// has not drawn it yet.
    @Test("A click on a row that moved selects the release seen")
    func aPressOnARowThatMovedSelectsTheReleaseThePersonSaw() async throws {
        try await Self.openSecondTable { second in
            try await second.moveTheRowsDown()
            let screen = try ImportListFixture.table(in: second.run)
            let over = try await second.run.overBudget(
                .importList(.clickMovedRow)
            ) {
                try HostedInput.click(row: 0, in: second.table)
            }

            // The arriving release is above it on the screen.
            #expect(screen.selectedRowIndexes == [1])
            let seen = [ImportListFixture.key(for: "Release 01")]
            #expect(second.selectionWrites.last == seen)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Open the Import screen over `rows`, and a second table
    /// of its list. The screen's own table draws each delivery at once, so a
    /// case that clicks a row the list has moved clicks the second table,
    /// which draws what it was last told to.
    static func openSecondTable(
        rows: [BridgeImportListItem] = [imported("Release 01", as: "album")],
        _ body: (SecondTable) async throws -> Void
    ) async throws {
        let keys = rows.compactMap(\.selectionKey)
        func answer(_ fake: FakeImport) {
            answerSelections(fake)
            fake.list.rangeKeys.change {
                $0 = { _, from, to in
                    Array(keys.drop { $0 != from }.prefix { $0 != to }) + [to]
                }
            }
        }
        try await ImportListFixture.open(
            answers: ImportPaneFixture.fixture(rows: rows),
            prepare: answer
        ) { run in
            let second = try SecondTable(in: run, rows: rows)
            defer { second.close() }
            second.window.layoutIfNeeded()
            second.window.orderFront(nil)

            try await body(second)
        }
    }

    @Test("A folder picker that fails says so")
    func aFolderPickerThatFailsSaysSo() async throws {
        try await ImportListFixture.open { run in
            // The error alert shows in the window the app takes for its main
            // one.
            run.window.identifier = ErrorAlertWindow.main.identifier
            let entry = ImportFolderEntry(
                importer: Importer(addWatchedFolder: { _ in
                    Issue.record("a failed picker adds no folder")
                }),
                uiStore: run.target.uiStore
            )
            try await run.withKeyFocus {
                let over = try await run.overBudget(
                    .importList(.failFolderPicker),
                    settling: "the failure's alert to open",
                    until: { run.window.attachedSheet != nil }
                ) {
                    entry.take(.failure(CocoaError(.fileReadNoPermission)))
                }
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                try await run.closeAlert(saying: "Could not add folder")
            }
        }
    }

    @Test("A navigation to a folder of the list selects it")
    func aRevealSelectsItsFolder() async throws {
        try await ImportListFixture.open(prepare: Self.answerSelections) {
            run in
            let table = try ImportListFixture.table(in: run)
            let key = ImportListFixture.key(for: "Release 03")

            let over = try await run.overBudget(
                .importList(.revealCandidate),
                settling: "the reveal to select the folder",
                until: { table.selectedRowIndexes == [2] }
            ) {
                run.target.uiStore.navigateToImportCandidate(key)
            }

            #expect(
                run.handle.fakeImport.list.selectionWrites.all.last == [key]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A screen reader reads the sidebar from the tabs down")
    func theSidebarIsReadInOrder() async throws {
        try await ImportListFixture.open { run in
            let expected = [
                "Found, 3", "Imported, 0", "Skipped, 0", "Filter",
                "Sorting, filtering and watched folders", "Release 01",
                "Release 02", "Release 03",
            ]

            let read = try run.nodes()
                .compactMap { node in
                    run.words(node)
                        .compactMap { words in
                            expected.first {
                                words == $0 || words.hasPrefix("\($0), ")
                            }
                        }
                        .first
                }

            var first: [String] = []
            for name in read where !first.contains(name) { first.append(name) }
            #expect(first == expected, "\(run.shownWords())")
        }
    }

    private static func answerSelections(_ fake: FakeImport) {
        fake.list.selectionSummary.change {
            $0 = { keys in
                .init(count: UInt64(keys.count), single: nil, offers: [])
            }
        }
    }

    /// Found's row for `title`, imported as `albumId`.
    static func imported(_ title: String, as albumId: String)
        -> BridgeImportListItem
    {
        guard
            case .candidate(let key, var row, let group) =
                ImportListFixture.item(title)
        else { preconditionFailure("a fixture item is a release") }
        row.importStatus = .complete(
            release: .init(releaseId: "\(albumId) pressing", albumId: albumId)
        )
        return .candidate(stableKey: key, row: row, group: group)
    }
}

/// A table of the screen's list in a window of its own, which draws the rows
/// the list holds now and nothing that arrives later.
///
/// AppKit's table drops a press in a window that can become key and is not,
/// and another process can take the Mac's key focus at any moment, even during
/// a test's foreground turn: macOS opens a panel that does so while it checks a
/// new program. This window can never become key, so its table takes each press
/// and the test needs no key focus.
@MainActor
final class SecondTable {
    let table = ImportCandidateTableView()
    let window: NSWindow
    /// The releases whose albums the table asked to open.
    private(set) var opened: [BridgeImportedRelease] = []
    let run: HarnessWindow
    private let rows: [BridgeImportListItem]
    private let shown: ImportCandidateTableCoordinator
    private var coordinator: ImportCandidateTableCoordinator?

    init(in run: HarnessWindow, rows: [BridgeImportListItem]) throws {
        self.run = run
        self.rows = rows
        shown = try #require(
            ImportListFixture.table(in: run).delegate
                as? ImportCandidateTableCoordinator
        )
        table.allowsMultipleSelection = true
        table.addTableColumn(
            NSTableColumn(identifier: NSUserInterfaceItemIdentifier("entry"))
        )
        let scroll = NSScrollView(
            frame: NSRect(x: 0, y: 0, width: 400, height: 300)
        )
        scroll.documentView = table
        window = SnapshotTestWindow(
            contentRect: scroll.frame,
            styleMask: [.titled],
            backing: .buffered,
            defer: false
        )
        window.isReleasedWhenClosed = false
        window.animationBehavior = .none
        window.contentView = scroll
        try LeasedDisplay.put(window)
        let coordinator = ImportCandidateTableCoordinator(
            list: shown.list,
            importStore: shown.importStore,
            listSlot: shown.listSlot,
            actions: ImportListEntryActions(
                onSetGroupExpanded: { _, _ in },
                onCombineFolder: { _ in },
                onSeparate: { _ in },
                onRevealFolder: { _ in },
                onShowInLibrary: { [weak self] in self?.opened.append($0) },
                onPerform: { _ in },
                onShowError: shown.actions.onShowError,
                menuOffers: shown.actions.menuOffers
            ),
            environment: shown.environment,
            onPersonActed: {},
            counting: nil
        )
        coordinator.attach(
            table,
            in: scroll,
            reveals: Empty().eraseToAnyPublisher()
        )
        coordinator.update(
            list: shown.list,
            rows: ImportCandidateTableRows(
                count: shown.list.positionCount,
                revision: shown.list.contentRevision
            ),
            shownSelected: [],
            revealing: false
        )
        self.coordinator = coordinator
    }

    /// Whether `row`'s cell draws an imported release.
    func drawsImportedRelease(at row: Int) -> Bool {
        let cell = table.view(atColumn: 0, row: row, makeIfNecessary: false)
        return (cell as? ImportListEntryCell)?.shownItem?.triageRow?
            .importedRelease != nil
    }

    /// The selections written to core, in order.
    var selectionWrites: [[Data]] {
        run.handle.fakeImport.list.selectionWrites.all
    }

    /// Deliver a release above the ones the table draws, which this table is
    /// not told of.
    func moveTheRowsDown() async throws {
        run.handle.fakeImport.list.publish(
            ImportPaneFixture.answer(
                rows: [ImportListFixture.item("Arrival")] + rows
            ),
            for: try run.importRequest()
        )
        try await run.settled("the arriving release to reach the list") {
            self.shown.list.row(at: 0)?.triageRow?.folderName == "Arrival"
        }
    }

    func close() {
        coordinator?.detach()
        window.close()
    }
}
