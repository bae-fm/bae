import BaeKit
import BaeKitStore
import Foundation

@testable import MacServices

/// The streams the board's Storage Manager footer reads: the release
/// `pinning` pins at 3.1 MB/s, the files being uploaded go at 6.4 MB/s, and
/// the release `exporting`, when there is one, is 42 percent written. A file
/// in `fileShares`, by its upload's file id, is that share sent. A release in
/// `pins`, by its id, has pinned that far in place of the board's `pinning`,
/// and one in `moves` has moved to This Mac that far. `pinShares` and
/// `moveShares` are how far each file being pinned or moved has downloaded.
@MainActor
struct BoardTransferStreams {
    let downloads: DownloadStore
    let outputs: OutputStore
    let outbox: OutboxStore

    init(
        pinning: String,
        exporting: String? = nil,
        fileShares: [String: Double] = [:],
        pins: [String: BridgeDownloadTransferProgress]? = nil,
        moves: [String: BridgeMoveToThisDeviceProgress] = [:],
        pinShares: [String: Double] = [:],
        moveShares: [String: Double] = [:]
    ) {
        downloads = DownloadStore(
            fileShares: .fileShares(holding: pinShares),
            moveFileShares: .fileShares(holding: moveShares),
            releaseProgress: .downloads(
                holding: pins ?? [
                    pinning: BridgeDownloadTransferProgress(
                        bytesDone: 140_000_000,
                        bytesTotal: 367_000_000,
                        fraction: 140.0 / 367.0,
                        throughputBps: 3_100_000
                    )
                ]
            ),
            moveToThisDeviceTransfers: .movesToThisDevice(holding: moves)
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
