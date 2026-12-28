import BaeKit
import BaeKitStore
import SwiftUI

@testable import AlbumPage
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacStorageBand`, a release's storage in its Storage sheet, in each
    /// state the band draws. The `why` row's reason is the one core gives for
    /// a release whose audio is on another device.
    public static let macStorageBandScenes: [ShotScene] = [
        storageBand("mac.component.storage-band.in-cloud", height: 120),
        storageBand(
            "mac.component.storage-band.local",
            state: .onOneDevice,
            height: 120
        ),
        storageBand(
            "mac.component.storage-band.pinned",
            state: .inStorage(pinned: true),
            height: 120
        ),
        storageBand(
            "mac.component.storage-band.uploading",
            state: .onOneDevice,
            change: .uploading(step: .sending),
            height: 90
        ),
        storageBand(
            "mac.component.storage-band.files-waiting",
            state: .onOneDevice,
            change: .uploading(step: .queued),
            height: 90
        ),
        storageBand(
            "mac.component.storage-band.original-missing",
            state: .onOneDevice,
            change: .uploading(
                step: .waitingForFile(fileName: "disc 2.flac")
            ),
            height: 150
        ),
        storageBand(
            "mac.component.storage-band.pin-queued",
            download: .queued,
            change: .pinning(step: .queued),
            height: 120
        ),
        storageBand(
            "mac.component.storage-band.pinning",
            download: .downloading,
            change: .pinning(step: .running),
            height: 90
        ),
        storageBand(
            "mac.component.storage-band.pin-failed",
            download: .failed(error: moveFailure),
            height: 190
        ),
        storageBand(
            "mac.component.storage-band.queued-to-move-to-this-mac",
            change: .movingToThisDevice(step: .queued),
            height: 90
        ),
        storageBand(
            "mac.component.storage-band.moving-to-this-mac",
            change: .movingToThisDevice(step: .running),
            height: 90
        ),
        storageBand(
            "mac.component.storage-band.could-not-move-to-this-mac",
            moveError: moveFailure,
            height: 190
        ),
        storageBand(
            "mac.component.storage-band.could-not-move-to-the-cloud",
            state: .onOneDevice,
            // A release on this Mac whose move failed offers no storage
            // action, only the notice's Cancel upload.
            actions: [],
            moveFailure: BridgeMoveFailure(
                changed: "01 Harbor Lights.flac",
                detail: "The original changed after the move began."
            ),
            height: 190
        ),
        storageBand(
            "mac.component.storage-band.why",
            playability: .onOtherDevice(device: .active(name: "Studio Mac")),
            height: 150
        ),
    ]

    private static func storageBand(
        _ id: String,
        state: BridgeReleaseStorageState = .inStorage(pinned: false),
        actions: [BridgeReleaseStorageAction] = [.pin, .moveToThisDevice],
        download: BridgeReleaseDownloadStatus? = nil,
        moveError: BridgeError? = nil,
        moveFailure: BridgeMoveFailure? = nil,
        change: BridgeStorageRowStatus? = nil,
        playability: BridgeReleasePlayability = .playable,
        height: CGFloat
    ) -> ShotScene {
        component(
            id,
            width: 596,
            height: height
        ) {
            // A queued pin and a failure still offer their actions; an
            // upload, a running pin and a move to This Mac, queued or running,
            // offer none, as core's `transitioning` says.
            let band = BridgeReleaseStorageBand(
                storageState: state,
                storageActions: actions,
                change: change,
                transitioning: change != nil
                    && change != .pinning(step: .queued),
                unplayableLine: bridgeReleasePlayabilityLine(
                    playability: playability
                ),
                showsTransferLines: false,
                downloadStatus: download,
                moveToThisDeviceError: moveError,
                moveFailure: moveFailure
            )
            let releaseId = "rel-storage-preview"
            let bytes: UInt64 = 344_000_000
            return MacStorageBand(
                releaseId: releaseId,
                storage: StorageBandValues(band),
                onAction: { _ in },
                onCancelPin: {},
                onCancelUpload: {},
                onExport: {},
                onSaveAs: {}
            )
            .storageBandTransfers(of: releaseId, bytes: bytes)
        }
    }
}

extension View {
    /// The transfers a Storage band's bars read: an upload, a pin and a move
    /// to This Mac, each 40 percent through `bytes` of the release's.
    fileprivate func storageBandTransfers(
        of releaseId: String,
        bytes: UInt64
    ) -> some View {
        self
            .environment(
                OutboxStore(
                    uploadsPaused: false,
                    releaseProgress: .releaseUploads(
                        holding: [
                            releaseId: BridgeReleaseUploadTransfer(
                                bar: BridgeUploadBar(
                                    bytesDone: bytes * 2 / 5,
                                    bytesTotal: bytes,
                                    fraction: 0.4
                                ),
                                throughputBps: 6_400_000
                            )
                        ]
                    )
                )
            )
            .environment(
                DownloadStore(
                    releaseProgress: .downloads(
                        holding: [
                            releaseId: BridgeDownloadTransferProgress(
                                bytesDone: bytes * 2 / 5,
                                bytesTotal: bytes,
                                fraction: 0.4,
                                throughputBps: 3_100_000
                            )
                        ]
                    ),
                    moveToThisDeviceTransfers: .movesToThisDevice(
                        holding: [
                            releaseId: BridgeMoveToThisDeviceProgress(
                                file: BridgeMoveToThisDeviceFileProgress(
                                    bytesDone: 10_000_000,
                                    bytesTotal: 34_000_000
                                ),
                                bytesDone: bytes * 2 / 5,
                                bytesTotal: bytes,
                                fraction: 0.4
                            )
                        ]
                    )
                )
            )
    }
}
