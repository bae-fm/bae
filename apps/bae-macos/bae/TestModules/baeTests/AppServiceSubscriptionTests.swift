import BaeKit
import BaeKitServices
import Combine
import MediaPlayer
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeTestSupport

/// Drives the real macOS `AppService` with a faked `AppHandle` (no live
/// core) through the subscriptions it starts. These read and write
/// process-global singletons (Now Playing info + remote command center), so
/// every suite here is serialized and resets state on exit.
@MainActor
@Suite("Playback failure display", .serialized)
struct PlaybackFailureDisplayTests {
    @Test(
        "the failure alert shows the latest failure in the playback values until the values have none"
    )
    func playbackFailureFollowsTheValues() async throws {
        let handle = FakeAppHandle()
        let appService = makeAppService(handle: handle)
        appService.startCommonSubscriptions()

        handle.deliverPlayback(
            playbackValues(state: .stopped, failure: .syncDisconnected)
        )
        try await Wait.until {
            if case .syncDisconnected = appService.stateForTesting.failure {
                return true
            }
            return false
        }

        // A later failure replaces the one shown.
        handle.deliverPlayback(
            playbackValues(state: .stopped, failure: .originalMissing)
        )
        try await Wait.until {
            if case .originalMissing = appService.stateForTesting.failure {
                return true
            }
            return false
        }

        // Values with no failure, which core sends after a dismissal, close the alert.
        handle.deliverPlayback(playbackValues(state: .stopped))
        try await Wait.until { appService.stateForTesting.failure == nil }
        #expect(!appService.hasDisplayedErrorForTesting)
    }
}

@MainActor
@Suite("Queue additions", .serialized)
struct QueueAdditionTests {
    @Test(
        "each add publishes how many tracks it added, and an add of none publishes nothing"
    )
    func addCountsReachTheBadge() async throws {
        let handle = FakeAppHandle()
        let store = PlaybackStore()
        let addedCounts = CallLog<Int>()
        let subscription = store.queueItemsAddedPublisher
            .sink { addedCounts.record($0) }
        defer { subscription.cancel() }
        let queue = Queue(
            handle: handle,
            holding: nil,
            show: { _ in },
            confirmAdded: { store.publishQueueItemsAdded($0) }
        )

        // Two adds of the same number of tracks each show their own badge.
        queue.addToQueue(["a", "b", "c"])
        queue.insertInQueue(["a", "b", "c"], 1)
        try await Wait.until { addedCounts.all == [3, 3] }

        queue.addNext(["missing"])
        queue.addNext(["a"])
        try await Wait.until { addedCounts.all == [3, 3, 1] }
    }
}

@MainActor
@Suite("Sync status", .serialized)
struct SyncStatusSubscriptionTests {
    @Test(
        "each pulled sync status reaches its store, and a failed read shows as unreadable until the next value"
    )
    func pulledSyncStatusReachesTheStore() async throws {
        let handle = FakeAppHandle()
        let appService = makeAppService(handle: handle)
        let store = appService.syncStatusStoreForTesting
        appService.startCommonSubscriptions()
        #expect(store.shown == nil && !store.unreadable)

        let synced = BridgeSyncStatusSnapshot(
            shown: .fixtureSynced,
            setupRunning: false,
            hasCloudHome: true,
            undoneSetup: nil
        )
        handle.deliverSyncStatus(synced)
        try await Wait.until { store.shown?.status == .synced }

        handle.failSyncStatusRead(
            .Diagnostic(category: .database, detail: "the read failed")
        )
        try await Wait.until { store.unreadable }

        handle.deliverSyncStatus(synced)
        try await Wait.until { store.shown?.status == .synced }
    }
}

@MainActor
@Suite("Sync activity", .serialized)
struct SyncActivitySubscriptionTests {
    @Test("each pulled indicator reaches its store")
    func pulledIndicatorReachesTheStore() async throws {
        let handle = FakeAppHandle()
        let appService = makeAppService(handle: handle)
        let store = appService.syncActivityStoreForTesting
        appService.startCommonSubscriptions()
        #expect(store.indicator == nil)

        handle.deliverSyncIndicator(indicator(moving: true))
        try await Wait.until { store.indicator?.moving == true }

        handle.deliverSyncIndicator(indicator(moving: false))
        try await Wait.until { store.indicator?.moving == false }
    }

    @Test("each pulled Uploading line reaches its store, and none clears it")
    func pulledUploadingLineReachesTheStore() async throws {
        let handle = FakeAppHandle()
        let appService = makeAppService(handle: handle)
        let store = appService.syncActivityStoreForTesting
        appService.startCommonSubscriptions()
        #expect(store.uploads == nil)

        handle.deliverUploadingLine(
            BridgeUploadQueueActivity(
                batch: BridgeTransferBatch(done: 0, total: 2),
                wait: nil
            )
        )
        try await Wait.until { store.uploads?.batch.total == 2 }

        handle.deliverUploadingLine(nil)
        try await Wait.until { store.uploads == nil }
    }

    private func indicator(moving: Bool) -> BridgeSyncIndicator {
        BridgeSyncIndicator(moving: moving, held: false, failure: nil)
    }
}

@MainActor
@Suite("Open invites", .serialized)
struct InvitesSubscriptionTests {
    @Test("each pulled list of invites reaches the membership store")
    func pulledInvitesReachTheStore() async throws {
        let handle = FakeAppHandle()
        let store = MembershipStore(
            handle: handle,
            holding: nil,
            bugReporter: RecordingBugReporter()
        )
        store.start()
        store.show()
        #expect(store.inviteEntries.isEmpty)

        handle.fakeSettings.deliverInvites([invite(id: "11")])
        try await Wait.until { store.inviteEntries.map(\.rowId) == ["11"] }

        handle.fakeSettings.deliverInvites([])
        try await Wait.until { store.inviteEntries.isEmpty }
    }

    @Test(
        "an invite a sharing refusal ended reaches the store beside the open ones"
    )
    func refusedInvitesReachTheStore() async throws {
        let handle = FakeAppHandle()
        let store = MembershipStore(
            handle: handle,
            holding: nil,
            bugReporter: RecordingBugReporter()
        )
        store.start()
        store.show()

        let refused = BridgeRefusedInvite(
            operation: 7,
            address: "dan@example.com",
            addressInitials: "D",
            refusal: .invalidAddress,
            reasonKey: "core.invite.refused.invalid_address"
        )
        handle.fakeSettings.deliverInvites(
            [invite(id: "11")],
            refused: [refused]
        )
        try await Wait.until { store.inviteEntries.count == 2 }

        #expect(store.inviteEntries.first?.rowId == "11")
        #expect(store.inviteEntries.contains { $0.refusedInvite == refused })
    }

    @Test(
        "the invites are read while a screen shows them; the admin and people reads run throughout"
    )
    func shownReadsFollowTheScreen() async throws {
        let handle = FakeAppHandle()
        let store = MembershipStore(
            handle: handle,
            holding: nil,
            bugReporter: RecordingBugReporter()
        )

        store.start()
        #expect(
            Set(handle.fakeSettings.subscribed) == ["members", "membersView"],
            "the menu bar's admin read and the title bar's picture"
        )

        store.show()
        #expect(
            Array(handle.fakeSettings.subscribed.dropFirst(2)) == ["invites"]
        )
        handle.fakeSettings.deliverInvites([invite(id: "11")])
        try await Wait.until { store.inviteEntries.map(\.rowId) == ["11"] }

        store.hide()
        try await Wait.until { handle.fakeSettings.invitesCancels == 1 }
        #expect(
            store.inviteEntries.isEmpty,
            "the store clears the invites when the screen stops reading them"
        )

        store.show()
        #expect(
            handle.fakeSettings.subscribed.filter { $0 == "invites" }.count == 2
        )

        store.showAdminChanges(at: .library)
        store.showAdminChanges(at: .library)
        store.showAdminChanges(at: .members)
        #expect(
            handle.fakeSettings.subscribed.filter {
                $0.hasPrefix("adminChanges")
            }
                == ["adminChanges library", "adminChanges members"],
            "showing a place again starts no second read"
        )
        #expect(
            handle.fakeSettings.subscribed.filter { $0 == "members" }.count == 1
        )
    }

    @Test(
        "retry reads the people, the admin and the invites again and clears the failure"
    )
    func retryReadsAgain() throws {
        let handle = FakeAppHandle()
        let store = MembershipStore(
            handle: handle,
            holding: nil,
            bugReporter: RecordingBugReporter()
        )
        store.start()
        store.show()
        #expect(
            handle.fakeSettings.subscribed.filter { $0 == "membersView" }.count
                == 1
        )

        store.retry()

        #expect(
            handle.fakeSettings.subscribed.filter { $0 == "membersView" }.count
                == 2
        )
        #expect(
            handle.fakeSettings.subscribed.filter { $0 == "members" }.count == 2
        )
        #expect(
            handle.fakeSettings.subscribed.filter { $0 == "invites" }.count == 2
        )
        #expect(store.error == nil)
    }

    @Test(
        "the waiting join request leaves out the closed invites and stays until the next read answers"
    )
    func waitingRequestFollowsTheClosedInvites() async throws {
        let handle = FakeAppHandle()
        let store = MembershipStore(
            handle: handle,
            holding: nil,
            bugReporter: RecordingBugReporter()
        )
        store.start()
        store.show()

        store.showWaitingRequest(closed: [])
        handle.fakeSettings.waitingRequestReads.last?.read.values
            .deliver(invite(id: "11"))
        try await Wait.until { store.waitingRequest.shown?.value?.id == "11" }

        store.showWaitingRequest(closed: ["11"])
        #expect(
            handle.fakeSettings.waitingRequestReads.map(\.closed) == [
                [], ["11"],
            ]
        )
        #expect(
            store.waitingRequest.shown?.value?.id == "11",
            "the store keeps the waiting request until the new read returns its first value"
        )
        handle.fakeSettings.waitingRequestReads.last?.read.values.deliver(nil)
        try await Wait.until {
            store.waitingRequest.shown?.key == ["11"]
                && store.waitingRequest.shown?.value == nil
        }
    }

    @Test(
        "an invite's sheet reads its invite by id, and shows no invite once the invite ends"
    )
    func shownInviteFollowsItsRead() async throws {
        let handle = FakeAppHandle()
        let store = MembershipStore(
            handle: handle,
            holding: nil,
            bugReporter: RecordingBugReporter()
        )
        store.start()
        store.show()

        store.showInvite("11")
        #expect(handle.fakeSettings.inviteReads.map(\.inviteId) == ["11"])
        handle.fakeSettings.inviteReads.last?.read.values
            .deliver(invite(id: "11"))
        try await Wait.until { store.invite.shown?.value?.id == "11" }

        handle.fakeSettings.inviteReads.last?.read.values.deliver(nil)
        try await Wait.until {
            store.invite.shown?.key == "11"
                && store.invite.shown?.value == nil
        }

        store.hideInvite()
        #expect(store.invite.shown == nil)
    }

    private func invite(id: String) -> BridgeInvite {
        BridgeInvite(
            id: id,
            member: "member-1",
            label: "dan@example.com",
            labelInitials: "D",
            access: .providerAccount(email: "dan@example.com"),
            shown: .code(code: "invite-code", progress: .waiting),
            held: nil
        )
    }
}

@MainActor
@Suite("Library name", .serialized)
struct LibraryNameStoreTests {
    @Test("the name is read while a screen follows it, and goes with it")
    func nameIsReadWhileFollowed() async throws {
        let handle = FakeAppHandle()
        let store = LibraryNameStore(
            handle: handle,
            holding: nil,
            showError: { _ in }
        )
        #expect(
            handle.fakeSettings.subscribed.isEmpty,
            "nothing reads the name unasked"
        )

        let following = Task { await store.follow() }
        try await Wait.until {
            handle.fakeSettings.subscribed == ["libraryName"]
        }
        following.cancel()
        await following.value

        #expect(store.name == nil)
        #expect(handle.fakeSettings.subscribed == ["libraryName"])
    }

    @Test("opening the common subscriptions reads no library name")
    func commonSubscriptionsReadNoName() {
        let handle = FakeAppHandle()
        let appService = makeAppService(handle: handle)
        appService.startCommonSubscriptions()

        #expect(!handle.fakeSettings.subscribed.contains("libraryName"))
        #expect(
            Set(handle.fakeSettings.subscribed) == ["members", "membersView"]
        )
    }
}

private let playingState = BridgePlaybackValueState.playing(
    track: BridgeNowPlayingTrack(
        track: BridgePlayingTrack(trackId: "track-1", durationMs: 120_000),
        display: .library(
            track: BridgeListedTrack(
                trackId: "track-1",
                display: BridgeTrackDisplay(
                    title: "Track Title",
                    artistLine: .named("Artist Name"),
                    albumId: "album-1",
                    releaseId: "release-1",
                    albumTitle: "Album Title",
                    coverImage: nil
                ),
                durationClock: .length(ms: 0),
                durationMs: 0,
                rating: .hidden
            )
        )
    )
)

@MainActor
@Suite("AppService media control", .serialized)
struct AppServiceMediaControlTests {
    /// The system's Now Playing info was written.
    private static let written = [
        Wait.Notice(MediaControlService.didWriteNowPlaying, of: nil)
    ]

    @Test("an idle import preview does not clear library Now Playing")
    func idlePreviewKeepsLibraryNowPlaying() async throws {
        let infoCenter = MPNowPlayingInfoCenter.default()
        infoCenter.nowPlayingInfo = nil
        defer { infoCenter.nowPlayingInfo = nil }
        let handle = FakeAppHandle()
        let appService = makeAppService(handle: handle)
        appService.startCommonSubscriptions()

        let state = playingState
        handle.deliverPlayback(playbackValues(state: state))
        handle.deliverMedia(.library(state: state))
        handle.deliverTimeline(line(trackId: "track-1", positionMs: 30_000))

        try await Wait.until(notices: Self.written) {
            infoCenter.nowPlayingInfo?[MPMediaItemPropertyTitle] as? String
                == "Track Title"
        }
    }

    @Test(
        "a line that comes before its track's value shows once that track does"
    )
    func positionBeforeItsTrackShowsWithTheTrack() async throws {
        let infoCenter = MPNowPlayingInfoCenter.default()
        infoCenter.nowPlayingInfo = nil
        defer { infoCenter.nowPlayingInfo = nil }
        let handle = FakeAppHandle()
        let appService = makeAppService(handle: handle)
        appService.startCommonSubscriptions()

        handle.deliverPlayback(
            playbackValues(state: playing(trackId: "track-1"))
        )
        handle.deliverMedia(.library(state: playing(trackId: "track-1")))
        try await Wait.until {
            appService.stateForTesting.nowPlaying.trackId == "track-1"
        }
        handle.deliverTimeline(line(trackId: "track-2", positionMs: 30_000))
        handle.deliverPlayback(
            playbackValues(state: playing(trackId: "track-2"))
        )
        handle.deliverMedia(.library(state: playing(trackId: "track-2")))

        try await Wait.until(notices: Self.written) {
            infoCenter.nowPlayingInfo?[
                MPNowPlayingInfoPropertyElapsedPlaybackTime
            ] as? Double == 30.0
        }
    }
}

/// A library line core's timeline tells.
private func line(trackId: String, positionMs: Int64)
    -> BridgePlaybackTimeline
{
    BridgePlaybackTimeline(
        library: BridgeTimelinePoint(
            trackId: trackId,
            positionMs: positionMs,
            durationMs: 120_000,
            moving: true,
            atMs: Int64(fixedDate.timeIntervalSince1970) * 1000,
            seeks: 0
        ),
        preview: nil
    )
}

private func playing(trackId: String) -> BridgePlaybackValueState {
    .playing(
        track: BridgeNowPlayingTrack(
            track: BridgePlayingTrack(trackId: trackId, durationMs: 120_000),
            display: .library(
                track: BridgeListedTrack(
                    trackId: trackId,
                    display: BridgeTrackDisplay(
                        title: "Track Title",
                        artistLine: .named("Artist Name"),
                        albumId: "album-1",
                        releaseId: "release-1",
                        albumTitle: "Album Title",
                        coverImage: nil
                    ),
                    durationClock: .length(ms: 0),
                    durationMs: 0,
                    rating: .hidden
                )
            )
        )
    )
}

private func playbackValues(
    state: BridgePlaybackValueState,
    failure: BridgePlaybackErrorReason? = nil
) -> BridgePlaybackValues {
    BridgePlaybackValues(
        state: state,
        volume: 1,
        isMuted: false,
        remote: .local,
        failure: failure
    )
}

// MARK: - Test doubles

/// The instant the tests' Now Playing measures elapsed time against, which
/// stands still, so an elapsed time reads what was written.
private let fixedInstant = ContinuousClock.now
/// The wall clock the tests' Now Playing reads core's lines against, which
/// stands still at each line's moment.
private let fixedDate = Date(timeIntervalSince1970: 1_000_000)

@MainActor
private func makeAppService(
    handle: FakeAppHandle = FakeAppHandle(),
    uiStore: UiStore = UiStore()
) -> bae.AppService {
    bae.AppService(
        appHandle: handle,
        mediaControlService: MediaControlService(
            now: { fixedInstant },
            wallNow: { fixedDate }
        ),
        diagnostics: configureDiagnostics(
            config: .disabled,
            bugReporter: RecordingBugReporter()
        ),
        bugReports: .recording(),
        uiStore: uiStore,
        config: testBridgeConfig(),
        seed: emptySeed,
        host: TestHost.make(),
        holding: nil
    )
}

/// The configuration of a freshly opened test library.
private func testBridgeConfig() -> BridgeConfig {
    .test()
}

/// An empty upload queue, as a freshly opened library's core reports it.
@MainActor
private var emptySeed: LibrarySessionSeed {
    LibrarySessionSeed(
        uploadsPaused: false,
        saving: .test,
        recordedStorage: .test()
    )
}

/// The transfers area of `FakeAppHandle`, whose reads and feeds hand over
/// nothing.
private final class SilentTransfers: BridgeTransfers, @unchecked Sendable {
    init() {
        super.init(noHandle: BridgeTransfers.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    override func feedDownloadTransfers() -> TransfersFastValueStream {
        NoopTransfersFastValueStream()
    }

    override func subscribeDownloadCounts() -> DownloadCountsSubscription {
        SilentDownloadCounts()
    }

    override func feedOutboxTransfers() -> BridgeOutboxFeeds {
        .streams(
            releases: NoopTransfersFastValueStream(),
            total: NoopTransfersFastValueStream()
        )
    }
}

/// The sync calls of a `FakeAppHandle`, answering the reads the macOS
/// `AppService` opens.
private final class FakeSync: BridgeSync, @unchecked Sendable {
    let syncStatus = FakeSyncStatus()
    let syncIndicator = FakeSyncIndicator()
    let uploadingLine = FakeUploadingLine()

    init() {
        super.init(noHandle: BridgeSync.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    override func subscribeSyncStatus() -> SyncStatusSubscription {
        syncStatus
    }

    override func subscribeSyncIndicator() -> SyncIndicatorSubscription {
        syncIndicator
    }

    override func subscribeSyncing() -> SyncingSubscription {
        SilentSyncing()
    }

    override func subscribeUploadingLine() -> UploadingLineSubscription {
        uploadingLine
    }

    override func subscribePinningLine() -> PinningLineSubscription {
        SilentPinningLine()
    }

    override func subscribeMovingToThisDeviceLine()
        -> MovingToThisDeviceLineSubscription
    {
        SilentMovingToThisDeviceLine()
    }

    override func subscribeUploadsPaused() -> UploadsPausedSubscription {
        SilentUploadsPaused()
    }
}

/// A handle-less `AppHandle` that answers the reads the macOS `AppService`
/// constructor and its subscriptions make, so a test can build the real
/// service without a live core.
private final class FakeAppHandle: AppHandle, @unchecked Sendable {
    private let player = FakePlayback()
    private let syncCalls = FakeSync()
    let fakeSettings = FakeSettings()

    func deliverSyncIndicator(_ indicator: BridgeSyncIndicator) {
        syncCalls.syncIndicator.values.deliver(indicator)
    }

    func deliverUploadingLine(_ line: BridgeUploadQueueActivity?) {
        syncCalls.uploadingLine.values.deliver(line)
    }

    func deliverSyncStatus(_ status: BridgeSyncStatusSnapshot) {
        syncCalls.syncStatus.values.deliver(status)
    }

    func failSyncStatusRead(_ error: BridgeError) {
        syncCalls.syncStatus.values.fail(error)
    }

    init() {
        super.init(noHandle: AppHandle.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        super.init(unsafeFromHandle: handle)
    }

    override func settings() -> BridgeSettings { fakeSettings }

    override func sync() -> BridgeSync {
        syncCalls
    }

    override func playback() -> BridgePlayback {
        player
    }

    override func `import`() -> BridgeImport {
        UntouchedImport()
    }

    override func transfers() -> BridgeTransfers {
        SilentTransfers()
    }

    override func feedActivityBars() -> FastValueStream {
        NoopFastValueStream()
    }

    func deliverPlayback(_ value: BridgePlaybackValues) {
        player.playbackValues.deliver(value)
    }

    func deliverTimeline(_ timeline: BridgePlaybackTimeline) {
        player.timeline.deliver(timeline)
    }

    func deliverMedia(_ value: BridgeMediaControlPlayback) {
        player.mediaControl.deliver(value)
    }
}

/// The settings of [FakeAppHandle]: silent reads, and the membership and
/// invite reads it records.
private final class FakeSettings: BridgeSettings, @unchecked Sendable {
    private let invites = FakeInvites()
    private let subscribedNames = CallLog<String>()

    /// The membership and library-name reads opened so far, in order.
    var subscribed: [String] { subscribedNames.all }
    /// How many times an invites read has been ended.
    var invitesCancels: Int { invites.cancels }

    private func record(_ name: String) {
        subscribedNames.record(name)
    }

    init() {
        super.init(noHandle: BridgeSettings.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake has no core object")
    }

    override func subscribeConfig() -> ConfigSubscription {
        SilentConfig()
    }

    override func subscribeSaving() -> SavingSubscription {
        SilentSaving()
    }

    override func subscribeRecordedStorage() -> RecordedStorageSubscription {
        SilentRecordedStorage()
    }

    override func subscribeLibraryName() -> LibraryNameSubscription {
        record("libraryName")
        return SilentLibraryName()
    }

    override func subscribeMembers() -> MembersSubscription {
        record("members")
        return SilentMembers()
    }

    override func subscribeMembersView() -> MembersViewSubscription {
        record("membersView")
        return SilentPeople()
    }

    override func subscribeInvites() -> InvitesSubscription {
        record("invites")
        return invites
    }

    override func subscribeAdminChanges(place: BridgeAdminChangePlace) throws
        -> AdminChangesSubscription
    {
        record("adminChanges \(place)")
        return SilentAdminChanges()
    }

    private let waitingReads =
        CallLog<(closed: [String], read: FakeOpenInvite)>()
    /// The reads of the waiting join request opened so far, each with the
    /// invites it leaves out, in order.
    var waitingRequestReads: [(closed: [String], read: FakeOpenInvite)] {
        waitingReads.all
    }

    private let inviteReadList =
        CallLog<(inviteId: String, read: FakeOpenInvite)>()
    /// The reads of one invite opened so far, each with its invite id, in
    /// order.
    var inviteReads: [(inviteId: String, read: FakeOpenInvite)] {
        inviteReadList.all
    }

    override func subscribeInvite(invite: String) throws
        -> OpenInviteSubscription
    {
        let read = FakeOpenInvite()
        inviteReadList.record((invite, read))
        return read
    }

    override func subscribeWaitingJoinRequest(closed: [String]) throws
        -> OpenInviteSubscription
    {
        let read = FakeOpenInvite()
        waitingReads.record((closed.sorted(), read))
        return read
    }

    func deliverInvites(
        _ value: [BridgeInvite],
        refused: [BridgeRefusedInvite] = []
    ) {
        invites.values.deliver(
            value.map { .open(invite: $0) }
                + refused.map { .refused(refused: $0) }
        )
    }
}

/// A handle-less `BridgePlayback` that answers the playback reads the macOS
/// `AppService` starts, and the queue's adds.
private final class FakePlayback: BridgePlayback, @unchecked Sendable {
    let queueStatus = FakeQueueStatus()
    let upNext = FakeUpNext()
    let preview = FakePreview()
    let mediaControl = FakeMediaControl()
    let playbackValues = FakePlaybackValues()
    let timeline = FakePlaybackTimeline()

    init() {
        super.init(noHandle: BridgePlayback.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake playback is made by init()")
    }

    /// The service tells core the device's time zone as it is built.
    override func setLocalTimeZone(zone: BridgeLocalTimeZone) {}

    override func subscribePlaybackValues() -> PlaybackValuesSubscription {
        playbackValues
    }

    /// The library holds every track but "missing", which an add leaves out.
    private func tracksAdded(_ trackIds: [String]) -> UInt32 {
        UInt32(trackIds.filter { $0 != "missing" }.count)
    }

    override func addToQueue(trackIds: [String]) async throws -> UInt32 {
        tracksAdded(trackIds)
    }

    override func addNext(trackIds: [String]) async throws -> UInt32 {
        tracksAdded(trackIds)
    }

    override func insertInQueue(trackIds: [String], index: UInt32) async throws
        -> UInt32
    {
        tracksAdded(trackIds)
    }

    override func subscribePlaybackTimeline() -> PlaybackTimelineSubscription {
        timeline
    }

    override func feedTrackBuffered() -> TrackBufferedStream {
        NoopTrackBufferedStream()
    }

    override func subscribeCastPickerListsNothing()
        -> CastPickerListsNothingSubscription
    {
        NoCastPickerListsNothing()
    }

    override func subscribeCastReceivers() -> CastReceiversSubscription {
        NoCastReceivers()
    }

    override func subscribeQueueStatus() -> QueueStatusSubscription {
        queueStatus
    }

    override func subscribeUpNext() -> UpNextSubscription {
        upNext
    }

    override func subscribePreview() -> PreviewSubscription {
        preview
    }

    override func subscribeMediaControl() -> MediaControlSubscription {
        mediaControl
    }
}
