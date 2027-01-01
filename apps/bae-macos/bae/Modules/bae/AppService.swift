import AlbumTracks
import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import LibraryKit
import MacServices
import ReleaseEditing
import SwiftUI
import os.log

private let logger = Logger.bae("AppService")

/// macOS `AppService`: the shared `BaeKitServices.AppService` base plus the desktop-only
/// stores and services (import / export / preview / release editing / Discogs /
/// automation) that must not live in the cross-platform package. Named to shadow
/// the base so the many `@Environment(AppService.self)` view reads stay
/// unchanged.
///
/// One `AppService` per unlocked library: when the user switches libraries, a
/// fresh instance (with fresh stores and `uiStore`) is built.
@MainActor
final class AppService: BaeKitServices.AppService, @unchecked Sendable {
    /// Import-flow session state — folder candidates and the preview audio
    /// state. Mixed-writer: core drives scan/identify and preview state through
    /// retained values; views drive user-set fields (mode, selectedCover).
    private let importStore: ImportStore

    /// Navigation and selection state — which album is expanded, which release
    /// is selected within each album, scroll-to-album commands. A new library
    /// gets a new `UiStore`.
    private let uiStore: UiStore

    /// What the main menu's commands for this library act through. It holds
    /// the same service and store instances installed in the view tree.
    let mainAppMenuTarget: MainAppMenuTarget

    /// The percent each exporting release has reached.
    private let outputStore = OutputStore()

    /// Owns the desktop value subscriptions and their apply wiring.
    private let desktopSubscriptions: DesktopSubscriptions

    /// The library browser's session state (lists, selections, sort criteria).
    /// Construction wires its subscriptions; `wireUp()` starts delivery
    /// after the complete application service has been initialized.
    private let libraryBrowseSession: LibraryBrowseSession
    /// Tells core the language names are ordered in.
    private let sortLanguage: SortLanguage
    private let storageManagerStore: StorageManagerStore
    private let historyStore: HistoryStore
    private let settingsNavigation = SettingsNavigation()
    /// The library's name, read while a screen shows it.
    let libraryNameStore: LibraryNameStore
    /// How the library shows ratings, read while a screen shows them.
    private let ratingSystemsStore: RatingSystemsStore
    /// What this Mac keeps for the library, read while Settings → Storage
    /// shows it.
    private let deviceStorageStore: DeviceStorageStore

    /// The desktop-only domain services, which the views read from the
    /// environment.
    private let desktop: DesktopServices

    // This is the composition root: every retained capability is constructed
    // here and assigned directly to its owner before the superclass starts.
    // swiftlint:disable:next function_body_length
    init(
        appHandle: AppHandle,
        mediaControlService: MediaControlService,
        diagnostics: BridgeDiagnostics,
        bugReports: BugReports,
        uiStore: UiStore,
        config: BridgeConfig,
        seed: LibrarySessionSeed,
        unanswered: UnansweredCount?,
        defaults: UserDefaults,
        searchClock: any Clock<Duration> = ContinuousClock()
    ) {
        appHandle.tellDeviceTimeZone()
        let playbackStore = PlaybackStore()
        let configStore = ConfigStore(
            config: Config(bridge: config),
            saving: seed.saving,
            recorded: seed.recordedStorage
        )
        let syncStatusStore = SyncStatusStore()
        let membershipStore = MembershipStore(
            handle: appHandle,
            unanswered: unanswered,
            bugReporter: bugReports
        )
        let syncActivityStore = SyncActivityStore()
        let downloadStore = DownloadStore()
        let castStore = CastStore()
        let outboxStore = OutboxStore(uploadsPaused: seed.uploadsPaused)
        let library = Library(
            handle: appHandle,
            unanswered: unanswered,
            bugReporter: bugReports
        )
        let playback = Playback(
            handle: appHandle,
            unanswered: unanswered,
            show: { uiStore.showError($0) }
        )
        let queue = Queue(
            handle: appHandle,
            unanswered: unanswered,
            show: { uiStore.showError($0) },
            confirmAdded: { playbackStore.publishQueueItemsAdded($0) }
        )
        let imageStore = ImageStore(handle: appHandle, unanswered: unanswered)
        let sync = Sync(
            handle: appHandle,
            bugReporter: bugReports
        )
        let downloads = Downloads(handle: appHandle)
        let cast = Cast(handle: appHandle)
        let castStart = CastStart(
            cast: cast,
            counting: unanswered,
            report: { uiStore.showError($0) }
        )
        let importStore = ImportStore()
        let desktop = DesktopServices(
            appHandle: appHandle,
            unanswered: unanswered,
            bugReports: bugReports
        )
        importStore.onFailure = { uiStore.showError($0) }
        importStore.onPickFailureOffItsList = { uiStore.showError($0) }
        self.uiStore = uiStore
        self.importStore = importStore
        libraryNameStore = LibraryNameStore(
            handle: appHandle,
            unanswered: unanswered,
            showError: { uiStore.showError($0) }
        )
        ratingSystemsStore = RatingSystemsStore(
            handle: appHandle,
            unanswered: unanswered,
            showError: { uiStore.showError($0) }
        )
        deviceStorageStore = DeviceStorageStore(
            handle: appHandle,
            unanswered: unanswered,
            bugReporter: bugReports,
            showError: { uiStore.showError($0) }
        )
        self.desktop = desktop
        let libraryBrowseSession = LibraryBrowseSession(
            library: library,
            uiStore: uiStore,
            defaults: defaults
        )
        self.libraryBrowseSession = libraryBrowseSession
        sortLanguage = SortLanguage(
            handle: appHandle,
            counting: unanswered,
            showError: { uiStore.showError($0) }
        )
        storageManagerStore = StorageManagerStore(
            library: library,
            onError: { uiStore.showError($0) }
        )
        historyStore = HistoryStore(
            library: library,
            onError: { uiStore.showError($0) }
        )
        desktopSubscriptions = DesktopSubscriptions(
            appHandle: appHandle,
            unanswered: unanswered,
            importStore: importStore,
            outputStore: outputStore,
            outboxStore: outboxStore,
            downloadStore: downloadStore,
            subsonicStore: desktop.subsonicStore,
            keptLibraryStore: desktop.keptLibraryStore,
            importListDefaults: defaults,
            uiStore: uiStore,
            bugReporter: bugReports
        )
        mainAppMenuTarget = MainAppMenuTarget(
            playbackStore: playbackStore,
            configStore: configStore,
            libraryBrowseSession: libraryBrowseSession,
            uiStore: uiStore,
            library: library,
            playback: playback,
            membershipStore: membershipStore,
            bugReports: bugReports
        )
        let components = AppServiceComponents(
            playbackStore: playbackStore,
            configStore: configStore,
            syncStatusStore: syncStatusStore,
            membershipStore: membershipStore,
            syncActivityStore: syncActivityStore,
            downloadStore: downloadStore,
            castStore: castStore,
            outboxStore: outboxStore,
            library: library,
            playback: playback,
            queue: queue,
            imageStore: imageStore,
            sync: sync,
            downloads: downloads,
            cast: cast,
            castStart: castStart
        )
        super
            .init(
                appHandle: appHandle,
                mediaControlService: mediaControlService,
                diagnostics: diagnostics,
                bugReports: bugReports,
                unanswered: unanswered,
                components: components,
                searchClock: searchClock
            )
    }

    override func showError(_ error: DisplayError) {
        uiStore.showError(error)
    }

    /// The preview player's state, for the import views that show it.
    override func applyPlatformPreview(_ preview: BridgePreviewState) {
        guard importStore.previewState != preview else { return }
        importStore.previewState = preview
    }

    /// Wire the live `AppHandle` into the stores: start the common and desktop
    /// value subscriptions, register the artwork analyzer, set up macOS media
    /// remote-control bindings, and re-check a deferred Discogs token.
    /// Called once after construction; previews skip it.
    func wireUp() {
        sortLanguage.start()
        libraryBrowseSession.start()
        startCommonSubscriptions()
        desktopSubscriptions.start()
        registerArtworkAnalyzer(VisionArtworkAnalyzer())
        activateMediaControls(previewAudio: desktop.previewAudio)
        revalidateDiscogsToken()
    }

    /// Call `changed` as the library's name arrives and each time it changes,
    /// whichever computer renamed the library.
    func followLibraryName(
        _ changed: @escaping @MainActor @Sendable () -> Void
    ) {
        desktopSubscriptions.followLibraryName(changed)
    }

    public func installEnvironment<Content: View>(_ content: Content)
        -> some View
    {
        let shared = installSharedEnvironment(
            content.installsListedTrackActions()
        )
        .environment(importStore)
        .environment(desktopSubscriptions.importList)
        .environment(desktopSubscriptions.importSelection)
        .environment(libraryBrowseSession)
        .environment(storageManagerStore)
        .environment(historyStore)
        .environment(settingsNavigation)
        .environment(libraryNameStore)
        .environment(ratingSystemsStore)
        .environment(deviceStorageStore)
        .environment(outputStore)
        .environment(uiStore)
        .environment(\.importPercents, importStore.importPercents)
        .environment(\.trackSaves, outputStore.trackSaves)
        return desktop.install(shared)
    }

    /// Where Finder's Open With hands a folder: the same entry the window's
    /// picker and drop use.
    var importFolderEntry: ImportFolderEntry {
        ImportFolderEntry(importer: desktop.importer, uiStore: uiStore)
    }

    #if DEBUG
        // periphery:ignore - called by baeTests
        var hasDisplayedErrorForTesting: Bool {
            uiStore.lastError != nil
        }

        // periphery:ignore - called by baeTests
        var settingsPageForTesting: SettingsPage {
            settingsNavigation.selectedPage
        }

        // periphery:ignore - called by baeTests
        var previewStateForTesting: BridgePreviewState {
            importStore.previewState
        }
    #endif

    /// Re-check a Discogs key that was saved while offline. App-launch half of
    /// the deferred validation (the settings tab covers tab-open, a real search
    /// covers use-time). Core no-ops unless the stored key is `Unvalidated`, so
    /// this calls unconditionally rather than inspecting the status here.
    private func revalidateDiscogsToken() {
        let discogs = desktop.discogs
        UnansweredCommand.task(
            counting: mainAppMenuTarget.library.unanswered
        ) {
            do { try await discogs.revalidateDiscogsToken() }
            catch {
                logger.failure("Discogs revalidation on launch failed", error)
            }
        }
    }
}
