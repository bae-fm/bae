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
/// added. Closing it stops reading the status, then ends the pairing.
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
    private let pairingSettings = PairingSettings()
    var pairing: String? { pairingSettings.followed.value?.pairing }
    var statuses: PairingStatuses? { pairingSettings.followed.value?.statuses }
    var cancelled: Bool { statuses?.cancelled ?? false }

    init() {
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

    init() {
        super.init(noHandle: BridgeSettings.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake has no core object")
    }

    override func followAddDevice(
        pairing: String
    ) throws -> AddDeviceStatusSubscription {
        let statuses = PairingStatuses()
        followed.change { $0 = (pairing, statuses) }
        return statuses
    }
}

/// The pairing statuses a test hands the sheet, one value per pull, which
/// says whether it was cancelled.
private final class PairingStatuses: AddDeviceStatusSubscription,
    @unchecked Sendable
{
    private let lock = NSLock()
    private var waiting: [BridgeAddDeviceStatus] = []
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
        let puller = lock.withLock {
            let puller = self.puller
            self.puller = nil
            if puller == nil { waiting.append(status) }
            return puller
        }
        puller?.resume(returning: status)
    }

    override func next() async throws -> BridgeAddDeviceStatus {
        try await withCheckedThrowingContinuation { continuation in
            let ready: BridgeAddDeviceStatus? = lock.withLock {
                if waiting.isEmpty {
                    puller = continuation
                    return nil
                }
                return waiting.removeFirst()
            }
            if let status = ready {
                continuation.resume(returning: status)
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
