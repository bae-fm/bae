import BaeKit
import SwiftUI

@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness
@testable import StorageManager

extension ShotScene {
    private static let storageStateSize = CGSize(width: 1_100, height: 608)

    /// The failure of a read of a library that is busy.
    private static let unread = BridgeError.Diagnostic(
        category: .databaseBusy,
        detail: "The library file is busy."
    )

    /// The Storage Manager over the board's releases filtered, searched,
    /// still loading, with a file selected, with the read of a file or of
    /// the release failed, and with a pin that failed
    /// (`mac.storage.window.*`).
    static let storageManagerStateScenes: [ShotScene] = [
        ShotScene(
            id: "mac.storage.window.cloud-only",
            size: storageStateSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            storageManagerStage(
                width: 1_100,
                height: 608,
                rows: boardStorageRows.filter {
                    switch $0.status {
                    case .inStorage, .pinned, .pinning: true
                    default: false
                    }
                },
                filter: .remote
            )
        },
        ShotScene(
            id: "mac.storage.window.filter-no-match",
            size: storageStateSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            storageManagerStage(
                width: 1_100,
                height: 608,
                rows: [],
                search: "zzz"
            )
        },
        ShotScene(
            id: "mac.storage.window.loading",
            size: storageStateSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            storageManagerStage(
                width: 1_100,
                height: 608,
                rows: Array(boardStorageRows.prefix(5)),
                loading: boardStorageRows.count - 5,
                unloadedSize: boardStorageRows.dropFirst(5)
                    .reduce(0) { $0 + $1.release.totalSize }
            )
        },
        ShotScene(
            id: "mac.storage.window.file-selected",
            size: storageStateSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            storageManagerStage(
                width: 1_100,
                height: 608,
                selected: "rel-row-4",
                inspector: true,
                files: ["rel-row-4": uploadingFiles.files],
                uploads: [uploadingFiles.upload],
                fileShares: uploadingFiles.shares,
                selectedFile: "rel-row-4-Field Recordings.log"
            )
        },
        ShotScene(
            id: "mac.storage.window.file-failed",
            size: storageStateSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            storageManagerStage(
                width: 1_100,
                height: 608,
                selected: "rel-row-4",
                inspector: true,
                files: ["rel-row-4": uploadingFiles.files],
                uploads: [uploadingFiles.upload],
                fileShares: uploadingFiles.shares,
                selectedFile: "rel-row-4-Field Recordings.log",
                fileFailure: unread
            )
        },
        ShotScene(
            id: "mac.storage.window.inspector-failed",
            size: storageStateSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            storageManagerStage(
                width: 1_100,
                height: 608,
                selected: "rel-row-4",
                inspector: true,
                uploads: [uploadingFiles.upload],
                inspectorFailure: unread
            )
        },
        ShotScene(
            id: "mac.storage.window.pin-failed",
            size: storageStateSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            pinFailedStage()
        },
    ]

    /// The board's fifth release, Glass Harbor, whose pin failed.
    private static func pinFailedStage() -> ShotStage {
        let error = BridgeError.Diagnostic(
            category: .network,
            detail: "The network connection was lost."
        )
        let rows = boardStorageRows.map { row in
            var row = row
            if row.id == "rel-row-5" {
                row.status = .downloadFailed(error: error)
            }
            return row
        }
        let failed = BridgeDownloadOp(
            releaseId: "rel-row-5",
            kind: .pin,
            fileCount: 9,
            totalSize: 356_000_000,
            release: BridgeQueuedRelease(title: "Glass Harbor"),
            createdAt: 0,
            state: .failed(error: error)
        )
        let files = [
            ("01 Harbor Lights.flac", 34_100_000),
            ("02 The Long Way Home.flac", 38_900_000),
            ("03 Second Floor.flac", 28_200_000),
            ("04 Low Tide Hours.flac", 37_600_000),
            ("cover.jpg", 1_200_000),
            ("Glass Harbor.cue", 2_000),
        ]
        .map { name, size in
            BridgeFile(
                id: "rel-row-5-\(name)",
                originalFilename: name,
                name: name,
                folder: nil,
                kind: name.hasSuffix(".cue")
                    ? .cueSheet : .audio(format: "FLAC"),
                fileSize: UInt64(size),
                contentType: "application/octet-stream",
                isImage: false,
                audioFormat: nil
            )
        }
        return storageManagerStage(
            width: 1_100,
            height: 608,
            selected: "rel-row-5",
            inspector: true,
            files: ["rel-row-5": files],
            rows: rows,
            downloads: [failed]
        )
    }
}
