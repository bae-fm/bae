@testable import BaeKitServices
@testable import BaeKitStore
import SwiftUI

@testable import BaeKit
@testable import IosSettings
@testable import IosStorage
@testable import ShotsHarness

extension ShotScene {
    /// Settings and its pages (`ios.settings.`) and the Pinning screen
    /// (`ios.storage.pinning`), each as its board draws it, named by the
    /// screen its back button returns to.
    static let settingsScenes: [ShotScene] = [
        ShotScene(id: "ios.settings.list") {
            settingsList(BoardSettings.synced)
        },
        ShotScene(id: "ios.settings.list.library-offline") {
            settingsList(BoardSettings.offline)
        },
        ShotScene(id: "ios.settings.list.sync-problem") {
            settingsList(BoardSettings.cloudFull)
        },
        ShotScene(id: "ios.settings.appearance") {
            ShotLibrary().stage(IosSettingsAppearance(back: Text("Settings")))
        },
        ShotScene(id: "ios.settings.about") {
            ShotLibrary().stage(IosSettingsAbout(back: Text("Settings")))
        },
        ShotScene(id: "ios.settings.transfers") {
            let shot = ShotLibrary()
            shot.settings = BoardSettings.calls(unmeteredOnly: shot.awaited(false))
            return shot.stage(IosSettingsTransfers(back: Text("Settings")))
        },
        ShotScene(id: "ios.settings.library") {
            libraryPage()
        },
        ShotScene(id: "ios.settings.library.member") {
            libraryPage(admin: false)
        },
        ShotScene(id: "ios.settings.library.sync-problem") {
            libraryPage(sync: BoardSettings.cloudFull)
        },
        ShotScene(id: "ios.settings.library.rename", touches: "Name, Home music") {
            libraryPage()
        },
        ShotScene(id: "ios.settings.library.rename-waiting") {
            libraryPage(changes: BoardSettings.rename(.waiting))
        },
        ShotScene(id: "ios.settings.library.rename-done") {
            libraryPage(name: "Our music", changes: BoardSettings.rename(.done))
        },
        ShotScene(id: "ios.settings.library.renamed") {
            libraryPage(name: "Our music")
        },
        ShotScene(id: "ios.settings.playback") {
            playbackPage(castEnabled: false)
        },
        // The page scrolled to its foot, where Loudness is the last section.
        ShotScene(id: "ios.settings.playback.loudness") {
            playbackPage(castEnabled: true, receivers: BoardSettings.receivers, scrolled: true)
        },
        ShotScene(id: "ios.settings.playback.receivers-looking") {
            playbackPage(castEnabled: true)
        },
        ShotScene(id: "ios.settings.playback.receivers-found") {
            playbackPage(castEnabled: true, receivers: BoardSettings.receivers)
        },
        ShotScene(
            id: "ios.settings.playback.receiver-menu",
            touches: "Options for Living Room"
        ) {
            playbackPage(castEnabled: true, receivers: BoardSettings.receivers)
        },
        ShotScene(
            id: "ios.settings.playback.receiver-details",
            touches: ["Options for Living Room", "Details…"]
        ) {
            playbackPage(castEnabled: true, receivers: BoardSettings.receivers)
        },
        ShotScene(id: "ios.settings.playback.receivers-owner-deciding") {
            playbackPage(
                castEnabled: true,
                receivers: BoardSettings.receivers,
                connecting: CastStart.Connecting(
                    receiver: BoardSettings.kitchen,
                    ownerDeciding: true
                )
            )
        },
        ShotScene(id: "ios.settings.storage") {
            storagePage(BoardStorage.usual)
        },
        ShotScene(id: "ios.settings.storage.from-before-reset") {
            storagePage(BoardStorage.beforeReset)
        },
        ShotScene(
            id: "ios.settings.storage.delete-from-before-reset",
            touches: "Delete this data, 540 MB · nothing uses it"
        ) {
            storagePage(BoardStorage.beforeReset)
        },
        ShotScene(id: "ios.settings.storage.deleting-before-reset") {
            storagePage(BoardStorage.usual, deleting: (540_000_000, 0.6))
        },
        ShotScene(id: "ios.storage.releases") {
            releasesPage(BoardSettings.phoneReleases(otherDevice: BoardSync.computer))
        },
        ShotScene(id: "ios.storage.releases.kept-on") {
            let shot = ShotLibrary()
            shot.keptOnComputer()
            return releasesPage(
                BoardSettings.phoneReleases(otherDevice: "Ben’s MacBook"),
                in: shot
            )
        },
        ShotScene(id: "ios.storage.pinning") {
            pinningScreen(
                BoardSettings.pinCounts,
                queue: BoardSettings.pinQueue,
                progress: BoardSettings.pinProgress
            )
        },
        ShotScene(id: "ios.storage.pinning.failed") {
            pinningScreen(BoardSettings.failedPinCounts, queue: BoardSettings.failedPinQueue)
        },
        ShotScene(id: "ios.storage.pinning.kept-on-no-answer") {
            pinningScreen(
                BoardSettings.waitingPinCounts,
                queue: BoardSettings.waitingPinQueue
            )
        },
        ShotScene(id: "ios.storage.pinning.none") {
            pinningScreen(BoardSettings.noPinCounts, queue: [])
        },
    ]

    /// Settings, opened from Albums, with the library's sync at `sync`.
    private static func settingsList(_ sync: BridgeSyncStatusSnapshot) -> ShotStage {
        let shot = ShotLibrary()
        shot.configStore.config = BoardSettings.config()
        shot.syncStatus.apply(sync)
        shot.settings = BoardSettings.calls(libraryName: shot.awaited("Home music"))
        shot.deviceStorage = BoardSettings.storage(shot.awaited(BoardStorage.usual))
        return shot.stage(IosSettingsList(back: Text("Albums")))
    }

    /// The Library page of a library named `name`, for an admin or a
    /// member, synced at `sync`, with this iPhone's `changes`.
    private static func libraryPage(
        name: String = "Home music",
        admin: Bool = true,
        sync: BridgeSyncStatusSnapshot = BoardSettings.synced,
        changes: [BridgeAdminChangePlace: [BridgeAdminChange]] = [:]
    ) -> ShotStage {
        let shot = ShotLibrary()
        shot.membership = MembershipStore.stub(
            people: BoardSettings.people,
            selfIsAdmin: admin,
            adminChanges: changes
        )
        shot.syncStatus.apply(sync)
        shot.settings = BoardSettings.calls(
            libraryName: shot.awaited(name),
            ratingSystems: shot.awaited(BoardSettings.ratings(canChange: admin))
        )
        let membership = shot.membership
        return shot.stage(
            IosSettingsLibrary(back: Text("Settings")),
            isReady: { changes.isEmpty || membership.adminChanges(at: .library) != nil }
        )
    }

    /// The Playback page, with Play on other devices on when `castEnabled`,
    /// listing `receivers`, and `connecting` to one, scrolled to its foot when
    /// `scrolled`.
    private static func playbackPage(
        castEnabled: Bool,
        receivers: [BridgeListedCastReceiver]? = nil,
        connecting: CastStart.Connecting? = nil,
        scrolled: Bool = false
    ) -> ShotStage {
        let shot = ShotLibrary()
        shot.configStore.config = BoardSettings.config(castEnabled: castEnabled)
        if let receivers {
            shot.castStore.receivers = receivers
            shot.castStore.listsNothing = receivers.isEmpty
        }
        if let connecting {
            shot.castStart = CastStart.drawn(connecting: connecting)
        }
        return shot.stage(
            IosSettingsPlayback(back: Text("Settings"))
                .defaultScrollAnchor(scrolled ? .bottom : nil)
        )
    }

    /// The Storage page over `storage`; `deleting` is a running deletion of
    /// the data from before a reset: its size and the share it has deleted.
    private static func storagePage(
        _ storage: BridgeDeviceStorage,
        deleting: (size: UInt64, share: Double)? = nil
    ) -> ShotStage {
        let shot = ShotLibrary()
        shot.deviceStorage = BoardSettings.storage(
            shot.awaited(storage),
            deletionShare: .beforeResetDeletion(holding: deleting?.share)
        )
        if let deleting {
            shot.deviceStorage.showDeleting(size: deleting.size)
        }
        return shot.stage(IosSettingsStorage(back: Text("Settings")))
    }

    /// The Releases page listing `releases`, opened from Storage in the
    /// library `shot`.
    private static func releasesPage(
        _ releases: [BridgePhoneReleaseRow],
        in shot: ShotLibrary = ShotLibrary()
    ) -> ShotStage {
        let totalSize = releases.reduce(UInt64(0)) { $0 + $1.totalSize }
        let list = shot.awaited(
            BridgeListQueries.fixed(
                releases,
                answers: shot.answers,
                extra: .transfers(.storage(totalSize: totalSize, searching: false))
            )
        )
        shot.settings = BoardSettings.calls(phoneReleaseList: { _ in list })
        return shot.stage(IosStorageReleases(back: Text("Storage")))
    }

    /// The Pinning screen, opened from the library screen's Activity sheet,
    /// listing `queue` as `counts` sums it up, with `progress`.
    private static func pinningScreen(
        _ counts: BridgeDownloadCounts,
        queue: [BridgeDownloadOp],
        progress: LatestStream<BridgeDownloadTransferProgress> = .downloads()
    ) -> ShotStage {
        let shot = ShotLibrary()
        shot.downloadStore = DownloadStore(releaseProgress: progress)
        // An empty queue shows no row, so its screen never reads the rows
        // the scene could wait for.
        let fixed = BridgeListQueries.fixed(queue, answers: shot.answers)
        let list = queue.isEmpty ? fixed : shot.awaited(fixed)
        shot.settings = BoardSettings.calls(
            downloadCounts: shot.awaited(counts),
            downloadList: { list }
        )
        return shot.stage(IosStoragePinning(back: Text("Albums")))
    }
}
