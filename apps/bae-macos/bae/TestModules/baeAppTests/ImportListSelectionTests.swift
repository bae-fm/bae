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
            AppHost.installed(view, in: .mainWindow, over: service),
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
