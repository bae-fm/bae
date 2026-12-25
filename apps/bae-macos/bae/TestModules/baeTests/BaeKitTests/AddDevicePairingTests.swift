import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Observation
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import baeTestSupport

/// Add device's pairing, which the Mac's sheet and the iPhone's show: it
/// starts with a spinner, which gives way to the code once core makes it;
/// then it follows the pairing's status, which says when the new device is
/// added, and says why while that status can't be read. Closing it stops
/// reading the status, then ends the pairing.
@Suite("Add device pairing", .timeLimit(.minutes(1)))
@MainActor
struct AddDevicePairingTests {
    private static let adding = BridgeAddDevice(
        id: "6f1f0ab0-0000-4000-8000-000000000001",
        code: "PAIR 1234 5678",
        qrText: "PAIR-1234-5678"
    )
    /// The pairing of a second window.
    private static let other = BridgeAddDevice(
        id: "6f1f0ab0-0000-4000-8000-000000000002",
        code: "PAIR 8765 4321",
        qrText: "PAIR-8765-4321"
    )

    /// The calls of a pairing that starts as `adding` and records each
    /// pairing it ends in `ended`.
    private static func sync(
        starting adding: BridgeAddDevice = adding,
        ended: CallLog<String> = CallLog()
    ) -> Sync {
        Sync(
            addDevice: AddDeviceCalls(
                start: { adding },
                end: { ended.record($0) }
            )
        )
    }

    @Test("the code replaces the spinner once the pairing starts")
    func codeOnceStarted() async throws {
        let pairing = AddDevicePairing()
        let store = MembershipStore(
            handle: PairingHandle(),
            unanswered: nil,
            bugReporter: RecordingBugReporter()
        )
        pairing.open(sync: Self.sync(), store: store, counting: nil)
        #expect(pairing.isStarting)

        try await Wait.until { pairing.started?.id == Self.adding.id }
        #expect(pairing.face == .code)
        pairing.close()
    }

    @Test("the pairing says so once the person's new device is added")
    func saysWhenTheNewDeviceIsAdded() async throws {
        let pairing = AddDevicePairing()
        let handle = PairingHandle()
        let store = MembershipStore(
            handle: handle,
            unanswered: nil,
            bugReporter: RecordingBugReporter()
        )
        pairing.open(sync: Self.sync(), store: store, counting: nil)

        // It follows the pairing its code came with.
        try await Wait.until { handle.statuses(of: Self.adding.id) != nil }
        let statuses = try #require(handle.statuses(of: Self.adding.id))
        try await handle.handOnFirstStatus()
        try await Wait.until { pairing.status?.face == .code }

        statuses.deliver(.ended(end: .added(name: "New Phone")))
        try await Wait.until {
            pairing.face == .added(name: "New Phone")
        }

        // Closing it ends the subscription.
        pairing.close()
        try await Wait.until { handle.cancelled }
    }

    @Test(
        "closing stops reading the pairing's status before it ends the pairing"
    )
    func closingDeliversNoStatusAfterIt() async throws {
        let pairing = AddDevicePairing()
        let handle = PairingHandle()
        let store = MembershipStore(
            handle: handle,
            unanswered: nil,
            bugReporter: RecordingBugReporter()
        )
        // The pairings it ended.
        let ended = CallLog<String>()
        pairing.open(sync: Self.sync(ended: ended), store: store, counting: nil)

        try await Wait.until { handle.statuses(of: Self.adding.id) != nil }
        let statuses = try #require(handle.statuses(of: Self.adding.id))
        try await handle.handOnFirstStatus()
        try await Wait.until { pairing.status?.face == .code }

        pairing.close()
        try await Wait.until { !ended.all.isEmpty }
        #expect(ended.all == [Self.adding.id])
        // What coven reports once it forgets the pairing reaches no view:
        // the read stopped before the end call.
        statuses.deliver(.forgotten)
        try await Wait.until { handle.cancelled }
        #expect(pairing.status?.face == .code)
    }

    @Test("closing while the code is made ends the pairing and stays closed")
    func closingWhileStartingStaysClosed() async throws {
        let pairing = AddDevicePairing()
        let store = MembershipStore(
            handle: PairingHandle(),
            unanswered: nil,
            bugReporter: RecordingBugReporter()
        )
        let ended = CallLog<String>()
        let adding = Self.adding
        // Core hands back the pairing only once the start is cancelled.
        let (never, _) = AsyncStream.makeStream(of: Void.self)
        let sync = Sync(
            addDevice: AddDeviceCalls(
                start: {
                    for await _ in never {}
                    return adding
                },
                end: { ended.record($0) }
            )
        )
        pairing.open(sync: sync, store: store, counting: nil)
        pairing.close()

        try await Wait.until { ended.all == [adding.id] }
        #expect(!pairing.isOpen)
    }

    @Test("a close while the code is made counts until the pairing is ended")
    func closingWhileStartingCountsUntilTheEndIsMade() async throws {
        let line = OwedAnswers()
        let pairing = AddDevicePairing()
        let store = MembershipStore(
            handle: PairingHandle(),
            unanswered: nil,
            bugReporter: RecordingBugReporter()
        )
        let ended = CallLog<String>()
        let adding = Self.adding
        // Core hands back the pairing only once the start is cancelled.
        let (never, _) = AsyncStream.makeStream(of: Void.self)
        let sync = Sync(
            addDevice: AddDeviceCalls(
                start: {
                    for await _ in never {}
                    return adding
                },
                end: { ended.record($0) }
            )
        )
        pairing.open(sync: sync, store: store, counting: line.unanswered)
        let endedAtNone = CallLog<[String]>()
        Self.record(ended, eachTimeNoneRuns: line.unanswered, in: endedAtNone)
        pairing.close()

        try await Wait.until { !endedAtNone.all.isEmpty }
        // Nothing counts for the first time once the end call is made.
        #expect(endedAtNone.all == [[adding.id]])
    }

    /// Record in `log` what `ended` has each time a change of `count` leaves
    /// no command running, which a wait that reads the count later can miss.
    private static func record(
        _ ended: CallLog<String>,
        eachTimeNoneRuns count: UnansweredCount,
        in log: CallLog<[String]>
    ) {
        withObservationTracking {
            _ = count.commandsRunning
        } onChange: {
            // The count tells of a change on the main thread, once it is made.
            MainActor.assumeIsolated {
                if count.commandsRunning == 0 { log.record(ended.all) }
                record(ended, eachTimeNoneRuns: count, in: log)
            }
        }
    }

    @Test("the start and the end of a pairing count from the press")
    func countsFromThePress() async throws {
        let line = OwedAnswers()
        let pairing = AddDevicePairing()
        let store = MembershipStore(
            handle: PairingHandle(),
            unanswered: nil,
            bugReporter: RecordingBugReporter()
        )
        let ended = CallLog<String>()
        pairing.open(
            sync: Self.sync(ended: ended),
            store: store,
            counting: line.unanswered
        )
        #expect(line.unanswered.commandsRunning == 1)

        // While the sheet follows the pairing, nothing counts.
        try await Wait.until { pairing.started != nil }
        #expect(line.unanswered.commandsRunning == 0)

        pairing.close()
        #expect(line.unanswered.commandsRunning == 1)
        try await Wait.until { line.unanswered.commandsRunning == 0 }
        #expect(ended.all == [Self.adding.id])
    }

    /// A failed read of the pairing's status, and what the sheet shows of it.
    private static let failure = BridgeError.Diagnostic(
        category: .database,
        detail: "The status could not be read"
    )
    private static func unreadable() throws -> AddDeviceFace {
        .unreadable(try #require(DisplayError(failure)))
    }

    /// A pairing that follows its status, with the store that follows it and
    /// what the test answers it with.
    private struct Following {
        let handle: PairingHandle
        let pairing: AddDevicePairing
        let store: MembershipStore
        let statuses: PullQueue<BridgeAddDeviceStatus>
    }

    /// A pairing whose first status the store has taken.
    private static func following() async throws -> Following {
        let handle = PairingHandle()
        let store = MembershipStore(
            handle: handle,
            unanswered: nil,
            bugReporter: RecordingBugReporter()
        )
        return try await following(adding, handle: handle, store: store)
    }

    /// A pairing that starts as `adding` in `store`, whose first status the
    /// store has taken.
    private static func following(
        _ adding: BridgeAddDevice,
        handle: PairingHandle,
        store: MembershipStore
    ) async throws -> Following {
        let pairing = AddDevicePairing()
        pairing.open(
            sync: sync(starting: adding),
            store: store,
            counting: nil
        )
        try await Wait.until { handle.statuses(of: adding.id) != nil }
        let statuses = try #require(handle.statuses(of: adding.id))
        try await handle.handOnFirstStatus()
        try await Wait.until { pairing.status != nil }
        return Following(
            handle: handle,
            pairing: pairing,
            store: store,
            statuses: statuses
        )
    }

    private static let tablet = BridgeAddDeviceRequestInfo(
        deviceName: "Tablet",
        confirmation: "041 778"
    )
    private static let laptop = BridgeAddDeviceRequestInfo(
        deviceName: "Laptop",
        confirmation: "302 915"
    )

    private static func request(
        _ info: BridgeAddDeviceRequestInfo = tablet
    ) -> BridgeAddDeviceStatus {
        .waiting(request: FakeAddDeviceRequest(info))
    }

    /// Two pairings that one store follows, as each of the Mac's windows has.
    private static func followingTwo() async throws -> (Following, Following) {
        let first = try await following()
        let second = try await following(
            other,
            handle: first.handle,
            store: first.store
        )
        return (first, second)
    }
}

extension AddDevicePairingTests {
    @Test("a failed read of the status takes the code's place")
    func failedReadTakesTheCodesPlace() async throws {
        let following = try await Self.following()
        let (pairing, store) = (following.pairing, following.store)
        let statuses = following.statuses

        statuses.fail(Self.failure)

        let unreadable = try Self.unreadable()
        try await Wait.until { pairing.face == unreadable }
        // The page behind the sheet shows no failure of the pairing.
        #expect(store.error == nil)
        pairing.close()
    }

    @Test("a closed Add device keeps what its sheet showed as it goes away")
    func closedKeepsWhatItShowed() async throws {
        let following = try await Self.following()
        let pairing = following.pairing
        following.statuses.fail(Self.failure)
        let unreadable = try Self.unreadable()
        try await Wait.until { pairing.face == unreadable }

        pairing.close()

        #expect(!pairing.isOpen)
        #expect(pairing.face == unreadable)
        try await Wait.until { following.handle.cancelled }
        #expect(pairing.face == unreadable)
    }

    @Test(
        "a failed read takes the request's place until the status reads again"
    )
    func failedReadTakesTheRequestsPlace() async throws {
        let following = try await Self.following()
        let pairing = following.pairing
        let statuses = following.statuses
        let request = Self.request()
        statuses.deliver(request)
        try await Wait.until { pairing.face.isRequest }

        statuses.fail(Self.failure)
        let unreadable = try Self.unreadable()
        try await Wait.until { pairing.face == unreadable }

        statuses.deliver(request)
        try await Wait.until {
            pairing.face
                == .request(deviceName: "Tablet", confirmation: "041 778")
        }
        pairing.close()
    }

    @Test(
        "a failed read takes the adding step's place until the status reads again"
    )
    func failedReadTakesTheAddingStepsPlace() async throws {
        let following = try await Self.following()
        let pairing = following.pairing
        let statuses = following.statuses
        statuses.deliver(.approved(deviceName: "Tablet"))
        try await Wait.until {
            pairing.face == .adding(name: "Tablet")
        }

        statuses.fail(Self.failure)
        let unreadable = try Self.unreadable()
        try await Wait.until { pairing.face == unreadable }

        statuses.deliver(.ended(end: .added(name: "Tablet")))
        try await Wait.until {
            pairing.face == .added(name: "Tablet")
        }

        // The last step stays through a failed read.
        statuses.fail(Self.failure)
        try await following.handle.readerTookEachAnswer()
        #expect(pairing.face == .added(name: "Tablet"))
        pairing.close()
    }

    @Test("a request to one pairing leaves another's code showing")
    func requestShowsInItsOwnPairing() async throws {
        let (first, second) = try await Self.followingTwo()

        first.statuses.deliver(Self.request())
        try await Wait.until {
            first.pairing.face.isRequest
        }

        #expect(second.pairing.face == .code)
        first.pairing.close()
        second.pairing.close()
    }

    @Test("Add answers the request of its own pairing")
    func addAnswersItsOwnRequest() async throws {
        let (first, second) = try await Self.followingTwo()
        first.statuses.deliver(Self.request(Self.tablet))
        try await Wait.until {
            first.pairing.face.isRequest
        }
        second.statuses.deliver(Self.request(Self.laptop))
        try await Wait.until {
            second.pairing.face
                == .request(deviceName: "Laptop", confirmation: "302 915")
        }

        let approved = CallLog<BridgeAddDeviceRequestInfo>()
        first.pairing.decide(
            with: { approved.record($0.info()) },
            counting: nil
        )

        try await Wait.until { !approved.all.isEmpty }
        #expect(approved.all == [Self.tablet])
        first.pairing.close()
        second.pairing.close()
    }

    @Test("a read of the status that can't start shows why")
    func readThatCannotStartShowsWhy() async throws {
        let pairing = AddDevicePairing()
        let store = MembershipStore(
            handle: PairingHandle(followFailure: Self.failure),
            unanswered: nil,
            bugReporter: RecordingBugReporter()
        )
        pairing.open(sync: Self.sync(), store: store, counting: nil)

        let unreadable = try Self.unreadable()
        try await Wait.until { pairing.face == unreadable }
        #expect(store.error == nil)
        pairing.close()
    }

    @Test("a declined pairing closes Add device; the others say what happened")
    func faceOfAnEndWithoutDevice() {
        #expect(BridgeAddDeviceStatus.ended(end: .declined).face == .declined)
        #expect(BridgeAddDeviceStatus.ended(end: .expired).face == .expired)
        #expect(BridgeAddDeviceStatus.ended(end: .refused).face == .refused)
        #expect(BridgeAddDeviceStatus.forgotten.face == .forgotten)
        #expect(
            BridgeAddDeviceStatus.approved(deviceName: "Tablet").face
                == .adding(name: "Tablet")
        )
    }
}

extension AddDevicePairing {
    /// Whether bae makes the pairing's code.
    fileprivate var isStarting: Bool {
        if case .starting = phase { return true }
        return false
    }

    /// The pairing once it started.
    fileprivate var started: BridgeAddDevice? {
        if case .started(let adding) = phase { return adding }
        return nil
    }
}

/// A handle-less `AppHandle` whose settings keep the fake read they handed out
/// for each pairing followed, so a test delivers what the live read would, and
/// says when the reads end.
private final class PairingHandle: AppHandle, @unchecked Sendable {
    private let pairingSettings: PairingSettings
    func statuses(of pairing: String) -> PullQueue<BridgeAddDeviceStatus>? {
        pairingSettings.followed.value[pairing]?.values
    }
    /// Whether each read of a pairing's status, once made, has ended. The
    /// count of waiting readers is what a wait observes.
    var cancelled: Bool {
        !pairingSettings.followed.value.isEmpty
            && pairingSettings.line.readersWaiting == 0
            && pairingSettings.line.openReads.isEmpty
    }

    /// With `followFailure`, the read of a pairing's status does not start.
    init(followFailure: BridgeError? = nil) {
        pairingSettings = PairingSettings(followFailure: followFailure)
        super.init(noHandle: AppHandle.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake handle has no core object")
    }

    override func settings() -> BridgeSettings { pairingSettings }

    /// Hand the reader the fake read's first answer, that no device has asked
    /// yet, once it waits for it.
    @MainActor
    func handOnFirstStatus() async throws {
        let line = pairingSettings.line
        try await Wait.until { line.owed == 1 }
        line.handOnNext()
    }

    /// Return once the reader has taken each answer handed to it and pulls
    /// again.
    @MainActor
    func readerTookEachAnswer() async throws {
        let line = pairingSettings.line
        try await Wait.until { line.isSettled }
    }
}

private final class PairingSettings: BridgeSettings, @unchecked Sendable {
    let line = OwedAnswers()
    let followed = Recorded<[String: FakeAddDeviceStatus]>([:])
    private let followFailure: BridgeError?

    init(followFailure: BridgeError?) {
        self.followFailure = followFailure
        super.init(noHandle: BridgeSettings.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake has no core object")
    }

    override func followAddDevice(
        pairing: String
    ) throws -> AddDeviceStatusSubscription {
        if let followFailure { throw followFailure }
        let read = FakeAddDeviceStatus(line: line, pairing: pairing)
        followed.change { $0[pairing] = read }
        return read
    }
}
