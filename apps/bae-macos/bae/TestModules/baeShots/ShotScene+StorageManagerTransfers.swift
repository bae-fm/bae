import BaeKit
import SwiftUI

@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness
@testable import StorageManager

extension ShotScene {
    /// The Storage Manager over the board's releases with its fifth, Glass
    /// Harbor, queued, moving or stopped, or its sixth pinning, and over
    /// fourteen releases in each storage state (`mac.storage.window.*`).
    static let storageManagerTransferScenes: [ShotScene] = [
        ShotScene(
            id: "mac.storage.window.pin-queued",
            size: storageManagerSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            pinQueuedStage()
        },
        ShotScene(
            id: "mac.storage.window.pinning",
            size: storageManagerSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            pinningStage()
        },
        ShotScene(
            id: "mac.storage.window.move-failed",
            size: storageManagerSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            moveFailedStage()
        },
        ShotScene(
            id: "mac.storage.window.move-to-this-device-failed",
            size: storageManagerSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            moveToThisDeviceStage(
                status: .moveToThisDeviceFailed(error: connectionLost),
                state: .failed(error: connectionLost),
                download: { _ in nil }
            )
        },
        ShotScene(
            id: "mac.storage.window.move-to-this-device-queued",
            size: storageManagerSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            moveToThisDeviceStage(
                status: .movingToThisDevice(step: .queued),
                state: .queued,
                download: { _ in .waiting(kind: .moveToThisDevice) },
                summary: [
                    PreviewData.transferCount(
                        "core.queue.queued_to_move_to_this_device",
                        9,
                        .waiting
                    )
                ]
            )
        },
        ShotScene(
            id: "mac.storage.window.moving-to-mac",
            size: storageManagerSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            movingToThisDeviceStage()
        },
        ShotScene(
            id: "mac.storage.window.upload-queued",
            size: storageManagerSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            uploadStage(missing: nil)
        },
        ShotScene(
            id: "mac.storage.window.upload-waiting",
            size: storageManagerSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            uploadStage(missing: "01 Harbor Lights.flac")
        },
        ShotScene(
            id: "mac.storage.window.every-row-state",
            size: CGSize(width: 1_100, height: 648),
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            everyRowStateStage()
        },
    ]

    private static let connectionLost = "The network connection was lost."

    /// Glass Harbor's files with the cover and the cue sheet.
    private static let glassHarborFiles: [(String, UInt64)] = [
        ("01 Harbor Lights.flac", 34_100_000),
        ("02 The Long Way Home.flac", 38_900_000),
        ("03 Second Floor.flac", 28_200_000),
        ("04 Low Tide Hours.flac", 37_600_000),
        ("cover.jpg", 1_200_000),
        ("Glass Harbor.cue", 2_000),
    ]

    /// Glass Harbor's files with all seven of its tracks, as the boards of a
    /// move to This Mac draw them.
    private static let glassHarborMoveFiles: [(String, UInt64)] =
        Array(glassHarborFiles.prefix(4))
        + [
            ("05 Salt Glass.flac", 71_400_000),
            ("06 Harbor Wall.flac", 68_300_000),
            ("07 Breakwater.flac", 76_300_000),
        ] + glassHarborFiles.suffix(2)

    /// The board's releases with Glass Harbor's storage state `status` and
    /// its upload `upload`.
    private static func rows(
        glassHarbor status: BridgeStorageRowStatus,
        upload: BridgeReleaseUpload? = nil
    ) -> [BridgeStorageRow] {
        boardStorageRows.map { row in
            var row = row
            if row.id == "rel-row-5" {
                row.status = status
                row.release.upload = upload
            }
            return row
        }
    }

    static func inspectorFile(
        _ name: String,
        _ size: UInt64,
        download: BridgeFileDownload? = nil,
        upload: BridgeUploadFileState? = nil,
        problem: BridgeFileProblem? = nil
    ) -> BridgeStorageInspectorFile {
        BridgeStorageInspectorFile(
            id: name,
            originalFilename: name,
            fileSize: size,
            upload: upload.map {
                BridgeFileUpload(
                    fileId: "upload-\(name)",
                    state: $0,
                    pending: nil
                )
            },
            download: download,
            problem: problem
        )
    }

    private static func downloadOperation(
        releaseId: String,
        title: String,
        kind: BridgeDownloadKind,
        state: BridgeDownloadState
    ) -> BridgeDownloadOp {
        BridgeDownloadOp(
            releaseId: releaseId,
            kind: kind,
            fileCount: 9,
            totalSize: 356_000_000,
            release: BridgeQueuedRelease(title: title),
            createdAt: 0,
            state: state
        )
    }

    private static let inspectedGlassHarbor = BridgeInspectedRelease(
        id: "rel-row-5",
        title: "Glass Harbor",
        fileCount: 9,
        totalSize: 356_000_000
    )

    /// The window with `releaseId` selected and its inspector showing
    /// `transfers` above `files`.
    private static func inspectorStage(
        releaseId: String = "rel-row-5",
        rows: [BridgeStorageRow],
        transfers: [BridgeStorageInspectorTransfer],
        files: [BridgeStorageInspectorFile],
        streams: BoardTransferStreams? = nil,
        pinning: String = "rel-row-6"
    ) -> ShotStage {
        storageManagerStage(
            width: storageManagerSize.width,
            height: storageManagerSize.height,
            selected: releaseId,
            inspector: true,
            rows: rows,
            inspectors: [
                releaseId: BridgeStorageInspector(
                    transfers: transfers,
                    hasFiles: true,
                    files: files
                )
            ],
            streams: streams
                ?? BoardTransferStreams(
                    pinning: "rel-row-6",
                    pins: [
                        "rel-row-6": pinProgress(103_000_000, of: 344_000_000)
                    ]
                ),
            pinning: pinning
        )
    }

    /// How far a pin of `done` of `total` bytes has come.
    private static func pinProgress(
        _ done: UInt64,
        of total: UInt64
    ) -> BridgeDownloadTransferProgress {
        BridgeDownloadTransferProgress(
            bytesDone: done,
            bytesTotal: total,
            fraction: Double(done) / Double(total),
            throughputBps: 3_100_000
        )
    }

    private static func pinQueuedStage() -> ShotStage {
        let operation = downloadOperation(
            releaseId: "rel-row-5",
            title: "Glass Harbor",
            kind: .pin,
            state: .queued
        )
        return inspectorStage(
            rows: rows(glassHarbor: .pinning(step: .queued)),
            transfers: [
                .download(
                    operation: operation,
                    summary: [
                        PreviewData.transferCount(
                            "core.queue.queued_to_pin",
                            6,
                            .waiting
                        )
                    ]
                )
            ],
            files: glassHarborFiles.map {
                inspectorFile($0.0, $0.1, download: .waiting(kind: .pin))
            },
            streams: BoardTransferStreams(
                pinning: "rel-row-6",
                pins: ["rel-row-6": pinProgress(103_000_000, of: 344_000_000)]
            )
        )
    }

    private static func pinningStage() -> ShotStage {
        let operation = downloadOperation(
            releaseId: "rel-row-6",
            title: "Late Arrivals",
            kind: .pin,
            state: .active
        )
        let downloading = "01 Weather Report Card.flac"
        let waiting: [(String, UInt64)] = [
            ("02 Old Dog.flac", 22_000_000),
            ("03 Night Ferry.flac", 34_900_000),
            ("04 Slow Morning.flac", 71_800_000),
        ]
        return inspectorStage(
            releaseId: "rel-row-6",
            rows: boardStorageRows,
            transfers: [
                .download(
                    operation: operation,
                    summary: [
                        PreviewData.transferCount(
                            "core.queue.pinning",
                            1,
                            .moving
                        ),
                        PreviewData.transferCount(
                            "core.queue.queued_to_pin",
                            6,
                            .waiting
                        ),
                        PreviewData.transferCount(
                            "core.queue.pinned",
                            3,
                            .done
                        ),
                    ]
                )
            ],
            files: [
                inspectorFile(
                    downloading,
                    36_200_000,
                    download: .downloading(kind: .pin, fileId: downloading)
                )
            ]
                + waiting.map {
                    inspectorFile($0.0, $0.1, download: .waiting(kind: .pin))
                },
            streams: BoardTransferStreams(
                pinning: "rel-row-6",
                pins: ["rel-row-6": pinProgress(140_000_000, of: 344_000_000)],
                pinShares: [downloading: 0.3]
            )
        )
    }

    private static func moveFailedStage() -> ShotStage {
        let changed = "01 Harbor Lights.flac"
        return inspectorStage(
            rows: rows(glassHarbor: .moveFailed(fileName: changed)),
            transfers: [
                .moveFailed(
                    release: inspectedGlassHarbor,
                    changed: changed,
                    detail: nil
                )
            ],
            files: glassHarborFiles.map {
                inspectorFile(
                    $0.0,
                    $0.1,
                    problem: $0.0 == changed ? .originalChanged : nil
                )
            }
        )
    }

    /// Glass Harbor's move to This Mac, `state` in the download queue, with
    /// core's counts of its files.
    private static func moveToThisDeviceStage(
        status: BridgeStorageRowStatus,
        state: BridgeDownloadState,
        download: (String) -> BridgeFileDownload?,
        summary: [BridgeTransferCount]? = nil,
        rows glassHarborRows: [BridgeStorageRow]? = nil,
        streams: BoardTransferStreams? = nil,
        pinning: String = "rel-row-6"
    ) -> ShotStage {
        let operation = downloadOperation(
            releaseId: "rel-row-5",
            title: "Glass Harbor",
            kind: .moveToThisDevice,
            state: state
        )
        let files =
            state == .queued || state == .active
            ? glassHarborMoveFiles : glassHarborFiles
        return inspectorStage(
            rows: glassHarborRows ?? rows(glassHarbor: status),
            transfers: [.download(operation: operation, summary: summary)],
            files: files.map {
                inspectorFile($0.0, $0.1, download: download($0.0))
            },
            streams: streams,
            pinning: pinning
        )
    }

    private static func movingToThisDeviceStage() -> ShotStage {
        let downloading = "04 Low Tide Hours.flac"
        let stored = Set(glassHarborMoveFiles.prefix(3).map(\.0))
        return moveToThisDeviceStage(
            status: .movingToThisDevice(step: .running),
            state: .active,
            download: { name in
                if stored.contains(name) {
                    return .done
                }
                return name == downloading
                    ? .downloading(kind: .moveToThisDevice, fileId: name)
                    : .waiting(kind: .moveToThisDevice)
            },
            summary: [
                PreviewData.transferCount(
                    "core.queue.moving_to_this_device",
                    1,
                    .moving
                ),
                PreviewData.transferCount(
                    "core.queue.queued_behind_move",
                    5,
                    .waiting
                ),
                PreviewData.transferCount(
                    "core.queue.moved_to_this_device",
                    3,
                    .done
                ),
            ],
            // The sixth release's pin waits its turn behind the move.
            rows: rows(glassHarbor: .movingToThisDevice(step: .running))
                .map { row in
                    var row = row
                    if row.id == "rel-row-6" {
                        row.status = .pinning(step: .queued)
                    }
                    return row
                },
            streams: BoardTransferStreams(
                pinning: "rel-row-5",
                pins: [:],
                moves: [
                    "rel-row-5": BridgeMoveToThisDeviceProgress(
                        file: BridgeMoveToThisDeviceFileProgress(
                            bytesDone: 15_000_000,
                            bytesTotal: 37_600_000
                        ),
                        bytesDone: 116_000_000,
                        bytesTotal: 356_000_000,
                        fraction: 0.33
                    )
                ],
                moveShares: [downloading: 0.4]
            ),
            pinning: "rel-row-5"
        )
    }

    /// Glass Harbor's upload waiting its turn, or for the original file
    /// `missing`.
    private static func uploadStage(missing: String?) -> ShotStage {
        let upload = BridgeReleaseUpload(
            progress: BridgeUploadProgress(
                queued: 6,
                uploading: 0,
                activity: .queued
            ),
            summary: [
                PreviewData.transferCount(
                    "core.queue.queued_to_upload",
                    6,
                    .waiting
                )
            ],
            step: missing.map { .waitingForFile(fileName: $0) } ?? .queued
        )
        return inspectorStage(
            rows: rows(
                glassHarbor: .uploading(step: upload.step),
                upload: upload
            ),
            transfers: [
                .upload(release: inspectedGlassHarbor, upload: upload)
            ],
            files: glassHarborFiles.map {
                inspectorFile(
                    $0.0,
                    $0.1,
                    // While the move waits for one original, its other
                    // files are stored.
                    upload: missing == nil || $0.0 == missing
                        ? .waiting : nil,
                    problem: $0.0 == missing ? .originalMissing : nil
                )
            }
        )
    }

    /// The fourteen releases of the board that draws each storage state, one
    /// release in each.
    @MainActor
    private static let everyState: [BoardRow] = {
        @MainActor
        func row(
            _ title: String,
            _ status: BridgeStorageRowStatus
        ) -> BoardRow {
            let board: BoardRow
            if let listed = boardRows.first(where: { $0.title == title }) {
                board = listed
            }
            else if title == "Harbor Bells" {
                board = BoardRow(
                    title: title,
                    artist: "Odile Fen",
                    media: PreviewData.media(.cd),
                    status: status,
                    files: 10,
                    megabytes: 342,
                    added: "2026-11-02"
                )
            }
            else {
                board = BoardRow(
                    title: title,
                    artist: "Tomas Brell",
                    media: PreviewData.media(.cd),
                    status: status,
                    files: 11,
                    megabytes: 398,
                    added: "2026-09-14"
                )
            }
            return BoardRow(
                title: board.title,
                artist: board.artist,
                media: board.media,
                status: status,
                files: board.files,
                megabytes: board.megabytes,
                added: board.added
            )
        }
        return [
            row("Glass Harbor", .downloadFailed(error: connectionLost)),
            row("Northbound", .moveFailed(fileName: "01 Northbound.flac")),
            row(
                "Long Weekend",
                .moveToThisDeviceFailed(error: connectionLost)
            ),
            row("Field Recordings", .uploading(step: .sending)),
            row("Harbor Bells", .uploading(step: .queued)),
            row(
                "Small Hours",
                .uploading(
                    step: .waitingForFile(fileName: "01 Small Hours.flac")
                )
            ),
            row("Late Arrivals", .pinning(step: .running)),
            row("Paper Lanterns", .pinning(step: .queued)),
            row("Blue Room Sessions", .movingToThisDevice(step: .queued)),
            row("Low Tide Hours", .movingToThisDevice(step: .running)),
            row("Midnight Circuit", .pinning(step: .running)),
            row("Copper Sky", .onOneDevice),
            row("Driftwood", .pinned),
            row("Winter Kitchen", .inStorage),
        ]
    }()

    private static func everyRowStateStage() -> ShotStage {
        let uploads = [
            "Field Recordings": shotUpload(
                queued: 0,
                uploading: 1,
                step: .sending
            ),
            "Harbor Bells": shotUpload(
                queued: 10,
                uploading: 0,
                step: .queued
            ),
            "Small Hours": shotUpload(
                queued: 8,
                uploading: 0,
                step: .waitingForFile(fileName: "01 Small Hours.flac")
            ),
        ]
        let rows = everyState.enumerated()
            .map { offset, row in
                storageRow(
                    row,
                    releaseId: "rel-row-\(offset + 1)",
                    albumId: "album-row-\(offset + 1)",
                    upload: uploads[row.title],
                    picture: BridgeImageRef(
                        id: row.title,
                        version: "1",
                        imageType: .cover
                    )
                )
            }
        return storageManagerStage(
            width: 1_100,
            height: 648,
            columns: .everyState,
            rows: rows,
            uploadsWait: .metered,
            streams: BoardTransferStreams(
                pinning: "rel-row-7",
                pins: [
                    "rel-row-7": pinProgress(103_000_000, of: 344_000_000),
                    "rel-row-11": pinProgress(239_000_000, of: 398_000_000),
                ],
                moves: [
                    "rel-row-10": BridgeMoveToThisDeviceProgress(
                        file: nil,
                        bytesDone: 181_000_000,
                        bytesTotal: 402_000_000,
                        fraction: 0.45
                    )
                ]
            ),
            pinning: "rel-row-7"
        )
    }
}
