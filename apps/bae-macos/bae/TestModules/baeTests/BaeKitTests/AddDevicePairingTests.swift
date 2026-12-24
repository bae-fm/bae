import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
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

    /// The calls of a pairing that starts as `adding` and records each
    /// pairing it ends in `ended`.
    private static func sync(ended: CallLog<String> = CallLog()) -> Sync {
        let adding = adding
        return Sync(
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
        #expect(pairing.face(in: store) == .code)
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

        try await Wait.until { handle.statuses != nil }
        // It follows the pairing its code came with.
        #expect(handle.pairing == Self.adding.id)
        let statuses = try #require(handle.statuses)
        statuses.deliver(.waiting(request: nil))
        try await Wait.until { store.addDeviceStatus?.face == .code }

        statuses.deliver(.ended(end: .added(name: "New Phone")))
        try await Wait.until {
            pairing.face(in: store) == .added(name: "New Phone")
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

        try await Wait.until { handle.statuses != nil }
        let statuses = try #require(handle.statuses)
        statuses.deliver(.waiting(request: nil))
        try await Wait.until { store.addDeviceStatus?.face == .code }

        pairing.close()
        try await Wait.until { !ended.all.isEmpty }
        #expect(ended.all == [Self.adding.id])
        // What coven reports once it forgets the pairing reaches no view:
        // the read stopped before the end call.
        statuses.deliver(.forgotten)
        try await Wait.until { handle.cancelled }
        #expect(store.addDeviceStatus?.face == .code)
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
        let pairing: AddDevicePairing
        let store: MembershipStore
        let statuses: PairingStatuses
    }

    /// A pairing whose first status the store has taken.
    private static func following() async throws -> Following {
        let pairing = AddDevicePairing()
        let handle = PairingHandle()
        let store = MembershipStore(
            handle: handle,
            unanswered: nil,
            bugReporter: RecordingBugReporter()
        )
        pairing.open(sync: sync(), store: store, counting: nil)
        try await Wait.until { handle.statuses != nil }
        let statuses = try #require(handle.statuses)
        statuses.deliver(.waiting(request: nil))
        try await Wait.until { store.addDeviceStatus != nil }
        return Following(pairing: pairing, store: store, statuses: statuses)
    }

    private static func request() -> BridgeAddDeviceStatus {
        .waiting(
            request: FakeAddDeviceRequest(
                BridgeAddDeviceRequestInfo(
                    deviceName: "Tablet",
                    confirmation: "041 778"
                )
            )
        )
    }

    @Test("a failed read of the status takes the code's place")
    func failedReadTakesTheCodesPlace() async throws {
        let following = try await Self.following()
        let (pairing, store) = (following.pairing, following.store)
        let statuses = following.statuses

        statuses.fail(Self.failure)

        let unreadable = try Self.unreadable()
        try await Wait.until { pairing.face(in: store) == unreadable }
        // The page behind the sheet shows no failure of the pairing.
        #expect(store.error == nil)
        pairing.close()
    }

    @Test(
        "a failed read takes the request's place until the status reads again"
    )
    func failedReadTakesTheRequestsPlace() async throws {
        let following = try await Self.following()
        let (pairing, store) = (following.pairing, following.store)
        let statuses = following.statuses
        let request = Self.request()
        statuses.deliver(request)
        try await Wait.until { pairing.face(in: store).isRequest }

        statuses.fail(Self.failure)
        let unreadable = try Self.unreadable()
        try await Wait.until { pairing.face(in: store) == unreadable }

        statuses.deliver(request)
        try await Wait.until {
            pairing.face(in: store)
                == .request(deviceName: "Tablet", confirmation: "041 778")
        }
        pairing.close()
    }

    @Test("a failed read keeps a step that came after the answer")
    func failedReadKeepsTheAddingStep() async throws {
        let following = try await Self.following()
        let (pairing, store) = (following.pairing, following.store)
        let statuses = following.statuses
        statuses.deliver(.approved(deviceName: "Tablet"))
        try await Wait.until {
            pairing.face(in: store) == .adding(name: "Tablet")
        }

        statuses.fail(Self.failure)
        // The read after the failed one shows the failure was taken.
        statuses.deliver(.ended(end: .added(name: "Tablet")))
        #expect(pairing.face(in: store) == .adding(name: "Tablet"))
        try await Wait.until {
            pairing.face(in: store) == .added(name: "Tablet")
        }
        #expect(store.error == nil)
        pairing.close()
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
        try await Wait.until { pairing.face(in: store) == unreadable }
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

/// A handle-less `AppHandle` whose settings keep the pairing followed and the
/// subscription they handed out, so a test delivers what the live read would,
/// and says when the subscription ends.
private final class PairingHandle: AppHandle, @unchecked Sendable {
    private let pairingSettings: PairingSettings
    var pairing: String? { pairingSettings.followed.value?.pairing }
    var statuses: PairingStatuses? { pairingSettings.followed.value?.statuses }
    var cancelled: Bool { statuses?.cancelled ?? false }

    /// With `followFailure`, the read of a pairing's status does not start.
    init(followFailure: BridgeError? = nil) {
        pairingSettings = PairingSettings(followFailure: followFailure)
        super.init(noHandle: AppHandle.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake handle has no core object")
    }

    override func settings() -> BridgeSettings { pairingSettings }
}

private final class PairingSettings: BridgeSettings, @unchecked Sendable {
    let followed =
        Recorded<(pairing: String, statuses: PairingStatuses)?>(nil)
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
        let statuses = PairingStatuses()
        followed.change { $0 = (pairing, statuses) }
        return statuses
    }
}

/// The pairing statuses and failed reads a test hands the sheet, one per
/// pull, which says whether it was cancelled.
private final class PairingStatuses: AddDeviceStatusSubscription,
    @unchecked Sendable
{
    private let lock = NSLock()
    private var waiting: [Result<BridgeAddDeviceStatus, any Error>] = []
    private var puller: CheckedContinuation<BridgeAddDeviceStatus, any Error>?
    private let wasCancelled = Recorded(false)

    var cancelled: Bool { wasCancelled.value }

    init() {
        super.init(noHandle: AddDeviceStatusSubscription.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake subscription has no core object")
    }

    func deliver(_ status: BridgeAddDeviceStatus) {
        answer(.success(status))
    }

    func fail(_ error: BridgeError) { answer(.failure(error)) }

    private func answer(_ result: Result<BridgeAddDeviceStatus, any Error>) {
        let puller = lock.withLock {
            let puller = self.puller
            self.puller = nil
            if puller == nil { waiting.append(result) }
            return puller
        }
        puller?.resume(with: result)
    }

    override func next() async throws -> BridgeAddDeviceStatus {
        try await withCheckedThrowingContinuation { continuation in
            let ready: Result<BridgeAddDeviceStatus, any Error>? = lock.withLock
            {
                if waiting.isEmpty {
                    puller = continuation
                    return nil
                }
                return waiting.removeFirst()
            }
            if let ready {
                continuation.resume(with: ready)
            }
        }
    }

    override func cancel() async throws {
        let puller = lock.withLock {
            let puller = self.puller
            self.puller = nil
            return puller
        }
        wasCancelled.change { $0 = true }
        puller?.resume(throwing: BridgeError.Cancelled)
    }
}
