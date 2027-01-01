import BaeKit
import BaeKitConcurrency
import BaeKitStore
import Foundation
import Observation
import SwiftUI
import os.log

private let logger = Logger.bae("AppService")

/// The shared services one platform `AppService` constructs before handing
/// ownership to its BaeKit base. Its fields are deliberately hidden: the value
/// crosses the superclass-initialization boundary, but none of the retained
/// services can be unpacked afterward.
public struct AppServiceComponents {
    fileprivate let playbackStore: PlaybackStore
    fileprivate let configStore: ConfigStore
    fileprivate let membershipStore: MembershipStore
    fileprivate let syncStatusStore: SyncStatusStore
    fileprivate let syncActivityStore: SyncActivityStore
    fileprivate let downloadStore: DownloadStore
    fileprivate let castStore: CastStore
    fileprivate let outboxStore: OutboxStore
    fileprivate let library: Library
    fileprivate let playback: Playback
    fileprivate let queue: Queue
    fileprivate let imageStore: ImageStore
    fileprivate let sync: Sync
    fileprivate let downloads: Downloads
    fileprivate let cast: Cast
    fileprivate let castStart: CastStart

    public init(
        playbackStore: PlaybackStore,
        configStore: ConfigStore,
        syncStatusStore: SyncStatusStore,
        membershipStore: MembershipStore,
        syncActivityStore: SyncActivityStore,
        downloadStore: DownloadStore,
        castStore: CastStore,
        outboxStore: OutboxStore,
        library: Library,
        playback: Playback,
        queue: Queue,
        imageStore: ImageStore,
        sync: Sync,
        downloads: Downloads,
        cast: Cast,
        castStart: CastStart
    ) {
        self.playbackStore = playbackStore
        self.configStore = configStore
        self.syncStatusStore = syncStatusStore
        self.membershipStore = membershipStore
        self.syncActivityStore = syncActivityStore
        self.downloadStore = downloadStore
        self.castStore = castStore
        self.outboxStore = outboxStore
        self.library = library
        self.playback = playback
        self.queue = queue
        self.imageStore = imageStore
        self.sync = sync
        self.downloads = downloads
        self.cast = cast
        self.castStart = castStart
    }
}

#if DEBUG
    public struct AppServiceTestState {
        public let nowPlaying: BridgePlaybackValueState
        public let failure: BridgePlaybackErrorReason?
        public let manualQueue: [BridgeQueueEntry]
        public let receivers: [BridgeListedCastReceiver]
        public let listsNothing: Bool
        public let castingDevice: BridgeCastReceiver?
        public let castingDeviceName: String?
        public let receiverWithoutVolume: String?
    }
#endif

/// Root application object for one unlocked library — the platform-shared base.
/// Not `@Observable`: the reactive state lives on the contained stores. Conforms
/// to `Observable` (empty) so it can sit in SwiftUI's `@Environment`.
///
/// Each platform subclasses this with its own stored services (the desktop
/// import/export layer on macOS) and its own `init` / `wireUp`; the shared
/// stores, domain services, common projections, and media-control plumbing live
/// here. One instance per unlocked library: switching libraries builds a fresh
/// one with fresh stores.
@MainActor
open class AppService: @unchecked Sendable, Observable {
    // The immutable `Sendable` handle and domain services are marked
    // `nonisolated` so they read from any context (the app delegates touch
    // `appHandle`/`sync` off the main actor when tearing a library down). Within
    // a module the compiler infers this for `let`s of `Sendable` type on a
    // `@MainActor` class; across the package boundary it must be explicit.

    /// Handle to the core via the uniffi bridge. All library, playback, and
    /// sync requests go through this.
    private nonisolated let appHandle: AppHandle

    /// The process-lifetime telemetry sink (built at launch, before this
    /// library opened). Host-originated events route through it; unlike
    /// `appHandle` it outlives any one library, so switching libraries keeps the
    /// same sink.
    private nonisolated let diagnostics: BridgeDiagnostics

    /// Where this library's services and views report bugs.
    private let bugReports: BugReports

    /// The count that the library's host gives the screens, in which their
    /// commands count.
    private let unanswered: UnansweredCount?

    /// Drives the platform Now Playing surface and remote-control events, kept
    /// in sync with `playbackStore.nowPlaying`.
    private nonisolated let mediaControlService: MediaControlService

    // MARK: - Stores

    private let playbackStore: PlaybackStore
    private let configStore: ConfigStore
    private let syncStatusStore: SyncStatusStore
    private let syncActivityStore: SyncActivityStore
    /// The bytes each downloading release has moved.
    private let downloadStore: DownloadStore
    /// Which device playback is on, and what the picker found while it was open.
    private let castStore: CastStore
    /// Cloud outbox mirror — which releases have uploads queued, the
    /// sync-pause flag, and each upload's transfer.
    private let outboxStore: OutboxStore

    private let membershipStore: MembershipStore
    private let commonSubscriptions: CommonSubscriptions
    private let libraryProjectionStore: LibraryProjectionStore

    // MARK: - Domain services
    //
    // Narrow, per-domain projections of `AppHandle` that views read via
    // `@Environment(...)` instead of reaching for `appService.appHandle`.

    private nonisolated let library: Library
    private nonisolated let playback: Playback
    private nonisolated let queue: Queue
    /// The app's image pipeline: fetch, decode-at-size, bounded decoded cache.
    private nonisolated let imageStore: ImageStore
    private nonisolated let sync: Sync
    private nonisolated let downloads: Downloads
    /// Cast transport: browse for devices, and move playback to or from one.
    private nonisolated let cast: Cast
    /// The cast the person started last, while it connects, whichever place
    /// started it.
    private let castStart: CastStart
    private let playbackValues: PlaybackValueHandler

    #if DEBUG
        private let testAccess: AppServiceTestAccess
    #endif

    /// Build the shared half of an `AppService` around an already-open,
    /// already-unlocked `AppHandle` and the services constructed for it. Pure
    /// field assignment; every side effect lives in the subclass `wireUp()`
    /// after construction.
    public init(
        appHandle: AppHandle,
        mediaControlService: MediaControlService,
        diagnostics: BridgeDiagnostics,
        bugReports: BugReports,
        unanswered: UnansweredCount?,
        components: AppServiceComponents,
        searchClock: any Clock<Duration> = ContinuousClock()
    ) {
        self.appHandle = appHandle
        self.bugReports = bugReports
        self.unanswered = unanswered
        membershipStore = components.membershipStore
        self.mediaControlService = mediaControlService
        self.diagnostics = diagnostics
        playbackStore = components.playbackStore
        configStore = components.configStore
        syncStatusStore = components.syncStatusStore
        syncActivityStore = components.syncActivityStore
        downloadStore = components.downloadStore
        castStore = components.castStore
        outboxStore = components.outboxStore
        commonSubscriptions = CommonSubscriptions(
            appHandle: appHandle,
            configStore: components.configStore,
            syncStatusStore: components.syncStatusStore,
            syncActivityStore: components.syncActivityStore,
            outboxStore: components.outboxStore,
            downloadStore: components.downloadStore,
            playbackStore: components.playbackStore,
            castStore: components.castStore,
            bugReporter: bugReports,
            unanswered: unanswered
        )
        libraryProjectionStore = LibraryProjectionStore(
            library: components.library,
            bugReporter: bugReports,
            clock: searchClock
        )
        library = components.library
        playback = components.playback
        queue = components.queue
        imageStore = components.imageStore
        sync = components.sync
        downloads = components.downloads
        cast = components.cast
        castStart = components.castStart
        playbackValues = PlaybackValueHandler(
            playbackStore: components.playbackStore,
            castStore: components.castStore
        )
        #if DEBUG
            testAccess = AppServiceTestAccess(
                playbackStore: components.playbackStore,
                castStore: components.castStore
            )
        #endif
    }

    public var libraryId: String { configStore.config.libraryId }
    public var libraryPath: String { configStore.config.libraryPath }

    /// Where the library is kept.
    public var libraryHome: LibraryHome { configStore.home }

    /// Close the library so nothing of this process holds its store: save
    /// where playback was, stop its services and sync, close the store, and
    /// shut the core's runtime down, off the main actor, writing each step to
    /// `closing` when the app shows the close. The library is closed whether
    /// or not this throws: a failure says
    /// what went wrong while closing it.
    public func close(showing closing: LibraryClosingSteps?) async throws {
        let bridgeClosing = closing?.closing
        try await DetachedWork.run { [appHandle] in
            try appHandle.closeLibrary(closing: bridgeClosing)
        }
    }

    public func triggerSync() {
        sync.nudges.triggerSync()
    }

    public nonisolated func renameLibrary(
        to name: String
    ) async throws {
        try await sync.renameLibrary(name)
    }

    #if os(macOS)
        public func activateMediaControls(previewAudio: PreviewAudio) {
            mediaControlService.activate(
                playback: playback,
                previewAudio: previewAudio,
                playbackStore: playbackStore
            )
        }
    #else
        public func activateMediaControls() {
            mediaControlService.activate(
                playback: playback,
                playbackStore: playbackStore
            )
        }
    #endif

    public func deactivateMediaControls() {
        mediaControlService.deactivate(playbackStore: playbackStore)
    }

    #if os(macOS)
        public func registerArtworkAnalyzer(
            _ analyzer: ArtworkAnalyzerCallback
        ) {
            appHandle.registerArtworkAnalyzer(analyzer: analyzer)
        }
    #endif

    /// Returns once, when core decides to reset this copy immediately: sync
    /// found that another installation uses this device's id and this copy
    /// is the one behind. Fails as cancelled when the library closes first.
    public func copyReset() async throws -> BridgeCopyReset {
        try await appHandle.sync().copyReset()
    }

    /// Wait in `slot` for core to decide that this library's copy is behind
    /// and must reset (`copyReset`), which core decides at most once, and hand
    /// the decision to `onReset`. A library that closes first ends the wait
    /// with nothing to show, as does a cancel of `slot`; any other failure of
    /// the wait is a bug.
    public func waitForCopyReset(
        in slot: CancellableTaskSlot,
        onReset: @escaping @MainActor (BridgeCopyReset) -> Void
    ) {
        let libraryId = self.libraryId
        let bugReports = self.bugReports
        slot.replace(
            "copy reset of \(libraryId)",
            work: { try await self.copyReset() },
            onSuccess: onReset,
            onError: { error in
                switch error {
                case BridgeError.Cancelled:
                    logger.debug(
                        "The wait for a copy reset of \(libraryId) ended because its library closed"
                    )
                case BridgeError.ShuttingDown:
                    logger.debug(
                        "The wait for a copy reset of \(libraryId) ended because bae is shutting down"
                    )
                default:
                    logger.reportBug(
                        operation: "BridgeSync.copyReset",
                        detail: AppBug(
                            "the wait for a copy reset failed",
                            error: error,
                            localDetail: "the library \(libraryId)"
                        ),
                        to: bugReports
                    )
                }
            }
        )
    }

    /// Give back the memory the open library's store keeps cached. Reads
    /// after it load what they need again.
    public func releaseMemory() async throws {
        try await appHandle.releaseMemory()
    }

    /// Report that a host UI screen was opened, as a typed telemetry event,
    /// through the process-lifetime telemetry sink. Infallible — telemetry must
    /// never affect navigation. This is the only host-originated event;
    /// everything else the core emits itself. Local logging is separate
    /// (`BaeLogger`) and stays on-device.
    public nonisolated func reportScreen(_ screen: BridgeScreen) {
        diagnostics.event(event: .screenOpened(screen: screen))
    }

    /// Route a caught error to the platform's error surface. An error core says
    /// has no line — a cancellation — is dropped rather than surfaced empty.
    public func showError(_ error: any Error) {
        guard let displayed = DisplayError(error) else { return }
        showError(displayed)
    }

    /// Route a display error to the platform's error surface. The macOS
    /// subclass overrides this to route through its global alert (`UiStore`).
    open func showError(_ error: DisplayError) {
        preconditionFailure(
            "macOS AppService must override showError to route through UiStore"
        )
    }

    public func startCommonSubscriptions() {
        membershipStore.start()
        commonSubscriptions.start(
            applying: PlaybackApplies(
                values: { [weak self] values in
                    self?.playbackValues.apply(values)
                },
                timeline: { [weak self] timeline in
                    self?.playbackStore.applyTimeline(timeline)
                    self?.mediaControlService.applyTimeline(timeline)
                },
                queueStatus: { [weak self] status in
                    self?.playbackValues.applyQueueStatus(status)
                    self?.mediaControlService
                        .updateCommandAvailability(
                            hasNext: status.hasNext,
                            hasPrevious: status.hasPrevious
                        )
                },
                upNext: { [weak self] upNext in
                    self?.playbackValues.applyUpNext(upNext)
                },
                preview: { [weak self] preview in
                    self?.applyPlatformPreview(preview)
                },
                mediaControl: { [weak self] media in
                    guard let self else { return }
                    mediaControlService.applyMedia(media, images: imageStore)
                }
            ),
            onError: { [weak self] error in
                let what = "a read of the library's state failed"
                if let shown = logger.failure(what, error) {
                    self?.showError(shown)
                }
            }
        )
    }

    open func applyPlatformPreview(_: BridgePreviewState) {}

    #if DEBUG
        public var stateForTesting: AppServiceTestState {
            testAccess.state
        }

        public var syncStatusStoreForTesting: SyncStatusStore {
            syncStatusStore
        }

        public var syncActivityStoreForTesting: SyncActivityStore {
            syncActivityStore
        }

        public var uploadsPausedForTesting: Bool {
            outboxStore.uploadsPaused
        }

        public var downloadsPausedForTesting: Bool? {
            downloadStore.downloadsPaused
        }

        public var libraryProjectionStoreForTesting: LibraryProjectionStore {
            libraryProjectionStore
        }
    #endif

    #if DEBUG && os(macOS)
        /// How many changes of the library's live queries core has yet to
        /// hand the screen reads that pull them, with the changes playback
        /// has yet to write: each reaches its reads after the call that
        /// asked for it returns.
        public nonisolated var undeliveredChanges: UInt64 {
            undeliveredLiveQueryChanges(handle: appHandle)
        }

        /// How much core still works on that will change what the screen
        /// reads see without the app doing anything: what waits for a read
        /// to pull is not in it.
        public nonisolated var coreWorks: UInt64 {
            coreWorkCount(handle: appHandle)
        }

        /// Stop playback, which a test on the real core does before its next
        /// case: the app has no control that stops it.
        public nonisolated func stopPlayback() {
            appHandle.playback().stop()
        }
    #endif
}

extension AppService {
    public func installSharedEnvironment<Content: View>(
        _ content: Content
    ) -> some View {
        content
            .environment(playbackStore)
            .environment(configStore)
            .environment(syncStatusStore)
            .environment(membershipStore)
            .environment(syncActivityStore)
            .environment(libraryProjectionStore)
            .environment(downloadStore)
            .environment(outboxStore)
            .environment(downloads)
            .environment(imageStore)
            .environment(library)
            .environment(playback)
            .environment(queue)
            .environment(sync)
            .environment(cast)
            .environment(castStart)
            .environment(castStore)
            .environment(bugReports)
            .environment(\.commandCount, unanswered)
            .libraryHome(of: configStore)
    }
}
