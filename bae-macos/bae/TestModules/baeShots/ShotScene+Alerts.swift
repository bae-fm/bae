import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import SwiftUI

@testable import ComponentShots
@testable import Fixtures
@testable import LibraryKit
@testable import LibraryScreen
@testable import MacComponents
@testable import MacServices
@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness
@testable import StorageManager
@testable import WelcomeScreen
@testable import bae

extension ShotScene {
    /// The Mac's alerts, each drawn over the window the app opens it on: the
    /// album and error alerts over the library window, the pane alerts over
    /// Settings, and the unpin confirmation over the Storage manager.
    static let alertScenes: [ShotScene] =
        [
            ShotScene(
                id: "mac.album.delete-album",
                size: CGSize(width: 1_200, height: 1_020),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                libraryAlertStage(
                    DeleteAlbumConfirmation.alert {},
                    height: 1_020,
                    openAlbum: true
                )
            },
            ShotScene(
                id: "mac.album.delete-release",
                size: CGSize(width: 1_200, height: 1_020),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                libraryAlertStage(
                    DeleteReleaseConfirmation.alert {},
                    height: 1_020,
                    openAlbum: true
                )
            },
            unpinSeveral(),
            moveToCloud(),
            ShotScene(
                id: "mac.errors.alert",
                size: CGSize(width: 1_200, height: 760),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                libraryAlertStage(
                    ErrorAlertContent.alert(
                        title: String(localized: "Error"),
                        error: DisplayError(
                            line: "Could not reach the cloud.",
                            detail: "dns error: failed to lookup address"
                        )
                    ),
                    height: 760
                )
            },
            ShotScene(
                id: "mac.errors.alert.play-outcome",
                size: CGSize(width: 1_200, height: 760),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                libraryAlertStage(
                    ErrorAlertContent.alert(
                        title: String(localized: "Error"),
                        error: DisplayError(
                            line: "There are no tracks to play."
                        )
                    ),
                    height: 760
                )
            },
        ] + settingsPaneAlertScenes + devicesAlertScenes + overWindowAlertScenes

    /// The alerts the Import and Save as panes raise, over the Settings
    /// window on that pane.
    private static let settingsPaneAlertScenes: [ShotScene] = [
        ShotScene(
            id: "mac.settings.import.turn-off-discogs",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            ShotStage(
                OverWindow.alert(
                    TurnOffDiscogsConfirmation.alert {},
                    over: SettingsWindowShot(
                        tab: .importing,
                        page: ImportSettingsTab()
                            .environment(
                                PreviewData.makeConfigStore(
                                    libraryFullWidth: false,
                                    importWhenIdentified: true,
                                    storage: PreviewData.previewStorage
                                )
                            )
                            .environment(Discogs.stub())
                            .environment(Importer.stub())
                            .environment(UiStore())
                    )
                )
            )
            .awaitingAlert()
        },
        ShotScene(
            id: "mac.settings.save-as.delete-format",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            ShotStage(
                OverWindow.alert(
                    DeleteFormatConfirmation.alert(named: "MP3") {},
                    over: SettingsWindowShot(
                        tab: .formats,
                        page: FormatsSettingsTab()
                            .environment(PreviewData.configStore())
                            .environment(Outputs.stub())
                            .environment(UiStore())
                    )
                )
            )
            .awaitingAlert()
        },
    ]

    /// The alerts People and devices raises, over the Settings window.
    private static let devicesAlertScenes: [ShotScene] = [
        ShotScene(
            id: "mac.settings.devices.cut-off",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            ShotStage(
                peopleSettingsWindow(
                    subpage: .devices,
                    alert: CutOffAlerts.step(
                        .removeAppAccess(provider: .dropbox),
                        offersCutOff: true
                    ) {}
                )
            )
            .awaitingAlert()
        },
        ShotScene(
            id: "mac.settings.devices.cut-off-other",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            ShotStage(
                peopleSettingsWindow(
                    subpage: .devices,
                    alert: CutOffAlerts.step(
                        .removeAppAccess(provider: .dropbox),
                        offersCutOff: false
                    ) {}
                )
            )
            .awaitingAlert()
        },
        ShotScene(
            id: "mac.settings.devices.cut-off-running",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            ShotStage(
                peopleSettingsWindow(
                    subpage: .devices,
                    alert: CutOffAlerts.retry(.providerRequestRunning) {}
                )
            )
            .awaitingAlert()
        },
        ShotScene(
            id: "mac.settings.devices.cut-off-not-here",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            ShotStage(
                peopleSettingsWindow(
                    subpage: .devices,
                    alert: CutOffAlerts.retry(.deviceNotGone) {}
                )
            )
            .awaitingAlert()
        },
        ShotScene(
            id: "mac.settings.invite.cancel",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            let invite = BridgeInvite(
                id: "11",
                member: "4a1f2c3d-0000-4000-8000-000000000009",
                label: "dan@example.com",
                labelInitials: "D",
                access: .providerAccount(email: "dan@example.com"),
                shown: .code(code: "invite-code", progress: .waiting),
                held: nil
            )
            return ShotStage(
                peopleSettingsWindow(
                    subpage: .people,
                    invites: [invite],
                    alert: InviteCancelAlert.alert(for: invite) {}
                )
            )
            .awaitingAlert()
        },
    ]

    /// The alerts over a window that is not Settings: resetting a device that
    /// must be reset, and the details of a library that could not be read and
    /// of a problem the Activity panel lists.
    private static let overWindowAlertScenes: [ShotScene] = [
        ShotScene(
            id: "mac.welcome.reset.confirm",
            size: WelcomeWindow.size,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            ShotStage(
                OverWindow.alert(
                    DeviceResetConfirmation.alert {},
                    over: ShotScenes.deviceReset(error: nil)
                )
            )
            .awaitingAlert()
        },
        ShotScene(
            id: "mac.library.view-failed",
            size: CGSize(width: 1200, height: 760),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            let uiStore = UiStore()
            let error = DisplayError(
                line: "Could not read your library",
                detail: LibraryView.unreadableDetail
            )
            let backing = LibraryView.previewUnreadableBacking(uiStore: uiStore)
            return ShotStage(
                OverWindow.alert(
                    ErrorDetails(error: error)?.alert
                        ?? ErrorAlertContent.alert(
                            title: String(localized: "Error"),
                            error: error
                        ),
                    over: ShotScenes.libraryWindow(
                        uiStore: uiStore,
                        backing: backing,
                        playbackStore: boardPlayback(),
                        size: CGSize(width: 1200, height: 760)
                    )
                )
            ) {
                backing.session.albums.list?.initialLoadError != nil
            }
            .awaitingAlert()
        },
        ShotScene(
            id: "mac.library.albums.failed",
            size: CGSize(width: 1200, height: 760),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            let uiStore = UiStore()
            let backing = LibraryView.previewUnreadableBacking(uiStore: uiStore)
            return ShotStage(
                ShotScenes.libraryWindow(
                    uiStore: uiStore,
                    backing: backing,
                    playbackStore: idlePlayback(),
                    size: CGSize(width: 1200, height: 760)
                )
            ) {
                backing.session.albums.list?.initialLoadError != nil
            }
        },
        ShotScene(
            id: "mac.activity.panel.problem-open",
            size: CGSize(width: 1200, height: 760),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            let uiStore = UiStore()
            let launchProblems = LaunchProblems(
                signInSettings: DisplayError(
                    line: "The sign-in settings file is missing.",
                    detail: "OAuthConfig: missing client id"
                )
            )
            let problem = launchProblems.problems[0]
            let backing = boardLibraryBacking(uiStore: uiStore)
            let images = coverGalleryImages()
            return ShotStage(
                OverWindow.alert(
                    ErrorDetails(
                        title: problem.title,
                        advice: problem.advice,
                        error: problem.error
                    )
                    .alert,
                    over:
                        ShotScenes.libraryWindow(
                            uiStore: uiStore,
                            backing: backing,
                            playbackStore: boardPlayback(),
                            images: images,
                            size: CGSize(width: 1200, height: 760)
                        )
                        .environment(\.launchProblems, launchProblems)
                ),
                images: images
            ) {
                (backing.session.albums.list?.positionCount ?? 0) > 0
            }
            .awaitingAlert()
        },
    ]

    /// An alert raised over the library window as the app raises it, 1200
    /// points wide and `height` tall as the boards draw it.
    private static func libraryAlertStage(
        _ alert: (MacAlertWords, [MacAlertButton]),
        height: CGFloat,
        openAlbum: Bool = false
    ) -> ShotStage {
        let uiStore = UiStore()
        let backing = boardLibraryBacking(
            uiStore: uiStore,
            albumCount: openAlbum ? 4 : nil,
            openAlbum: openAlbum
        )
        let images = coverGalleryImages()
        return ShotStage(
            OverWindow.alert(
                alert,
                over: ShotScenes.libraryWindow(
                    uiStore: uiStore,
                    backing: backing,
                    playbackStore: boardPlayback(),
                    images: images,
                    size: CGSize(width: 1_200, height: height)
                )
            ),
            images: images
        ) {
            (backing.session.albums.list?.positionCount ?? 0) > 0
        }
        .awaitingAlert()
    }

    /// The confirmation to unpin the three pinned releases the board selects
    /// in its twelve, over the Storage manager in its window with the
    /// inspector open.
    private static func unpinSeveral() -> ShotScene {
        ShotScene(
            id: "mac.storage.unpin-several",
            size: storageManagerSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            let pinned: Set<String> = ["rel-row-3", "rel-row-10", "rel-row-12"]
            // Core's answer for the three: core returns no storage actions
            // for these rows, none of them is being transferred and no move
            // has failed, and core names no single release because three are
            // selected, so the inspector shows Select a release.
            let selected = boardStorageRows.map(\.id).filter(pinned.contains)
            let fixture = StorageManagerPreviewFixture(
                rows: boardStorageRows(drawingPinned: pinned),
                inspectorPresented: true,
                downloads: [],
                outputs: [],
                uploads: [],
                selections: [
                    pinned: BridgeStorageSelection(
                        asked: pinned.sorted(),
                        held: BridgeHeldStorageSelection(
                            releaseIds: selected,
                            sole: nil,
                            actions: [],
                            cancelOnly: false
                        )
                    )
                ],
                queues: boardStorageQueues(pinning: "rel-row-6")
            )
            let streams = BoardTransferStreams(pinning: "rel-row-6")
            let images = coverStore()
            let manager =
                fixture.environment(
                    of: MacStorageWindow(
                        initialSelection: pinned,
                        initialInspectorPresented: fixture
                            .initialInspectorPresented
                    ),
                    downloads: streams.downloads,
                    outputs: streams.outputs,
                    outbox: streams.outbox,
                    images: images
                )
                .frame(
                    width: storageManagerSize.width,
                    height: storageManagerSize.height
                )
            let alert = UnpinConfirmation.alert(
                for: PendingUnpin(releaseIds: pinned.sorted(), title: nil),
                dontShowAgain: .constant(false)
            ) { _ in }
            return ShotStage(
                OverWindow.alert(alert, over: manager),
                images: images
            ) {
                fixture.storageManagerStore.list != nil
            }
            .awaitingAlert()
        }
    }

    /// The question before a release that is only on this Mac moves to the
    /// cloud, over the Storage manager in its window with that release
    /// selected.
    private static func moveToCloud() -> ShotScene {
        ShotScene(
            id: "mac.storage.move-to-cloud",
            size: storageManagerSize,
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            let selected: Set<String> = ["rel-row-2"]
            let fixture = StorageManagerPreviewFixture(
                rows: boardStorageRows,
                inspectorPresented: false,
                downloads: [],
                outputs: [],
                uploads: [],
                selections: [
                    selected: BridgeStorageSelection(
                        asked: selected.sorted(),
                        held: BridgeHeldStorageSelection(
                            releaseIds: selected.sorted(),
                            sole: nil,
                            actions: [.upload],
                            cancelOnly: false
                        )
                    )
                ],
                queues: boardStorageQueues(pinning: "rel-row-6")
            )
            let streams = BoardTransferStreams(pinning: "rel-row-6")
            let images = coverStore()
            let manager =
                fixture.environment(
                    of: MacStorageWindow(
                        initialSelection: selected,
                        initialInspectorPresented: fixture
                            .initialInspectorPresented
                    ),
                    downloads: streams.downloads,
                    outputs: streams.outputs,
                    outbox: streams.outbox,
                    images: images
                )
                .frame(
                    width: storageManagerSize.width,
                    height: storageManagerSize.height
                )
            return ShotStage(
                OverWindow.alert(
                    MoveToCloudConfirmation.alert {},
                    over: manager
                ),
                images: images
            ) {
                fixture.storageManagerStore.list != nil
            }
            .awaitingAlert()
        }
    }

}

extension LibraryView {
    /// What the library window's failure says below its line, as the board
    /// words it.
    nonisolated static let unreadableDetail =
        "SqliteFailure(DatabaseCorrupt)\ndatabase disk image is malformed"

    /// A library whose album read fails in a way the board offers Retry
    /// for, with a started `LibraryBrowseSession` that reads it, so the
    /// albums pane shows the notice for a list that the session could not
    /// read.
    @MainActor
    static func previewUnreadableBacking(
        uiStore: UiStore
    ) -> LibraryBacking {
        let library = Library(
            albumList: { _, _ in
                .failing(
                    BridgeError.Diagnostic(
                        category: .databaseBusy,
                        detail: LibraryView.unreadableDetail
                    ),
                    answers: UnansweredCount()
                )
            },
            playlistReads: PlaylistReads(
                playlists: noPlaylists,
                playlistAddTargets: noPlaylistAddTargets,
                playlistCount: { _ in .fixed(0) },
                canCreatePlaylist: canCreatePlaylist
            )
        )
        let session = LibraryBrowseSession(
            library: library,
            uiStore: uiStore
        )
        session.start()
        return LibraryBacking(library: library, session: session)
    }
}
