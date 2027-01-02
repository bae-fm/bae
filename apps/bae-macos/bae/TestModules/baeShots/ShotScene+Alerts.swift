import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import ScratchDefaults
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
                    DeleteAlbumConfirmation.alert(home: .cloud) {},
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
                    DeleteReleaseConfirmation.alert(home: .cloud) {},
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
                            line: "Could not connect.",
                            detail: "dns error: failed to lookup address"
                        )
                    ),
                    height: 760
                )
            },
            ShotScene(
                id: "mac.errors.alert.own-titles",
                size: CGSize(width: 1_200, height: 760),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                libraryAlertStage(
                    ErrorAlertContent.alert(
                        title: String(localized: "Transfer failed"),
                        error: DisplayError(
                            line: "Could not connect.",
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
            ShotScene(
                id: "mac.errors.alert.play-no-answer",
                size: CGSize(width: 1_200, height: 760),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                failedPlayStage(.computerNotReached(computer: "Ana’s Mac"))
            },
            ShotScene(
                id: "mac.errors.alert.play-original-missing",
                size: CGSize(width: 1_200, height: 760),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                failedPlayStage(
                    .originalUnavailable(
                        track: "Harbor Lights",
                        computer: "Ana’s Mac",
                        problem: .missing
                    )
                )
            },
        ] + settingsPaneAlertScenes + devicesAlertScenes + overWindowAlertScenes

    /// The alert of a play that failed for `reason`, over the library.
    private static func failedPlayStage(
        _ reason: BridgePlaybackErrorReason
    ) -> ShotStage {
        libraryAlertStage(
            ErrorAlertContent.alert(
                title: String(localized: "Error"),
                error: DisplayError(reason)
            ),
            height: 760
        )
    }

    /// The alerts the Save as pane raises, over the Settings window on that
    /// pane.
    private static var settingsPaneAlertScenes: [ShotScene] {
        [
            ShotScene(
                id: "mac.settings.save-as.delete-format",
                size: CGSize(width: 690, height: 600),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                ShotStage(
                    OverWindow.alert(
                        DeleteFormatConfirmation.alert(named: "MP3") {},
                        over: saveAsPane(PreviewData.configStore())
                    )
                )
                .awaitingAlert()
            }
        ]
    }

    /// The alerts People and devices raises, over the Settings window.
    private static var devicesAlertScenes: [ShotScene] {
        [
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
                    role: .member,
                    madeAt: Date(timeIntervalSince1970: 0),
                    endsAt: Date(timeIntervalSince1970: 604_800),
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
    }

    /// The alerts over a window that is not Settings: resetting a device that
    /// must be reset, and the details of a library that could not be read and
    /// of a problem the Activity panel lists.
    private static var overWindowAlertScenes: [ShotScene] {
        [
            ShotScene(
                id: "mac.welcome.reset.confirm",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                ShotStage(
                    OverWindow.alert(
                        DeviceResetConfirmation.alert(from: .cloud) {},
                        over: ShotScenes.deviceReset(error: nil)
                    )
                )
                .awaitingAlert()
            },
            ShotScene(
                id: "mac.welcome.reset.confirm-kept-on",
                size: WelcomeWindow.size,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                ShotStage(
                    OverWindow.alert(
                        DeviceResetConfirmation.alert(
                            from: ShotScenes.anasMac
                        ) {},
                        over: ShotScenes.deviceReset(
                            from: ShotScenes.anasMac,
                            cause: .openFailed,
                            error: nil
                        )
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
                guard
                    let error = DisplayError(LibraryView.unreadableError),
                    let details = ErrorDetails(
                        title: String(localized: "Could not read your library"),
                        advice: nil,
                        error: error
                    )
                else {
                    preconditionFailure("the library's read error has details")
                }
                let backing = LibraryView.previewUnreadableBacking(
                    uiStore: uiStore
                )
                let images = coverStore()
                return ShotStage(
                    OverWindow.alert(
                        details.alert,
                        over: ShotScenes.libraryWindow(
                            uiStore: uiStore,
                            backing: backing,
                            playbackStore: boardPlayback(),
                            images: images,
                            size: CGSize(width: 1200, height: 760)
                        )
                    ),
                    images: images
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
                let backing = LibraryView.previewUnreadableBacking(
                    uiStore: uiStore
                )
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
                guard
                    let details = ErrorDetails(
                        title: problem.title,
                        advice: problem.advice,
                        error: problem.error
                    )
                else {
                    preconditionFailure(
                        "the sign-in settings problem has causes"
                    )
                }
                return ShotStage(
                    OverWindow.alert(
                        details.alert,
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
    }

    /// The Activity popover over the library window
    /// (`mac.activity.panel.<state>`), under the title bar's button.
    static let activityPanelScenes: [ShotScene] = [
        ShotScene(
            id: "mac.activity.panel.moving",
            size: CGSize(width: 1200, height: 760),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            activityPanelStage(
                ActivityShot(
                    moving: true,
                    held: false,
                    failure: nil,
                    syncing: true,
                    uploads: BridgeUploadQueueActivity(
                        batch: BridgeTransferBatch(done: 1, total: 2),
                        wait: nil,
                        paused: false
                    ),
                    pins: BridgeDownloadQueueActivity(
                        batch: BridgeTransferBatch(done: 1, total: 3),
                        wait: nil,
                        paused: false
                    ),
                    movingToThisDevice: BridgeDownloadQueueActivity(
                        batch: BridgeTransferBatch(done: 0, total: 1),
                        wait: nil,
                        paused: false
                    ),
                    metadata: BridgeMetadataActivity(
                        batch: BridgeTransferBatch(done: 3, total: 12),
                        share: 0.25,
                        wait: nil
                    )
                ),
                bars: [.uploads: 0.43, .pins: 0.3, .movingToThisDevice: 0.2]
            )
        },
        ShotScene(
            id: "mac.activity.panel.needs-attention",
            size: CGSize(width: 1200, height: 760),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            activityPanelStage(
                ActivityShot(
                    moving: false,
                    held: false,
                    failure: ShotScene.syncRefused,
                    syncing: false,
                    uploads: BridgeUploadQueueActivity(
                        batch: BridgeTransferBatch(done: 0, total: 3),
                        wait: nil,
                        paused: false
                    ),
                    pins: nil,
                    movingToThisDevice: nil
                ),
                bars: [.uploads: 0]
            )
        },
        ShotScene(
            id: "mac.activity.panel.paused",
            size: CGSize(width: 1200, height: 760),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            activityPanelStage(
                ActivityShot(
                    moving: false,
                    held: true,
                    failure: nil,
                    syncing: false,
                    uploads: BridgeUploadQueueActivity(
                        batch: BridgeTransferBatch(done: 1, total: 4),
                        wait: .paused,
                        paused: true
                    ),
                    pins: BridgeDownloadQueueActivity(
                        batch: BridgeTransferBatch(done: 0, total: 2),
                        wait: .transfer(wait: .paused),
                        paused: true
                    ),
                    movingToThisDevice: nil
                ),
                bars: [.uploads: 0.3, .pins: 0]
            )
        },
        ShotScene(
            id: "mac.activity.panel.problems",
            size: CGSize(width: 1200, height: 760),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            activityPanelStage(
                ActivityShot(
                    moving: false,
                    held: false,
                    failure: nil,
                    syncing: false,
                    uploads: BridgeUploadQueueActivity(
                        batch: BridgeTransferBatch(done: 0, total: 3),
                        wait: nil,
                        paused: false
                    ),
                    pins: nil,
                    movingToThisDevice: nil
                ),
                bars: [.uploads: 0],
                signInUnavailable: true,
                loadError: LoadError(
                    .libraryOpen(
                        libraryId: PreviewData.homeMusic.id,
                        resetFrom: nil
                    ),
                    PreviewData.displayErrorWithDetail
                )
            )
        },
        ShotScene(
            id: "mac.activity.panel.status-failed",
            size: CGSize(width: 1200, height: 760),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            activityPanelStage(readError: SyncStatusReadError())
        },
        ShotScene(
            id: "mac.activity.panel.subsonic-not-running",
            size: CGSize(width: 1200, height: 760),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            activityPanelStage(
                subsonic: .notRunning(causes: [.portTaken], tone: .warning)
            )
        },
    ]

    /// The library window with its Activity popover open, showing
    /// `activity`, its lines' bars at `bars`, and the problems the other
    /// arguments give.
    private static func activityPanelStage(
        _ activity: ActivityShot? = nil,
        bars: [BridgeActivityLine: Double] = [:],
        readError: (any Error)? = nil,
        signInUnavailable: Bool = false,
        loadError: LoadError? = nil,
        subsonic: BridgeSubsonicStatus = .off
    ) -> ShotStage {
        let uiStore = UiStore()
        let launchProblems = LaunchProblems(
            signInSettings: signInUnavailable
                ? DisplayError(
                    line: "The sign-in settings file is missing.",
                    detail: "OAuthConfig: missing client id"
                ) : nil
        )
        let app =
            launchProblems.problems + [loadError?.problem].compactMap { $0 }
        let store = activityStore(activity, bars: bars, readError: readError)
        let subsonicStore = subsonicStore(status: subsonic)
        let panel = MacActivity(
            problems: ActivityProblems(
                app: app,
                indicator: activity?.indicator,
                error: store.error,
                subsonic: subsonic,
                dismissed: []
            ),
            app: app,
            dismissed: .constant([]),
            onOpenSettings: {},
            onOpenStorageManager: {},
            subsonic: subsonic,
            onOpenSubsonicSettings: {}
        )
        .environment(store)
        .transferLineStores()
        // The popover insets the list as `MacActivityButton`'s panel does.
        .padding(.top, ThemeSpace.inline)
        .padding([.horizontal, .bottom], 14)
        .frame(width: 360)
        let backing = boardLibraryBacking(uiStore: uiStore)
        let images = coverGalleryImages()
        return ShotStage(
            OverWindow.popover(
                panel,
                top: 56,
                trailing: 23,
                over:
                    ShotScenes.libraryWindow(
                        uiStore: uiStore,
                        backing: backing,
                        playbackStore: boardPlayback(),
                        images: images,
                        syncActivity: store,
                        subsonic: subsonicStore,
                        size: CGSize(width: 1200, height: 760)
                    )
                    .environment(\.launchProblems, launchProblems)
            ),
            images: images
        ) {
            (backing.session.albums.list?.positionCount ?? 0) > 0
        }
    }

    /// Subsonic's store while its server is as `status` says.
    private static func subsonicStore(
        status: BridgeSubsonicStatus
    ) -> SubsonicStore {
        SubsonicStore(
            view: BridgeSubsonicView(
                status: status,
                networks: [],
                passwordSaved: true
            )
        )
    }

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
            let pinned: Set<String> = ["rel-row-3", "rel-row-7", "rel-row-12"]
            let fixture = StorageManagerPreviewFixture(
                rows: boardStorageRows(drawingPinned: pinned),
                inspectorPresented: true,
                downloads: [],
                outputs: [],
                uploads: [],
                selections: [pinned: selectionOfSeveral(pinned)],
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
                for: PendingUnpin(
                    releaseIds: pinned.sorted(),
                    naming: .releases(count: Int64(pinned.count))
                ),
                home: .cloud,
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

    /// Core's answer for the releases `ids`, several of the board's rows: core
    /// returns no storage actions for these rows, none of them is being
    /// transferred and no move has failed, and core names no single release
    /// because several are selected, so the inspector shows Select a release.
    private static func selectionOfSeveral(_ ids: Set<String>)
        -> BridgeStorageSelection
    {
        let selected = boardStorageRows.map(\.id).filter(ids.contains)
        return BridgeStorageSelection(
            asked: ids.sorted(),
            held: BridgeHeldStorageSelection(
                releaseIds: selected,
                releaseCount: Int64(selected.count),
                sole: nil,
                actions: [],
                cancelOnly: false
            )
        )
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
                            releaseCount: Int64(selected.count),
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
                    MoveToCloudConfirmation.alert(home: .cloud) {},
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
    /// What a read of the library fails with in the scenes of a read that
    /// failed: a busy database, which a notice offers Retry for.
    nonisolated static let unreadableError = BridgeError.Diagnostic(
        category: .databaseBusy,
        detail: "SqliteFailure(DatabaseBusy)\ndatabase is locked"
    )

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
                .unmarked(
                    .failing(
                        LibraryView.unreadableError,
                        answers: UnansweredCount()
                    )
                )
            },
            playlistReads: PlaylistReads(
                playlists: noPlaylists,
                playlistAddTargets: noPlaylistAddTargets,
                playlistsEmpty: { _ in .fixed(true) },
                canCreatePlaylist: canCreatePlaylist
            )
        )
        let session = LibraryBrowseSession(
            library: library,
            uiStore: uiStore,
            defaults: ScratchDefaults()
        )
        session.start()
        return LibraryBacking(library: library, session: session)
    }
}

/// Why the Activity store couldn't read sync's status.
private struct SyncStatusReadError: LocalizedError {
    var errorDescription: String? { "Could not read sync status" }
}
