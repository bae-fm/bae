import BaeKit
import Foundation

@testable import bae

extension ShotScene {
    /// One of the board's Storage Manager rows.
    struct BoardRow {
        let title: String
        let artist: String
        let media: [BridgeMediaCount]
        let state: BridgeReleaseStorageState
        let status: BridgeStorageRowStatus
        let files: Int64
        let megabytes: UInt64
        let added: String
    }

    private static let boardRows: [BoardRow] = [
        BoardRow(
            title: "Blue Room Sessions",
            artist: "Ines Varga Trio",
            media: PreviewData.media(.cd),
            state: .inStorage(pinned: false),
            status: .inStorage,
            files: 12,
            megabytes: 412,
            added: "2026-10-02"
        ),
        BoardRow(
            title: "Copper Sky",
            artist: "Odile Fen",
            media: PreviewData.media(.cd),
            state: .onOneDevice,
            status: .onOneDevice,
            files: 11,
            megabytes: 388,
            added: "2026-10-04"
        ),
        BoardRow(
            title: "Driftwood",
            artist: "Mara Quill",
            media: PreviewData.media(.vinyl),
            state: .inStorage(pinned: true),
            status: .pinned,
            files: 8,
            megabytes: 301,
            added: "2026-09-21"
        ),
        BoardRow(
            title: "Field Recordings",
            artist: "Mara Quill",
            media: PreviewData.media(.cd, 2),
            state: .onOneDevice,
            status: .uploading,
            files: 24,
            megabytes: 902,
            added: "2026-11-06"
        ),
        BoardRow(
            title: "Glass Harbor",
            artist: "Ines Varga Trio",
            media: PreviewData.media(.cd),
            state: .inStorage(pinned: false),
            status: .inStorage,
            files: 9,
            megabytes: 356,
            added: "2026-08-30"
        ),
        BoardRow(
            title: "Late Arrivals",
            artist: "The Cold Assassins",
            media: PreviewData.media(.cd),
            state: .inStorage(pinned: false),
            status: .pinning(step: .running),
            files: 10,
            megabytes: 344,
            added: "2026-10-12"
        ),
        BoardRow(
            title: "Low Tide Hours",
            artist: "Mara Quill",
            media: PreviewData.media(.cd),
            state: .inStorage(pinned: false),
            status: .inStorage,
            files: 10,
            megabytes: 402,
            added: "2026-07-14"
        ),
        BoardRow(
            title: "Northbound",
            artist: "Mara Quill",
            media: PreviewData.media(.cd),
            state: .onOneDevice,
            status: .onOneDevice,
            files: 12,
            megabytes: 415,
            added: "2026-11-01"
        ),
        BoardRow(
            title: "Paper Lanterns",
            artist: "The Cold Assassins",
            media: PreviewData.media(.vinyl),
            state: .inStorage(pinned: false),
            status: .inStorage,
            files: 9,
            megabytes: 288,
            added: "2026-06-03"
        ),
        BoardRow(
            title: "Long Weekend",
            artist: "The Cold Assassins",
            media: PreviewData.media(.cd),
            state: .inStorage(pinned: false),
            status: .inStorage,
            files: 11,
            megabytes: 377,
            added: "2026-05-19"
        ),
        BoardRow(
            title: "Small Hours",
            artist: "Tomas Brell",
            media: PreviewData.media(.cd),
            state: .inStorage(pinned: false),
            status: .inStorage,
            files: 8,
            megabytes: 265,
            added: "2026-04-28"
        ),
        BoardRow(
            title: "Winter Kitchen",
            artist: "Odile Fen",
            media: PreviewData.media(.cd),
            state: .inStorage(pinned: true),
            status: .pinned,
            files: 10,
            megabytes: 331,
            added: "2026-03-02"
        ),
    ]

    /// The twelve releases the board's Storage Manager lists, release `n` as
    /// `rel-row-n` in the order the board lists them.
    static let boardStorageRows: [BridgeStorageRow] = boardRows.enumerated()
        .map { offset, row in
            storageRow(
                row,
                releaseId: "rel-row-\(offset + 1)",
                albumId: "album-row-\(offset + 1)",
                upload: row.status == .uploading
                    ? shotUpload(queued: 0, uploading: 1) : nil,
                picture: BridgeImageRef(
                    id: row.title,
                    version: "1",
                    imageType: .cover
                )
            )
        }

    /// The twelve releases with each of `releaseIds` pinned, for a board
    /// that draws one of them pinned where the others draw it in the cloud.
    static func boardStorageRows(
        drawingPinned releaseIds: Set<String>
    ) -> [BridgeStorageRow] {
        boardStorageRows.map { row in
            var row = row
            if releaseIds.contains(row.id) {
                row.release.storageState = .inStorage(pinned: true)
                row.status = .pinned
            }
            return row
        }
    }

    /// The queues the board's footer shows: the files being uploaded and the
    /// release `pinning` being pinned, with no export.
    static func boardStorageQueues(pinning: String)
        -> PreviewData.PreviewStorageQueues
    {
        PreviewData.PreviewStorageQueues(
            uploads: BridgeUploadQueueRun(wait: nil),
            downloads: BridgeReleaseQueueRun(wait: nil, active: pinning),
            outputs: nil
        )
    }

    /// A row of the Storage Manager's table: `row` as release `releaseId` of
    /// album `albumId`, with `upload` where its files are being sent and
    /// `picture` as the release's cover.
    static func storageRow(
        _ row: BoardRow,
        releaseId: String,
        albumId: String,
        upload: BridgeReleaseUpload? = nil,
        picture: BridgeImageRef? = nil
    ) -> BridgeStorageRow {
        let transitioning =
            upload != nil || row.status == .uploading
            || row.status == .pinning(step: .running)
        guard
            let added = ISO8601DateFormatter()
                .date(from: "\(row.added)T12:00:00Z")
        else {
            preconditionFailure("the row's date is written as YYYY-MM-DD")
        }
        return BridgeStorageRow(
            release: BridgeReleaseSummary(
                id: releaseId,
                albumId: albumId,
                media: row.media,
                mediaTerms: bridgeMediaTerms(media: row.media),
                storageState: row.state,
                storageActions: [],
                upload: upload,
                transitioning: transitioning,
                fileCount: row.files,
                totalSize: row.megabytes * 1_000_000,
                cover: picture
            ),
            album: BridgeAlbum(
                id: albumId,
                title: row.title,
                year: nil,
                isCompilation: false,
                artistLine: .named(row.artist),
                primaryReleaseId: releaseId,
                cover: nil
            ),
            status: row.status,
            cancelOnly: transitioning,
            dateAdded: added
        )
    }
}

/// The streams the board's Storage Manager footer reads: the release
/// `pinning` pins at 3.1 MB/s, the files being uploaded go at 6.4 MB/s, and
/// the release `exporting`, when there is one, is 42 percent written. A file
/// in `fileShares`, by its upload's file id, is that share sent.
@MainActor
struct BoardTransferStreams {
    let downloads: DownloadStore
    let outputs: OutputStore
    let outbox: OutboxStore

    init(
        pinning: String,
        exporting: String? = nil,
        fileShares: [String: Double] = [:]
    ) {
        downloads = DownloadStore(
            releaseProgress: .downloads(
                holding: [
                    pinning: BridgeDownloadTransferProgress(
                        bytesDone: 140_000_000,
                        bytesTotal: 367_000_000,
                        fraction: 140.0 / 367.0,
                        throughputBps: 3_100_000
                    )
                ]
            )
        )
        outputs = OutputStore(
            percents: .exportPercents(
                holding: exporting.map { [$0: 42] } ?? [:]
            )
        )
        outbox = OutboxStore(
            uploadsPaused: false,
            fileShares: .fileShares(holding: fileShares),
            releaseProgress: .releaseUploads(
                holding: [
                    "rel-row-4": BridgeReleaseUploadTransfer(
                        bar: BridgeUploadBar(
                            bytesDone: 559_000_000,
                            bytesTotal: 902_000_000,
                            fraction: 0.62
                        ),
                        throughputBps: 6_400_000
                    )
                ]
            ),
            filesBeingSent: .uploadTotal(
                holding: BridgeUploadTransfer(
                    bar: BridgeUploadBar(
                        bytesDone: 22_400_000,
                        bytesTotal: 57_100_000,
                        fraction: 22.4 / 57.1
                    ),
                    throughputBps: 6_400_000
                )
            )
        )
    }
}
