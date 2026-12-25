import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import MacServices
@testable import StorageManager
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The Storage manager over a fake core whose library has four releases: two
/// on this Mac only, one in the cloud and one pinned here.
@MainActor
enum StorageManagerFixture {
    static let local = row(
        1,
        .onOneDevice,
        actions: [.upload],
        files: 2,
        size: 30_000_000
    )
    static let cloud = row(
        2,
        .inStorage,
        actions: [.pin, .moveToThisDevice],
        files: 3,
        size: 90_000_000
    )
    static let pinned = row(
        3,
        .pinned,
        actions: [.unpin, .moveToThisDevice],
        files: 1,
        size: 10_000_000
    )
    static let biggest = row(
        4,
        .onOneDevice,
        actions: [.upload],
        files: 4,
        size: 200_000_000
    )
    static let rows = [local, cloud, pinned, biggest]
    /// A second release pinned here, for a test that selects two.
    static let secondPinned = row(
        5,
        .pinned,
        actions: [.unpin, .moveToThisDevice],
        files: 1,
        size: 20_000_000
    )

    /// The name of the first file of the release `id` names.
    static func audioName(of id: String) -> String { "\(id) track.flac" }

    /// Opens the Storage manager over a library of `rows` and the upload
    /// queue `uploadQueue`, in a window with its toolbar, as the app's Storage
    /// manager window is, and runs `body` once its table shows the releases.
    /// The inspector lists the files that `files` names for a release, by
    /// release id, and one audio file for each other release.
    static func open(
        rows: [BridgeStorageRow] = rows,
        uploadQueue: BridgeUploadQueueRun? = nil,
        inspectorPresented: Bool = true,
        files: [String: [BridgeFile]] = [:],
        _ body: (HarnessWindow, StorageTable) async throws -> Void
    ) async throws {
        var storage = FakeStorageFixture(
            rows: rows,
            inspectors: Dictionary(
                uniqueKeysWithValues: rows.map {
                    ($0.id, inspector($0, files: files[$0.id]))
                }
            ),
            files: Dictionary(
                uniqueKeysWithValues: files.values.joined().map { ($0.id, $0) }
            )
        )
        storage.uploadQueue = uploadQueue
        let handle = FakeAppHandle(
            albumRows: [],
            transfers: FakeTransfers.Fixture(storage: storage)
        )
        try await HarnessWindow.open(
            handle: handle,
            bridging: StorageManagerWindowFrame.bridging,
            configureWindow: StorageManagerWindowFrame.configure,
            screen: {
                MacStorageWindow(initialInspectorPresented: inspectorPresented)
            },
            { run in
                try await run.settled("the table to show the releases") {
                    try table(in: run).numberOfRows == rows.count
                }
                try await body(run, try table(in: run))
            }
        )
    }

    static func table(in run: HarnessWindow) throws -> StorageTable {
        let content = try #require(run.window.contentView)
        return try #require(content.firstDescendant(ofType: StorageTable.self))
    }

    /// The toolbar's Filter field, the window's one editable text field.
    static func filterField(in run: HarnessWindow) throws -> NSTextField {
        let frame = try #require(run.window.contentView?.superview)
        return try #require(
            SnapshotTestSupport.descendants(of: frame)
                .compactMap { $0 as? NSTextField }
                .first { $0.isEditable },
            "the Storage manager's toolbar has no Filter field"
        )
    }

    /// The album titles the table's rows show, from top to bottom.
    static func shownTitles(in run: HarnessWindow) throws -> [String] {
        let titles = Set(rows.map(\.album.title))
        return try run.texts()
            .filter { titles.contains($0.text) }
            .sorted { $0.frame.minY < $1.frame.minY }
            .map(\.text)
    }

    /// Clicks the heading of the column titled `title`.
    static func clickHeading(_ title: String, of table: StorageTable) throws {
        let index = try #require(
            table.tableColumns.firstIndex { $0.title == title },
            "the table has no column titled \(title)"
        )
        try HostedInput.click(headingOf: index, in: table)
    }

    private static func inspector(
        _ row: BridgeStorageRow,
        files: [BridgeFile]?
    ) -> BridgeStorageInspector {
        let listed =
            files?
            .map {
                (id: $0.id, name: $0.originalFilename, size: $0.fileSize)
            }
            ?? [
                (
                    id: "\(row.id)-audio",
                    name: audioName(of: row.id),
                    size: row.release.totalSize
                )
            ]
        return BridgeStorageInspector(
            transfers: [],
            waitingFile: nil,
            hasFiles: true,
            files: listed.map {
                BridgeStorageInspectorFile(
                    id: $0.id,
                    originalFilename: $0.name,
                    fileSize: $0.size,
                    upload: nil,
                    download: nil,
                    problem: nil
                )
            }
        )
    }

    private static func row(
        _ index: Int,
        _ status: BridgeStorageRowStatus,
        actions: [BridgeReleaseStorageAction],
        files: Int64,
        size: UInt64
    ) -> BridgeStorageRow {
        PreviewData.storageRow(
            index: index,
            title: "Album 0\(index)",
            artist: "Artist 0\(index)",
            status: status,
            actions: actions,
            fileCount: files,
            totalSize: size
        )
    }
}
