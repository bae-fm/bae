import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI

@testable import Fixtures
@testable import MacServices
@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness
@testable import bae

extension ShotScene {
    /// The Storage pane's boards (`mac.settings.storage*`): what this Mac
    /// keeps, with data a reset left behind, and the alert that asks before
    /// deleting it.
    static var storageSettingsScenes: [ShotScene] {
        [
            ShotScene(
                id: "mac.settings.storage",
                size: CGSize(width: 690, height: 600),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                let store = DeviceStorageStore.staging(.previewUsual)
                return ShotStage(
                    SettingsWindowShot(
                        on: .storage,
                        page: storageSettingsPreview(store)
                    )
                ) { store.storage != nil }
            },
            ShotScene(
                id: "mac.settings.storage.kept-here",
                size: CGSize(width: 690, height: 600),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                let store = DeviceStorageStore.staging(.previewKeptHere)
                return ShotStage(
                    SettingsWindowShot(
                        on: .storage,
                        keptHere: true,
                        page: storageSettingsPreview(
                            store,
                            storage: .ownComputer(computer: nil)
                        )
                    )
                ) { store.storage != nil }
            },
            ShotScene(
                id: "mac.settings.storage.from-before-reset",
                size: CGSize(width: 690, height: 600),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                let store = DeviceStorageStore.staging(.previewBeforeReset)
                return ShotStage(
                    SettingsWindowShot(
                        on: .storage,
                        page: storageSettingsPreview(store)
                    )
                ) { store.storage != nil }
            },
            ShotScene(
                id: "mac.settings.storage.delete-from-before-reset",
                size: CGSize(width: 690, height: 600),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                let store = DeviceStorageStore.staging(.previewBeforeReset)
                return ShotStage(
                    OverWindow.alert(
                        StorageAlerts.deleteBeforeReset(
                            size: UInt64(960_000_000).fileSizeText
                        ),
                        over: SettingsWindowShot(
                            on: .storage,
                            page: storageSettingsPreview(store)
                        )
                    )
                ) { store.storage != nil }
                .awaitingAlert()
            },
            ShotScene(
                id: "mac.settings.storage.deleting-before-reset",
                size: CGSize(width: 690, height: 600),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                let store = DeviceStorageStore.staging(
                    .previewUsual,
                    deleting: (960_000_000, 0.6)
                )
                return ShotStage(
                    SettingsWindowShot(
                        on: .storage,
                        page: storageSettingsPreview(store)
                    )
                ) { store.storage != nil }
            },
            ShotScene(
                id: "mac.settings.transfers",
                size: CGSize(width: 690, height: 600),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                ShotStage(
                    SettingsWindowShot(
                        on: .transfers,
                        page: MacSettingsTransfers()
                            .environment(PreviewData.configStore())
                            .environment(Downloads.stub())
                            .environment(DownloadStore(downloadsPaused: false))
                            .environment(OutboxStore(uploadsPaused: false))
                            .environment(Sync.stub())
                            .environment(UiStore())
                    )
                )
            },
            ShotScene(
                id: "mac.settings.transfers.uploads-paused",
                size: CGSize(width: 690, height: 600),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                ShotStage(
                    SettingsWindowShot(
                        on: .transfers,
                        uploadsPaused: true,
                        page: MacSettingsTransfers()
                            .environment(PreviewData.configStore())
                            .environment(Downloads.stub())
                            .environment(DownloadStore(downloadsPaused: false))
                            .environment(OutboxStore(uploadsPaused: true))
                            .environment(Sync.stub())
                            .environment(UiStore())
                    )
                )
            },
        ]
    }

    /// The view of a Storage Manager board's window, which the board draws
    /// 1,100 by 660 points with its 52-point title bar and toolbar inside;
    /// the shot's window adds that title bar to the view's size.
    static let storageManagerSize = CGSize(width: 1_100, height: 608)

    /// The Storage Manager window (`mac.storage.window*`) with no library
    /// open: its toolbar controls each off, over the message.
    static let storageManagerScenes: [ShotScene] = [
        ShotScene(
            id: "mac.storage.window.no-library",
            size: storageManagerSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            ShotStage(MacStorageWindowNoLibrary())
        }
    ]
}
