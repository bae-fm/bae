import AppKit
import BaeKit
import BaeKitServices
import SwiftUI
import Testing

@testable import ImportWindow
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The list's rows selected through its table: each press and key changes
/// the keys the screen keeps, the table highlights the rows they name, and
/// Select All asks core for every row the list shows.
@Suite("Import list selection")
struct ImportListSelectionTests {
    @MainActor
    @Test("a click on a row selects it")
    func candidateCanBeSelected() async throws {
        try await ImportListHosting.withApp { app in
            try await app.hosting { table in
                let key = try #require(
                    ImportListHosting.candidateKey(app.slot.list?.row(at: 0))
                )
                try ImportListHosting.press(row: 0, in: table)

                try await Wait.until(notices: [.selection(of: table)]) {
                    table.selectedRowIndexes == [0]
                        && app.slot.selection.keys == [key]
                }
            }
        }
    }

    /// A click on the release listed under a group's header. The fixture
    /// library has no group (a group is a combination of folders the person
    /// made), so the list is a seeded one.
    @MainActor
    @Test("a click on a group member selects it")
    func groupedCandidateCanBeSelected() async throws {
        let uiStore = UiStore()
        uiStore.setImportCandidateTab(.pending)
        let store = PreviewData.importTabScene().store
        let slot = try await Self.selectingSlot(
            items: [
                .groupHeader(header: Self.groupHeader),
                PreviewData.candidateItem(
                    PreviewData.triageRowIdentified,
                    group: BridgeImportGroupMember(
                        header: Self.groupHeader,
                        last: true
                    )
                ),
            ],
            store: store,
            uiStore: uiStore
        )
        try await ImportListHosting.withList(
            store: store,
            slot: slot,
            uiStore: uiStore
        ) { table in
            try ImportListHosting.press(row: 1, in: table)

            try await Wait.until(notices: [.selection(of: table)]) {
                table.selectedRowIndexes == [1]
                    && slot.selection.keys == [
                        PreviewData.triageRowIdentified.candidateKey
                    ]
            }
        }
    }

    /// The table highlights the rows whose keys the screen keeps: a click
    /// replaces them, and the highlight follows at once.
    @MainActor
    @Test("the highlight follows the kept keys")
    func theHighlightFollowsTheKeptKeys() async throws {
        try await ImportListHosting.withApp { app in
            let first = try #require(
                ImportListHosting.candidateKey(app.slot.list?.row(at: 0))
            )
            let second = try #require(
                ImportListHosting.candidateKey(app.slot.list?.row(at: 1))
            )
            app.slot.selection.select([first])
            try await app.hosting { table in
                try await Wait.until { table.selectedRowIndexes == [0] }

                try ImportListHosting.press(row: 1, in: table)
                try await Wait.until(notices: [.selection(of: table)]) {
                    table.selectedRowIndexes == [1]
                        && app.slot.selection.keys == [second]
                }
            }
        }
    }

    /// Command-click adds a row and takes one out, keeping the rest.
    @MainActor
    @Test("a Command-click toggles its row in the kept keys")
    func commandClickToggles() async throws {
        try await ImportListHosting.withApp { app in
            let first = try #require(
                ImportListHosting.candidateKey(app.slot.list?.row(at: 0))
            )
            let second = try #require(
                ImportListHosting.candidateKey(app.slot.list?.row(at: 1))
            )
            let hidden = Data("/library/hidden".utf8)
            app.slot.selection.select([first, hidden])
            try await app.hosting { table in
                try await Wait.until { table.selectedRowIndexes == [0] }
                try ImportListHosting.press(
                    row: 1,
                    in: table,
                    modifiers: .command
                )

                try await Wait.until(notices: [.selection(of: table)]) {
                    table.selectedRowIndexes == [0, 1]
                }
                #expect(
                    app.slot.selection.keys == [first, second, hidden],
                    "a key whose row the list hides stays selected"
                )
            }
        }
    }

    /// A header is never selected: a press on one changes nothing, and the
    /// down arrow from the row above it goes on to the row past it. The
    /// fixture library has no group, so the list is a seeded one.
    @MainActor
    @Test("headers are skipped by clicks and the arrow keys")
    func headersAreNotSelected() async throws {
        let uiStore = UiStore()
        let store = PreviewData.importTabScene().store
        let header = PreviewData.groupHeader(
            key: BridgeFolderReleaseDecisionKey(
                watchedFolderPath: Data("/library".utf8),
                relativeFolder: Data("Group".utf8)
            ),
            name: "Group",
            entryCount: 1
        )
        let first = PreviewData.triageRowIdentified.candidateKey
        let slot = try await Self.selectingSlot(
            items: [
                PreviewData.candidateItem(PreviewData.triageRowIdentified),
                .groupHeader(header: header),
                PreviewData.candidateItem(
                    PreviewData.triageRowUnidentified,
                    group: BridgeImportGroupMember(header: header, last: true)
                ),
            ],
            store: store,
            uiStore: uiStore,
            selected: [first]
        )
        try await ImportListHosting.withList(
            store: store,
            slot: slot,
            uiStore: uiStore
        ) { table in
            let window = try #require(table.window)
            try ImportListHosting.press(row: 1, in: table)
            #expect(slot.selection.keys == [first])
            #expect(table.selectedRowIndexes == [0])

            #expect(HostedInput.focus(table, in: window))
            try HostedInput.keyDown(.downArrow, in: window)
            try await Wait.until(notices: [.selection(of: table)]) {
                table.selectedRowIndexes == [2]
            }
            #expect(
                slot.selection.keys == [
                    PreviewData.triageRowUnidentified.candidateKey
                ]
            )
        }
    }

    /// Edit ▸ Select All and Command-A go up the responder chain to the
    /// table, which asks core for every row the list's view shows rather
    /// than selecting the rows it has loaded.
    @MainActor
    @Test("Select All asks core for every shown row")
    func selectAllAsksCore() async throws {
        try await ImportListHosting.withApp { app in
            try await app.hosting { table in
                let window = try #require(table.window)
                #expect(HostedInput.focus(table, in: window))
                let responder = try #require(window.firstResponder)
                #expect(
                    responder.tryToPerform(
                        #selector(NSResponder.selectAll(_:)),
                        with: nil
                    )
                )

                try await Wait.until(notices: [.selection(of: table)]) {
                    app.slot.selection.keys.count
                        == ImportListHosting.fixtureCandidateCount
                }
                // The window loaded a few rows of the 200 the selection holds.
                try await Wait.until {
                    table.selectedRowIndexes.contains(0)
                }
            }
        }
    }

    /// A slot over `items`, with `selected` kept selected once the list has
    /// loaded.
    @MainActor
    private static func selectingSlot(
        items: [BridgeImportListItem],
        store: ImportStore,
        uiStore: UiStore,
        selected: Set<Data> = []
    ) async throws -> ImportListSlot {
        let source = MutableImportList(items: items)
        let slot = ImportListSlot(
            importStore: store,
            uiStore: uiStore,
            selection: ImportSelection(),
            makeHandle: { source.handle }
        )
        slot.startLoad()
        try await Wait.until {
            slot.list?.row(at: items.count - 1) != nil
        }
        slot.selection.select(selected)
        return slot
    }

    /// The header of a group, `Group`, under the library's folder.
    private static let groupHeader = PreviewData.groupHeader(
        key: BridgeFolderReleaseDecisionKey(
            watchedFolderPath: Data("/library".utf8),
            relativeFolder: Data("Group".utf8)
        ),
        name: "Group",
        entryCount: 1
    )
}

/// The import list hosted the way the import view hosts it, for tests that
/// drive its table.
@MainActor
enum ImportListHosting {
    /// The list wired the way the import view wires it, its rows' covers
    /// read from `imageStore` when given, else from the app's own.
    static func list(
        store: ImportStore,
        slot: ImportListSlot,
        uiStore: UiStore,
        imageStore: ImageStore? = nil
    ) -> some View {
        // The list draws once the queue's summary has landed, as in the app.
        if store.summary == nil {
            store.applySummary(settledSummary)
        }
        let sidebar = MacImportSidebarContainer(
            importStore: store,
            listSlot: slot,
            onAddFolder: {},
            onRemoveFolder: { _ in },
            onRefreshFolder: { _ in },
            onCombineFolder: { _ in },
            onSeparate: { _ in },
            onShowInLibrary: { _ in },
            onPerform: { _ in },
            onCancelAllIdentification: {},
            onCancelAllImports: {}
        )
        .environment(uiStore)
        guard let imageStore else { return AnyView(sidebar) }
        return AnyView(sidebar.environment(imageStore))
    }

    /// A summary of a queue with nothing watched and no narrowing.
    static let settledSummary = BridgeImportQueueSummary(
        hasWatchedFolders: false,
        hasGroups: false
    )

    /// How many candidates the run's fixture library watches.
    static let fixtureCandidateCount = 200

    /// The key of a candidate's row.
    static func candidateKey(_ item: BridgeImportListItem?) -> Data? {
        guard case .candidate(_, let row, _) = item else { return nil }
        return row.candidateKey
    }

    /// The first of the list's first twenty rows that reads a draft, which a
    /// typed title changes, and its position.
    static func firstDraftRow(
        in slot: ImportListSlot
    ) -> (position: Int, row: BridgeTriageRow)? {
        for position in 0..<20 {
            if case .candidate(_, let row, _)? = slot.list?.row(at: position),
                row.reading.album != nil
            {
                return (position, row)
            }
        }
        return nil
    }

    /// The app's own import list, on the candidates the run's fixture library
    /// watches, shown on Found with no filter, nothing selected and no place
    /// kept, and read from its top, for the length of `body`. The tests of a
    /// run share the app's stores, so `body` runs alone.
    static func withApp<Value>(
        _ body: (AppImportList) async throws -> Value
    ) async throws -> Value {
        try await GridHost.alone {
            let service = try await GridHost.service()
            let stores = try await AppStores.read()
            let slot = stores.importList
            slot.setTab(.pending)
            slot.setFilterText("")
            slot.setPendingFilter(.all)
            slot.selection.select([])
            slot.place = nil
            try await Wait.until(
                "the list to show Found with no filter: \(Self.describe(slot))"
            ) {
                let view = slot.current?.request.view
                return view?.tab == .pending && view?.filterText == ""
                    && view?.pendingFilter == .all
            }
            // A new order keeps the row on top on top, so a test before that
            // sorted the list anew leaves it read around that row, far from
            // its top, with no table to read the top.
            await slot.list?.reopen(at: 0)
            try await Wait.until(
                "the list to read Found's first rows: \(Self.describe(slot))"
            ) {
                slot.list?.idAt(0) != nil
            }
            return try await body(
                AppImportList(service: service, stores: stores)
            )
        }
    }

    /// What the slot shows: its view, its order, the positions its list has
    /// read, the rows it counts and whether a read failed.
    static func describe(_ slot: ImportListSlot) -> String {
        guard let current = slot.current else { return "no list" }
        let view = current.request.view
        let read = current.list.loadedEntries.map(\.position)
        return
            "tab \(view.tab), filter \"\(view.filterText)\", entry \(view.pendingFilter), order \(view.order), read \(read.first.map(String.init) ?? "none") to \(read.last.map(String.init) ?? "none"), top \(current.list.topPosition), \(current.list.positionCount) positions, read failed \(slot.sourceFailed)"
    }

    /// Host the list, wait for its table to lay out its rows, and hand the
    /// table to `body`.
    static func withList(
        store: ImportStore,
        slot: ImportListSlot,
        uiStore: UiStore,
        imageStore: ImageStore? = nil,
        size: NSSize = NSSize(width: 400, height: 320),
        _ body: (ImportCandidateTableView) async throws -> Void
    ) async throws {
        try await AppHostedWindow.with(
            list(
                store: store,
                slot: slot,
                uiStore: uiStore,
                imageStore: imageStore
            )
            .frame(width: size.width, height: size.height),
            in: .mainWindow,
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            try await body(try table(in: host))
        }
    }

    /// A press on `row`, through the table's own mouse handling.
    static func press(
        row: Int,
        in table: NSTableView,
        modifiers: NSEvent.ModifierFlags = []
    ) throws {
        let rect = table.rect(ofRow: row)
        try HostedInput.track(
            table,
            at: table.convert(NSPoint(x: rect.midX, y: rect.midY), to: nil),
            modifiers: modifiers
        )
    }

    /// The list's table.
    static func table(in host: NSView) throws -> ImportCandidateTableView {
        try #require(
            SnapshotTestSupport.descendants(of: host)
                .compactMap { $0 as? ImportCandidateTableView }
                .first
        )
    }
}

/// The app's own import list, hosted in windows of its own.
@MainActor
struct AppImportList {
    let service: bae.AppService
    let stores: AppStores

    var slot: ImportListSlot { stores.importList }

    /// Host `view` in the app's environment, framed to `size`, for the length
    /// of `body`.
    func hosting<Value>(
        _ view: some View,
        size: NSSize,
        _ body: (NSWindow, NSHostingView<AnyView>) async throws -> Value
    ) async throws -> Value {
        try await SnapshotTestSupport.withHostedWindow(
            AppHostedWindow.installed(view, in: .mainWindow, over: service),
            size: size,
            body
        )
    }

    /// Host the list in the app's environment, wait for its table to lay out
    /// its rows, and hand the table to `body`.
    func hosting(
        size: NSSize = NSSize(width: 400, height: 320),
        _ body: (ImportCandidateTableView) async throws -> Void
    ) async throws {
        try await Wait.until("the queue's summary to arrive") {
            stores.importStore.summary != nil
        }
        try await hosting(
            ImportListHosting.list(
                store: stores.importStore,
                slot: slot,
                uiStore: stores.uiStore
            )
            .frame(width: size.width, height: size.height),
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            try await body(try ImportListHosting.table(in: host))
        }
    }
}
