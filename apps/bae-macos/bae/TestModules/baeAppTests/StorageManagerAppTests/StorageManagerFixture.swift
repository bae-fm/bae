import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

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
        "Album 01",
        "Artist 01",
        .onOneDevice,
        actions: [.upload],
        files: 2,
        size: 30_000_000
    )
    static let cloud = row(
        2,
        "Album 02",
        "Artist 02",
        .inStorage,
        actions: [.pin, .moveToThisDevice],
        files: 3,
        size: 90_000_000
    )
    static let pinned = row(
        3,
        "Album 03",
        "Artist 03",
        .pinned,
        actions: [.unpin, .moveToThisDevice],
        files: 1,
        size: 10_000_000
    )
    static let biggest = row(
        4,
        "Album 04",
        "Artist 04",
        .onOneDevice,
        actions: [.upload],
        files: 4,
        size: 200_000_000
    )
    static let rows = [local, cloud, pinned, biggest]

    /// The name of the first file of the release `id` names.
    static func audioName(of id: String) -> String { "\(id) track.flac" }

    /// Opens the Storage manager in a window with its toolbar, as the app's
    /// Storage manager window is, and runs `body` once its table shows the
    /// releases.
    static func open(
        _ body: (HarnessWindow, StorageTable) async throws -> Void
    ) async throws {
        let handle = FakeAppHandle(
            albumRows: [],
            transfers: FakeTransfers.Fixture(
                storage: FakeStorageFixture(
                    rows: rows,
                    inspectors: Dictionary(
                        uniqueKeysWithValues: rows.map {
                            ($0.id, inspector($0))
                        }
                    )
                )
            )
        )
        try await HarnessWindow.open(
            handle: handle,
            bridging: .toolbars,
            configureWindow: { $0.title = "Storage manager" }
        ) {
            MacStorageWindow(initialInspectorPresented: true)
        } _: { run in
            try await run.settled("the table to show the releases") {
                (try? table(in: run))?.numberOfRows == rows.count
            }
            try await body(run, try table(in: run))
        }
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

    private static func inspector(_ row: BridgeStorageRow)
        -> BridgeStorageInspector
    {
        BridgeStorageInspector(
            transfers: [],
            hasFiles: true,
            files: [
                BridgeStorageInspectorFile(
                    id: "\(row.id)-audio",
                    originalFilename: audioName(of: row.id),
                    fileSize: row.release.totalSize,
                    upload: nil,
                    download: nil,
                    problem: nil
                )
            ]
        )
    }

    // swiftlint:disable:next function_parameter_count
    private static func row(
        _ index: Int,
        _ title: String,
        _ artist: String,
        _ status: BridgeStorageRowStatus,
        actions: [BridgeReleaseStorageAction],
        files: Int64,
        size: UInt64
    ) -> BridgeStorageRow {
        let releaseId = "rel-\(index)"
        let albumId = "album-\(index)"
        return BridgeStorageRow(
            release: BridgeReleaseSummary(
                id: releaseId,
                albumId: albumId,
                media: [],
                mediaTerms: bridgeMediaTerms(media: []),
                storageActions: actions,
                upload: nil,
                fileCount: files,
                totalSize: size,
                cover: nil
            ),
            album: BridgeAlbum(
                id: albumId,
                title: title,
                year: 2_001,
                isCompilation: false,
                artistLine: .named(artist),
                primaryReleaseId: releaseId,
                cover: nil
            ),
            status: status,
            cancelOnly: false,
            dateAdded: Date(
                timeIntervalSince1970: 1_700_000_000 + Double(index) * 86_400
            )
        )
    }
}
