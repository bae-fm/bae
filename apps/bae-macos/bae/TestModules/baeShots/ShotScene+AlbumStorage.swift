import BaeKit
import BaeKitStore
import SwiftUI

@testable import AlbumPage
@testable import ComponentShots
@testable import Fixtures
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness
@testable import StorageManager

extension ShotScene {
    static let albumStorageScenes: [ShotScene] = [
        ShotScene(
            id: "mac.album.storage",
            size: albumStorageSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumStorageStage(.cloud)
        },
        ShotScene(
            id: "mac.album.storage.on-another-mac",
            size: albumStorageSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumStorageStage(.onAnotherMac)
        },
        ShotScene(
            id: "mac.album.storage.uploading",
            size: albumStorageSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumStorageStage(.uploading)
        },
        ShotScene(
            id: "mac.album.storage.move-failed",
            size: albumStorageSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumStorageStage(.moveFailed)
        },
        ShotScene(
            id: "mac.album.storage.unpin",
            size: albumStorageSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumStorageStage(.askingToUnpin)
        },
    ]

    private enum AlbumStorageStage {
        case cloud
        case onAnotherMac
        case uploading
        case moveFailed
        case askingToUnpin
    }

    private static let albumStorageSize = CGSize(width: 1_200, height: 1_020)

    private static func albumStorageStage(_ stage: AlbumStorageStage)
        -> ShotStage
    {
        let uiStore = UiStore()
        let detail = boardAlbumDetail()
        let release = detail.shownRelease
        let backing = boardLibraryBacking(
            uiStore: uiStore,
            albumCount: 4,
            openAlbum: true,
            detail: detail,
            releaseStorage: albumStorage(stage),
            releaseFiles: albumStorageFiles
        )
        let title = detail.album.title
        uiStore.presentSheet { _ in
            let sheet = MacAlbumStorage(
                releaseId: release.id,
                albumTitle: title,
                asksBeforeUnpinning: true,
                onAction: { _ in },
                onUnpinConfirmed: { _ in },
                onCancelPin: {},
                onCancelUpload: {},
                onExport: {},
                onSaveAs: {},
                onDone: {}
            )
            .frame(width: 640, height: 600)
            .background(Theme.surfaceElevated)
            // The sheet raises the alert that asks before Unpin over
            // itself.
            if stage == .askingToUnpin {
                OverWindow.alert(
                    UnpinConfirmation.alert(
                        for: PendingUnpin(
                            releaseIds: [release.id],
                            naming: .release(title: title)
                        ),
                        dontShowAgain: .constant(false)
                    ) { _ in },
                    over: sheet
                )
            }
            else {
                sheet
            }
        }
        let images = coverGalleryImages()
        let window = ShotScenes.libraryWindow(
            uiStore: uiStore,
            backing: backing,
            playbackStore: boardPlayback(),
            images: images,
            outbox: stage == .uploading
                ? albumStorageOutbox(release.id) : nil,
            size: albumStorageSize
        )
        let shown = ShotStage(window, images: images) {
            backing.session.albums.list?.delivered != nil
        }
        return stage == .askingToUnpin
            ? shown.awaitingSheetOnSheet() : shown.awaitingSheet()
    }

    private static func albumStorage(_ stage: AlbumStorageStage)
        -> BridgeReleaseStorageBand
    {
        var storage = BridgeReleaseStorageBand.resting
        switch stage {
        case .cloud:
            storage.storageState = .inStorage(pinned: false)
            storage.storageActions = [.pin, .moveToThisDevice]
        case .onAnotherMac:
            storage.unplayableLine = BridgeMessage(
                key: "core.release.on_device",
                args: [
                    BridgeMessageArg(name: "device", value: "Ana’s Mac")
                ]
            )
        case .uploading:
            storage.change = .uploading(step: .sending)
            storage.transitioning = true
        case .moveFailed:
            storage.moveFailure = BridgeMoveFailure(
                changed: PreviewData.lowTideHoursTracks[0].file,
                detail: "The original changed after the move began."
            )
        case .askingToUnpin:
            storage.storageState = .inStorage(pinned: true)
            storage.storageActions = [.unpin, .moveToThisDevice]
        }
        return storage
    }

    private static func albumStorageOutbox(_ releaseId: String)
        -> OutboxStore
    {
        let totalSize = albumStorageFiles.reduce(0) { $0 + $1.fileSize }
        return OutboxStore(
            uploadsPaused: false,
            releaseProgress: .releaseUploads(
                holding: [
                    releaseId: BridgeReleaseUploadTransfer(
                        bar: BridgeUploadBar(
                            bytesDone: totalSize * 2 / 5,
                            bytesTotal: totalSize,
                            fraction: 0.4
                        ),
                        throughputBps: 6_400_000
                    )
                ]
            )
        )
    }

    /// The Storage boards' files, in the initial sort by name.
    private static let albumStorageFiles: [BridgeFile] = {
        let audio = zip(
            PreviewData.lowTideHoursTracks,
            [UInt64(34_100_000), 38_900_000, 28_200_000]
        )
        .map { track, size in
            releaseFile(
                track.file,
                audio: PreviewData.previewReleaseAudioFormat,
                size: size,
                contentType: "audio/flac"
            )
        }
        var cover = PreviewData.previewReleaseCoverFile
        cover.fileSize = 1_200_000
        return audio + [
            cover,
            releaseFile(
                "Low Tide Hours.cue",
                size: 2_000,
                kind: .cueSheet,
                contentType: "application/x-cue"
            ),
            releaseFile(
                "Low Tide Hours.log",
                size: 6_000,
                kind: .ripLog,
                contentType: "text/plain"
            ),
        ]
    }()
}
