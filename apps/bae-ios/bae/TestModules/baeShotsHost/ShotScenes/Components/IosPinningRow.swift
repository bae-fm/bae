import BaeKit
import BaeKitStore
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosPinningRow` across 402 points: queued, pinning 35% along, after
    /// a failed pin, of a release the library no longer holds, and waiting for
    /// an original that is missing on the computer that keeps the library.
    static var iosPinningRowScenes: [ShotScene] {
        [
            component("ios.component.pinning-row.queued") {
                pinningRow(title: "Late Arrivals", state: .queued)
            },
            component("ios.component.pinning-row.pinning") {
                pinningRow(
                    title: "Late Arrivals",
                    state: .active(
                        pinProgress(done: 120_000_000, of: 344_000_000, fraction: 0.35)
                    )
                )
            },
            component("ios.component.pinning-row.failed") {
                pinningRow(
                    title: "Late Arrivals",
                    state: .failed(onDetails: {}, onRetry: {})
                )
            },
            component("ios.component.pinning-row.release-removed") {
                pinningRow(title: nil, state: .queued)
            },
            component("ios.component.pinning-row.waiting-original-missing") {
                pinningRow(
                    title: "Late Arrivals",
                    state: .waiting(
                        line: BoardSync.missingOriginal.localizedLine,
                        onRetry: {}
                    )
                )
            },
        ]
    }

    private static func pinningRow(title: String?, state: IosPinningRowState) -> some View {
        IosPinningRow(
            title: title,
            detail: BridgeQueuedRelease.filesText(fileCount: 10, totalSize: 344_000_000),
            state: state,
            onCancel: {}
        )
        .frame(width: 402)
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    /// A pin's progress stream holding `done` of `total` bytes.
    static func pinProgress(
        done: UInt64,
        of total: UInt64,
        fraction: Double
    ) -> LatestSource<BridgeDownloadTransferProgress> {
        LatestStream.downloads(
            holding: [
                "": BridgeDownloadTransferProgress(
                    bytesDone: done,
                    bytesTotal: total,
                    fraction: fraction,
                    throughputBps: nil
                )
            ]
        )
        .source(for: "")
    }
}
