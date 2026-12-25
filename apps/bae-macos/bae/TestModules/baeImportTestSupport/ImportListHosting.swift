import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import SwiftUI
import Testing

@testable import ImportWindow
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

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

    /// The number of candidates the fake lists on Found.
    static let fixtureCandidateCount = 200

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

    /// Releases whose titles are `name` and a number from 000.
    nonisolated static func releases(_ name: String, _ count: Int)
        -> [BridgeImportListItem]
    {
        (0..<count)
            .map { index in
                let title = String(format: "%@ %03d", name, index)
                return row(title, album: title)
            }
    }

    /// Runs the test with a fresh import list of `count` releases, which
    /// answers with pages of rows.
    static func withApp<Value>(
        releases count: Int = fixtureCandidateCount,
        _ body: (AppImportList) async throws -> Value
    ) async throws -> Value {
        let rows = Recorded(releases("Release", count))
        let handle = FakeAppHandle(albumRows: [])
        let importing = handle.fakeImport
        importing.list.fixture.change {
            $0 = .init(
                summary: .init(hasWatchedFolders: true, hasGroups: false),
                entries: [],
                pages: true,
                list: { request in answer(rows.value, for: request) },
                change: { _, _, _ in .init(opening: .top, left: []) }
            )
        }
        importing.list.selectionSummary.change {
            $0 = { selected in
                .init(
                    count: 1,
                    single: .candidate(key: selected[0]),
                    offers: []
                )
            }
        }
        if case .candidate(_, let first, _)? = rows.value.first {
            let reads = MappingFixtures.reads(
                mapping: nil,
                candidateKey: first.candidateKey,
                folderName: first.folderName
            )
            importing.candidates.deliver(
                FakeImportCandidates.Candidate(reads),
                for: first.candidateKey
            )
        }
        return try await GridHost.alone {
            try await FakeApp.with(handle: handle) { app in
                let stores = try await AppStores.read(fake: app.line) {
                    AppHost.installed($0, in: .mainWindow, over: app.service)
                }
                try #require(stores.importList.list?.positionCount == count)
                return try await body(
                    AppImportList(app: app, stores: stores, rows: rows)
                )
            }
        }
    }

    nonisolated static func answer(
        _ rows: [BridgeImportListItem],
        for request: BridgeImportListRequest
    ) -> FakeImportList.Answer {
        let visible = request.view.tab == .pending ? rows : []
        return .init(
            rows: visible,
            count: .init(
                rows: UInt64(visible.count),
                narrowed: request.view.filterText.isEmpty
                    ? nil
                    : .init(
                        shown: UInt32(visible.count),
                        total: UInt32(rows.count)
                    ),
                tabs: .init(pending: UInt32(rows.count), done: 0, skipped: 0)
            )
        )
    }

    nonisolated static func row(_ folder: String, album: String)
        -> BridgeImportListItem
    {
        .candidate(
            stableKey: folder,
            row: .init(
                candidateKey: Data(folder.utf8),
                folderName: folder,
                watchedFolderPath: Data("/imports".utf8),
                actionable: true,
                placement: .pending,
                live: .init(
                    identifying: nil,
                    offers: [],
                    badge: nil,
                    status: nil
                ),
                cover: nil,
                importStatus: nil,
                metadataProvenance: nil,
                reading: .prefilled(album: .titleAlone(title: album))
            ),
            group: nil
        )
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

    /// The list's table.
    static func table(in host: NSView) throws -> ImportCandidateTableView {
        try #require(
            host.firstDescendant(ofType: ImportCandidateTableView.self)
        )
    }
}

/// The app's own import list, hosted in windows of its own.
@MainActor
struct AppImportList {
    let app: FakeApp
    let stores: AppStores
    let rows: Recorded<[BridgeImportListItem]>

    var slot: ImportListSlot { stores.importList }

    /// Host `view` in the app's environment, framed to `size`, for the length
    /// of `body`.
    func hosting<Value>(
        _ view: some View,
        size: NSSize,
        _ body: (NSWindow, HostedView<AnyView>) async throws -> Value
    ) async throws -> Value {
        try await SnapshotTestSupport.withHostedWindow(
            AppHost.installed(view, in: .mainWindow, over: app.service),
            size: size,
            fake: app.line,
            body
        )
    }

    /// Delivers the selected candidate and its list row after its draft changes.
    func changeTitle(
        of row: BridgeTriageRow,
        at position: Int,
        to title: String
    ) throws {
        let importing = app.handle.fakeImport
        var candidate = try #require(
            importing.candidates.candidates.value[row.candidateKey]
        )
        var summary = try #require(candidate.summary)
        summary.metadataDraft.albumTitle = title
        candidate.summary = summary
        importing.candidates.deliver(candidate, for: row.candidateKey)
        var updated = rows.value
        updated[position] = ImportListHosting.row(
            row.folderName,
            album: title
        )
        try deliver(updated)
    }

    /// Replaces the list's rows, and publishes them to the reads of the list
    /// on screen.
    func deliver(_ items: [BridgeImportListItem]) throws {
        let request = try #require(slot.current?.request)
        rows.change { $0 = items }
        app.handle.fakeImport.list.publish(
            ImportListHosting.answer(items, for: request),
            for: request
        )
    }

    func settled(in window: NSWindow) async throws {
        try await Wait.untilSettled(window: window, fake: app.line)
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
