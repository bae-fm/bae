import BaeKit
import BaeKitStore
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosPinControl`: queued, downloading, failed, and waiting for an
    /// original that is missing on the computer that keeps the library.
    static let iosPinControlScenes: [ShotScene] = [
        component("ios.component.pin-control.queued") {
            IosPinControl(.queued) {}
        },
        component("ios.component.pin-control.downloading") {
            let downloads = LatestStream.downloads(
                holding: [
                    "rel-pin": BridgeDownloadTransferProgress(
                        bytesDone: 120_000_000,
                        bytesTotal: 300_000_000,
                        fraction: 0.4,
                        throughputBps: 0
                    )
                ]
            )
            IosPinControl(.downloading(progress: downloads.source(for: "rel-pin"))) {}
        },
        component("ios.component.pin-control.failed") {
            IosPinControl(.failed(details: {}, retry: {})) {}
        },
        component("ios.component.pin-control.waiting-original-missing") {
            IosPinControl(
                .waiting(line: BoardSync.missingOriginal.localizedLine, retry: {})
            ) {}
        },
    ]
}
