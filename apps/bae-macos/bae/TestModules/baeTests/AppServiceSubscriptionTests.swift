import BaeKit
import BaeKitServices
import Combine
import FakeCore
import MediaPlayer
import ScratchDefaults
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
            unanswered: nil,
            show: { _ in },
            confirmAdded: { store.publishQueueItemsAdded($0) }
        )

        // Two adds of the same number of tracks each show their own badge.
        queue.addToQueue(["a", "b", "c"])
        queue.insertInQueue(["a", "b", "c"], 1)
        try await Wait.until {
            handOnAnswers(of: handle)
            return addedCounts.all == [3, 3]
        }

        queue.addNext(["missing"])
        queue.addNext(["a"])
        try await Wait.until {
            handOnAnswers(of: handle)
            return addedCounts.all == [3, 3, 1]
        }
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
            cloudHome: .recorded(location: .fakeS3),
            undoneSetup: nil
        )
        handle.deliverSyncStatus(synced)
        try await Wait.until { store.shown?.statusKey == "core.sync.synced" }

        handle.failSyncStatusRead(
            .Diagnostic(category: .database, detail: "the read failed")
        )
        try await Wait.until { store.unreadable }

        handle.deliverSyncStatus(synced)
        try await Wait.until { store.shown?.statusKey == "core.sync.synced" }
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
                wait: nil,
                paused: false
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
            unanswered: nil,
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
            unanswered: nil,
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
            unanswered: nil,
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
            unanswered: nil,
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
        "retry reads the open person, the waiting request, the invite and the admin changes again"
    )
    func retryReadsWhatThePagesShow() throws {
        let handle = FakeAppHandle()
        let store = MembershipStore(
            handle: handle,
            unanswered: nil,
            bugReporter: RecordingBugReporter()
        )
        store.start()
        store.show()
        store.showPerson("member-1")
        store.showWaitingRequest(closed: ["12"])
        ShownInviteCode().open("11", in: store)
        store.showAdminChanges(at: .library)
        store.showAdminChanges(at: .member(member: "member-1"))

        store.retry()

        let settings = handle.fakeSettings
        #expect(settings.memberReads.map(\.id) == ["member-1", "member-1"])
        #expect(
            settings.waitingRequestReads.map(\.closed) == [["12"], ["12"]]
        )
        #expect(settings.inviteReads.map(\.inviteId) == ["11", "11"])
        #expect(
            settings.subscribed.filter { $0.hasPrefix("adminChanges") }.count
                == 4
        )
    }

    @Test("a failed read shows until that read answers again")
    func failedReadShowsUntilItAnswers() async throws {
        let handle = FakeAppHandle()
        let store = MembershipStore(
            handle: handle,
            unanswered: nil,
            bugReporter: RecordingBugReporter()
        )
        store.start()
        store.show()
        ShownInviteCode().open("11", in: store)
        let read = try #require(handle.fakeSettings.inviteReads.last?.read)
        read.values.fail(
            BridgeError.Diagnostic(category: .internal, detail: "no invite")
        )
        try await Wait.until { store.error != nil }

        // Another read's answer leaves the invite's failure.
        handle.fakeSettings.deliverInvites([invite(id: "11")])
        try await Wait.until { !store.inviteEntries.isEmpty }
        #expect(store.error != nil)

        read.values.deliver(invite(id: "11"))
        try await Wait.until { store.error == nil }
    }

    @Test(
        "the waiting join request leaves out the closed invites and stays until the next read answers"
    )
    func waitingRequestFollowsTheClosedInvites() async throws {
        let handle = FakeAppHandle()
        let store = MembershipStore(
            handle: handle,
            unanswered: nil,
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
}

extension InvitesSubscriptionTests {
    @Test(
        "an invite's sheet reads its invite by id, and shows no invite once the invite ends"
    )
    func shownInviteFollowsItsRead() async throws {
        let handle = FakeAppHandle()
        let store = MembershipStore(
            handle: handle,
            unanswered: nil,
            bugReporter: RecordingBugReporter()
        )
        store.start()
        store.show()

        let code = ShownInviteCode()
        code.open("11", in: store)
        #expect(handle.fakeSettings.inviteReads.map(\.inviteId) == ["11"])
        handle.fakeSettings.inviteReads.last?.read.values
            .deliver(invite(id: "11"))
        try await Wait.until { code.answer(for: "11")?.value?.id == "11" }

        handle.fakeSettings.inviteReads.last?.read.values.deliver(nil)
        try await Wait.until {
            code.answer(for: "11") != nil
                && code.answer(for: "11")?.value == nil
        }
    }

    @Test(
        "a closed invite's sheet keeps what it showed, and the store shows no failure, until the next one opens"
    )
    func closedInviteKeepsWhatItShowed() async throws {
        let handle = FakeAppHandle()
        let store = MembershipStore(
            handle: handle,
            unanswered: nil,
            bugReporter: RecordingBugReporter()
        )
        store.start()
        store.show()
        let code = ShownInviteCode()
        code.open("11", in: store)
        let read = try #require(handle.fakeSettings.inviteReads.last?.read)
        read.values.deliver(invite(id: "11"))
        try await Wait.until { code.answer(for: "11")?.value?.id == "11" }
        read.values.fail(
            BridgeError.Diagnostic(category: .internal, detail: "no invite")
        )
        try await Wait.until { store.error != nil }

        code.close()
        #expect(code.answer(for: "11")?.value?.id == "11")
        #expect(code.failure != nil)
        #expect(store.error == nil)

        code.open("11", in: store)
        #expect(code.answer(for: "11") == nil)
        #expect(code.failure == nil)
        code.close()
    }

    @Test("a retry that cannot start an invite's read shows why")
    func retryThatCannotStartAnInviteReadShowsWhy() {
        let handle = FakeAppHandle()
        let store = MembershipStore(
            handle: handle,
            unanswered: nil,
            bugReporter: RecordingBugReporter()
        )
        store.start()
        ShownInviteCode().open("11", in: store)
        #expect(store.error == nil)

        handle.fakeSettings.inviteReadError.change {
            $0 = BridgeError.Diagnostic(
                category: .internal,
                detail: "no invite"
            )
        }
        store.retry()

        #expect(store.error != nil)
    }

    @Test("closing one view's invite code leaves another's read and sync")
    func closingOneCodeLeavesTheOthers() async throws {
        let handle = FakeAppHandle()
        let store = MembershipStore(
            handle: handle,
            unanswered: nil,
            bugReporter: RecordingBugReporter()
        )
        let (menu, page) = (ShownInviteCode(), ShownInviteCode())
        var syncEnds: Int {
            handle.line.calls.all
                .filter {
                    $0 == RecordedCall("BridgeInviteScreenHold.release")
                }
                .count
        }
        menu.open("11", in: store)
        page.open("11", in: store)
        let pageRead = try #require(
            handle.fakeSettings.inviteReads.last?.read
        )

        menu.close()
        #expect(syncEnds == 1)
        pageRead.values.deliver(invite(id: "11"))
        try await Wait.until { page.answer(for: "11")?.value?.id == "11" }

        page.close()
        #expect(syncEnds == 2)
    }

    /// Whether the fake's read `read` is open. Reading the line's counts has
    /// a wait check again as a read opens or ends.
    private func reads(_ read: RecordedCall, of handle: FakeAppHandle)
        -> Bool
    {
        _ = handle.line.isSettled
        return handle.line.openReads.contains { $0.subscription == read }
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

extension InvitesSubscriptionTests {
    @Test(
        "a covered page stops its reads of invites and admin changes, and keeps what they read"
    )
    func aCoveredPageStopsItsReadsAndKeepsWhatTheyRead() async throws {
        let handle = FakeAppHandle()
        let store = MembershipStore(
            handle: handle,
            unanswered: nil,
            bugReporter: RecordingBugReporter()
        )
        let adminChanges = RecordedCall("AdminChangesSubscription", "members")
        store.show()
        store.showAdminChanges(at: .members)
        handle.fakeSettings.deliverInvites([invite(id: "11")])
        handle.fakeSettings.deliverAdminChanges(
            BridgeAdminChanges(changes: [], any: false)
        )
        try await Wait.until {
            store.inviteEntries.map(\.rowId) == ["11"]
                && store.adminChanges(at: .members) != nil
        }
        #expect(reads(adminChanges, of: handle))

        store.cover()

        try await Wait.until {
            handle.fakeSettings.invitesCancels == 1
                && !reads(adminChanges, of: handle)
        }
        #expect(store.inviteEntries.map(\.rowId) == ["11"])
        #expect(store.adminChanges(at: .members) != nil)
    }

    @Test("a pairing that cannot be ended is reported as a bug")
    func aPairingThatCannotBeEndedIsReported() async throws {
        let handle = FakeAppHandle()
        let reporter = RecordingBugReporter()
        let store = MembershipStore(
            handle: handle,
            unanswered: nil,
            bugReporter: reporter
        )
        let read = RecordedCall("AddDeviceStatusSubscription", "1")
        let following = Task {
            await store.followAddDevice(
                "1",
                endingWith: { _ in
                    throw BridgeError.Diagnostic(
                        category: .internal,
                        detail: "The pairing stays"
                    )
                },
                counting: nil,
                onStatus: { _ in },
                onReadFailure: { _ in }
            )
        }
        try await Wait.until { reads(read, of: handle) }

        following.cancel()

        try await Wait.until {
            reporter.operations == ["MembershipStore.endAddDevice"]
        }
        await following.value
        try await Wait.until { !reads(read, of: handle) }
    }

    @Test("a person's page reads its person, and drops the value as it closes")
    func aPersonPageReadsItsPerson() async throws {
        let handle = FakeAppHandle()
        let store = MembershipStore(
            handle: handle,
            unanswered: nil,
            bugReporter: RecordingBugReporter()
        )
        handle.fakeSettings.owePeople(
            .fakeAlone(
                BridgeMemberRef(
                    member: "member-1",
                    name: "Dan",
                    initials: "D",
                    avatarVersion: nil
                )
            )
        )

        store.showPerson("member-1")
        try await Wait.until {
            handOnAnswers(of: handle)
            return store.person.shown?.value?.membership.id == "member-1"
        }

        store.hidePerson()
        #expect(store.person.shown == nil)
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
            unanswered: nil,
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

    @Test(
        "the library's name stays after a later read of it fails, beside the failure"
    )
    func libraryNameIsKeptAfterAFailedRead() async throws {
        let handle = FakeAppHandle()
        let failures = CallLog<String>()
        let store = LibraryNameStore(
            handle: handle,
            unanswered: nil,
            showError: { failures.record(String(reflecting: $0)) }
        )
        let following = Task { await store.follow() }
        try await Wait.until { handle.line.owed == 1 }
        handle.line.handOnNext()
        try await Wait.until { store.name == "Fake Library" }

        handle.fakeSettings.failLibraryName(
            BridgeError.Diagnostic(
                category: .database,
                detail: "The name could not be read"
            )
        )
        try await Wait.until { handle.line.owed == 1 }
        handle.line.handOnNext()
        try await Wait.until { !failures.all.isEmpty }

        #expect(store.name == "Fake Library")
        #expect(failures.all.count == 1)
        #expect(failures.all[0].contains("The name could not be read"))
        following.cancel()
        await following.value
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

@MainActor
@Suite("AppService preview", .serialized)
struct AppServicePreviewTests {
    @Test(
        "a paused preview leaves the playing track and the queue as they were"
    )
    func pauseAndScrubAPreviewOverTheLiveQueue() async throws {
        let handle = FakeAppHandle()
        let appService = makeAppService(handle: handle)
        appService.startCommonSubscriptions()
        let playing = BridgePlaybackValueState.playing(
            track: FakePlaybackState.track("First Track")
        )
        let queued = [
            FakePlaybackState.entry("Second Track"),
            FakePlaybackState.entry("Third Track"),
        ]
        let target = BridgePreviewTarget(
            path: Data("/preview.wav".utf8),
            name: "preview.wav",
            startSample: 96_000,
            endSample: 192_000
        )
        let paused = BridgePreviewState.paused(
            target: target,
            durationMs: 2_000
        )
        handle.deliverPlayback(playbackValues(state: playing))
        handle.deliverUpNext(queued)
        handle.deliverPreview(.playing(target: target, durationMs: 2_000))
        try await Wait.until {
            appService.stateForTesting.nowPlaying == playing
                && appService.stateForTesting.manualQueue == queued
                && appService.previewStateForTesting != .idle
        }

        let preview = PreviewAudio(handle: handle)
        preview.previewSetPaused(true)
        preview.previewSeekByRatio(0.5)
        handle.deliverPreview(paused)
        try await Wait.until { appService.previewStateForTesting == paused }

        #expect(
            handle.line.calls.all.filter { $0.name.hasPrefix("preview") }
                == [
                    RecordedCall("previewSetPaused", "true"),
                    RecordedCall("previewSeekByRatio", "0.5"),
                ]
        )
        #expect(appService.stateForTesting.nowPlaying == playing)
        #expect(appService.stateForTesting.manualQueue == queued)
    }
}

@MainActor
@Suite("AppService playback reads", .serialized)
struct AppServicePlaybackReadTests {
    @Test("each playback read opens once and ends with the library's session")
    func eachPlaybackReadOpensOnceAndEndsWithItsLibrarySession() async throws {
        let reads = [
            "CastPickerListsNothingSubscription",
            "CastReceiversSubscription",
            "MediaControlSubscription",
            "PlaybackTimelineSubscription",
            "PlaybackValuesSubscription",
            "PreviewSubscription",
            "QueueStatusSubscription",
            "TrackBufferedStream",
            "UpNextSubscription",
        ]
        let handle = FakeAppHandle()
        var appService: bae.AppService? = makeAppService(handle: handle)
        appService?.startCommonSubscriptions()
        var open: [String] {
            handle.line.openReads.map(\.subscription.name)
                .filter(reads.contains)
                .sorted()
        }
        try await Wait.until {
            handOnAnswers(of: handle)
            return handle.line.isSettled
        }
        #expect(
            handle.line.readsMade.all.filter(reads.contains).sorted() == reads
        )
        #expect(open == reads)

        try await appService?.close(showing: nil)
        appService = nil

        try await Wait.until {
            handOnAnswers(of: handle)
            return handle.line.isSettled && open.isEmpty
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

func playbackValues(
    state: BridgePlaybackValueState,
    remote: BridgeRemotePlayback = .local,
    failure: BridgePlaybackErrorReason? = nil
) -> BridgePlaybackValues {
    BridgePlaybackValues(
        state: state,
        volume: 1,
        isMuted: false,
        remote: remote,
        failure: failure
    )
}

// MARK: - Test doubles

/// Hands on each call the fake core owes as the calls arrive: the wait that
/// reads the log of calls runs again on each arrival.
@MainActor
func handOnAnswers(of handle: FakeAppHandle) {
    _ = handle.line.calls.all
    // The counts change as a reader comes to wait for an answer.
    _ = handle.line.owed
    handle.line.handOnEverythingOwed()
}

/// The instant the tests' Now Playing measures elapsed time against, which
/// stands still, so an elapsed time reads what was written.
private let fixedInstant = ContinuousClock.now
/// The wall clock the tests' Now Playing reads core's lines against, which
/// stands still at each line's moment.
private let fixedDate = Date(timeIntervalSince1970: 1_000_000)

@MainActor
func makeAppService(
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
        unanswered: nil,
        defaults: ScratchDefaults()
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
        saving: LibrarySessionSeed.fake.saving,
        recordedStorage: .test()
    )
}
