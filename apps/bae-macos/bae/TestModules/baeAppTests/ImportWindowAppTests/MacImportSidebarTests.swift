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
            answers: Self.listing([Self.imported("Release 01", as: "album")]),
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

    /// A release arrives above the clicked one between the two clicks, and
    /// the table has not drawn it yet. The window's table draws each
    /// delivery at once, so the case clicks a second table of the same list,
    /// which draws what it was last told to.
    @Test("A double click on a row that moved opens the album of the row seen")
    func aDoublePressOnARowThatMovedOpensTheAlbumThePersonSaw() async throws {
        let seen = Self.imported("Release 01", as: "album")
        let arriving = Self.imported("Release 02", as: "other album")
        try await ImportListFixture.open(
            answers: Self.listing([seen]),
            prepare: Self.answerSelections
        ) { run in
            let shown = try #require(
                ImportListFixture.table(in: run).delegate
                    as? ImportCandidateTableCoordinator
            )
            var opened: [BridgeImportedRelease] = []
            let second = SecondTable(of: shown) { opened.append($0) }
            defer { second.close() }
            let (table, window) = (second.table, second.window)
            window.layoutIfNeeded()

            try await run.withKeyFocus {
                try await run.focus(window)
                try HostedInput.click(row: 0, in: table)
                run.handle.fakeImport.list.publish(
                    Self.answer([arriving, seen]),
                    for: try run.importRequest()
                )
                try await run.settled("the arriving release to reach the list")
                {
                    shown.list.row(at: 0)?.triageRow?.folderName
                        == "Release 02"
                }
                try HostedInput.click(row: 0, in: table, count: 2)

                #expect(opened.map(\.albumId) == ["album"])
            }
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
                let alert = try #require(run.window.attachedSheet)
                #expect(
                    try run.alertWords(in: alert)
                        .contains { $0.contains("Could not add folder") }
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                HostedInput.press(try run.button("OK", of: alert))
                try await run.settled("the alert to close") {
                    run.window.attachedSheet == nil
                }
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
    private static func imported(_ title: String, as albumId: String)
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

    private nonisolated static func answer(_ rows: [BridgeImportListItem])
        -> FakeImportList.Answer
    {
        .init(
            rows: rows,
            count: .init(
                rows: UInt64(rows.count),
                narrowed: nil,
                tabs: .init(pending: UInt32(rows.count), done: 0, skipped: 0)
            )
        )
    }

    /// A list whose Found tab shows `rows`.
    private static func listing(_ rows: [BridgeImportListItem])
        -> FakeImportList.Fixture
    {
        .init(
            summary: .init(hasWatchedFolders: true, hasGroups: false),
            entries: [
                .init(filter: .all, count: UInt32(rows.count), selectable: true)
            ],
            list: { _ in answer(rows) },
            change: { _, _, _ in .init(opening: .top, left: []) }
        )
    }
}

/// A table of another's list in a window of its own, which draws the rows the
/// list holds now and nothing that arrives later. A double click on a release
/// it draws calls `open`.
@MainActor
private struct SecondTable {
    let table = ImportCandidateTableView()
    let window: NSWindow
    private let coordinator: ImportCandidateTableCoordinator

    init(
        of shown: ImportCandidateTableCoordinator,
        open: @escaping (BridgeImportedRelease) -> Void
    ) {
        table.addTableColumn(
            NSTableColumn(identifier: NSUserInterfaceItemIdentifier("entry"))
        )
        let scroll = NSScrollView(
            frame: NSRect(x: 0, y: 0, width: 400, height: 300)
        )
        scroll.documentView = table
        coordinator = ImportCandidateTableCoordinator(
            list: shown.list,
            importStore: shown.importStore,
            listSlot: shown.listSlot,
            actions: ImportListEntryActions(
                onSetGroupExpanded: { _, _ in },
                onCombineFolder: { _ in },
                onSeparate: { _ in },
                onShowInLibrary: open,
                onPerform: { _ in },
                menuOffers: shown.actions.menuOffers
            ),
            environment: shown.environment,
            onPersonSelected: {},
            counting: nil
        )
        coordinator.attach(
            table,
            in: scroll,
            reveals: Empty().eraseToAnyPublisher()
        )
        window = NSWindow(
            contentRect: scroll.frame,
            styleMask: [.titled],
            backing: .buffered,
            defer: false
        )
        window.isReleasedWhenClosed = false
        window.contentView = scroll
        coordinator.update(
            list: shown.list,
            rows: ImportCandidateTableRows(
                count: shown.list.positionCount,
                revision: shown.list.contentRevision
            ),
            shownSelected: [],
            revealing: false
        )
    }

    func close() {
        coordinator.detach()
        window.close()
    }
}
