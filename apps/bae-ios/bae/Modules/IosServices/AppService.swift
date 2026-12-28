import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI

/// The iPhone's `AppService`: the shared `BaeKitServices.AppService` base, which
/// shows its errors in the session's alerts. Named to shadow the base, as the
/// macOS app's is. One per open library: a switch builds a fresh one with
/// fresh stores.
@MainActor
public final class AppService: BaeKitServices.AppService, @unchecked Sendable {
    /// What the library's screens tell the person: errors and how many
    /// tracks an add put in the queue.
    let messages: SessionMessages
    /// The Settings and Pinning screens' reads and writes.
    let settingsCalls: SettingsCalls
    /// What this iPhone keeps, which Settings and Storage follow.
    let deviceStorage: DeviceStorageStore
    let albumDetailsReads: AlbumDetailsReads
    let storageReads: StorageReads
    /// The reads and writes of a person's editor and merge.
    let personEditorReads: PersonEditorReads
    let personWrites: PersonWrites
    /// What the sources of a person's linked records give the editor.
    let personSources: PersonSources
    /// What the library's screens do to the session itself.
    private var actions: SessionActions?
    /// Sign in again to the library's Dropbox or OneDrive, with the setup
    /// that shows its steps; nil in an edition with no providers.
    public let signInAgain: ((BridgeStorageSetupRun) async throws -> BridgeStorageSetup)?

    // This is the composition root: every retained capability is constructed
    // here and assigned directly to its owner before the superclass starts.
    public init(
        appHandle: AppHandle,
        mediaControlService: MediaControlService,
        diagnostics: BridgeDiagnostics,
        bugReports: BugReports,
        config: BridgeConfig,
        seed: LibrarySessionSeed,
        host: BridgeHost,
        unanswered: UnansweredCount? = nil
    ) {
        appHandle.tellDeviceTimeZone()
        let messages = SessionMessages(unanswered: unanswered)
        let components = Self.components(
            source: (appHandle, unanswered),
            bugReports: bugReports,
            config: config,
            seed: seed,
            messages: messages
        )
        self.messages = messages
        #if BAE_OAUTH_PROVIDERS
        signInAgain = { try await appHandle.sync().signInAgain(setup: $0) }
        #else
        signInAgain = nil
        #endif
        settingsCalls = SettingsCalls(
            handle: appHandle,
            unanswered: unanswered,
            bugReporter: bugReports
        )
        deviceStorage = DeviceStorageStore(
            handle: appHandle,
            unanswered: unanswered,
            bugReporter: bugReports,
            showError: { messages.show($0) }
        )
        albumDetailsReads = AlbumDetailsReads(handle: appHandle, unanswered: unanswered)
        storageReads = StorageReads(handle: appHandle, unanswered: unanswered)
        personEditorReads = PersonEditorReads(
            handle: appHandle,
            unanswered: unanswered,
            bugReporter: bugReports
        )
        personWrites = PersonWrites(
            handle: appHandle,
            unanswered: unanswered
        )
        personSources = PersonSources(handle: appHandle, unanswered: unanswered)
        super
            .init(
                appHandle: appHandle,
                mediaControlService: mediaControlService,
                diagnostics: diagnostics,
                bugReports: bugReports,
                unanswered: unanswered,
                components: components
            )
    }

    /// The stores and services every screen of the library shares, each made
    /// from the open library's handle.
    private static func components(
        source: (AppHandle, UnansweredCount?),
        bugReports: BugReports,
        config: BridgeConfig,
        seed: LibrarySessionSeed,
        messages: SessionMessages
    ) -> AppServiceComponents {
        let (appHandle, unanswered) = source
        let playbackStore = PlaybackStore()
        let cast = Cast(handle: appHandle)
        return AppServiceComponents(
            playbackStore: playbackStore,
            configStore: ConfigStore(
                config: Config(bridge: config),
                saving: seed.saving,
                recorded: seed.recordedStorage
            ),
            syncStatusStore: SyncStatusStore(),
            membershipStore: MembershipStore(
                handle: appHandle,
                unanswered: unanswered,
                bugReporter: bugReports
            ),
            syncActivityStore: SyncActivityStore(),
            downloadStore: DownloadStore(),
            castStore: CastStore(),
            outboxStore: OutboxStore(uploadsPaused: seed.uploadsPaused),
            library: Library(
                handle: appHandle,
                unanswered: unanswered,
                bugReporter: bugReports
            ),
            playback: Playback(
                handle: appHandle,
                unanswered: unanswered,
                show: { messages.show($0) }
            ),
            queue: Queue(
                handle: appHandle,
                unanswered: unanswered,
                show: { messages.show($0) },
                confirmAdded: { messages.showAdded($0) }
            ),
            imageStore: ImageStore(handle: appHandle, unanswered: unanswered),
            sync: Sync(handle: appHandle, bugReporter: bugReports),
            downloads: Downloads(handle: appHandle),
            cast: cast,
            castStart: CastStart(
                cast: cast,
                counting: unanswered,
                report: { messages.show($0) }
            )
        )
    }

    public override func showError(_ error: DisplayError) {
        messages.show(error)
    }

    /// Start the library's subscriptions, with what its screens do to the
    /// session, and give the lock screen and Control Center its playback.
    /// Called once after construction.
    public func wireUp(actions: SessionActions) {
        self.actions = actions
        startCommonSubscriptions()
        activateMediaControls()
    }

    public func installEnvironment<Content: View>(_ content: Content) -> some View {
        guard let actions else {
            preconditionFailure("a session shows its screens after wireUp")
        }
        return installSharedEnvironment(content)
            .environment(messages)
            .environment(settingsCalls)
            .environment(deviceStorage)
            .environment(albumDetailsReads)
            .environment(storageReads)
            .environment(personEditorReads)
            .environment(personWrites)
            .environment(personSources)
            .environment(\.sessionActions, actions)
    }
}
