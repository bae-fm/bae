import BaeKit
import BaeKitConcurrency
import BaeKitStore
import Foundation
import Observation
import os.log

private let logger = Logger.bae("AddDevicePairing")

/// A pairing that core started, with its status and the person's answer to
/// a new device's request. A view that reads `AddDevicePairing.phase` does
/// not run again as these change.
@MainActor
@Observable
public final class StartedPairing {
    /// Where the person's answer to the request stands.
    private enum Decision {
        /// No answer runs, and the last one went through or none was
        /// given.
        case idle
        /// Add or Decline runs; closing Add device cancels its task.
        case running(Task<Void, Never>)
        /// The last answer failed, for this reason.
        case failed(DisplayError)

        var isRunning: Bool {
            if case .running = self { return true }
            return false
        }

        var error: DisplayError? {
            if case .failed(let error) = self { return error }
            return nil
        }
    }

    /// What the reads of the pairing's status have given.
    private struct Reading {
        /// Where the pairing is, nil until it reports.
        var status: BridgeAddDeviceStatus?
        /// Why the last read of that status failed, nil when it answered.
        var failure: DisplayError?

        var face: AddDeviceFace {
            AddDeviceFace(status: status, readFailure: failure)
        }
    }

    /// The pairing's id and its code, as core made them.
    public let adding: BridgeAddDevice
    /// `face` is what views observe, and `read(_:)` tells them only when
    /// it changes.
    @ObservationIgnored
    private var reading = Reading()
    /// `isDeciding` and `decisionError` are what views observe, and
    /// `move(to:)` tells each only when it changes.
    @ObservationIgnored
    private var decision = Decision.idle

    public init(_ adding: BridgeAddDevice) {
        self.adding = adding
    }

    /// Where the pairing is, nil until it reports. Reading it observes
    /// nothing: a view reads `face`, so it runs again only when what it
    /// shows changes.
    public var status: BridgeAddDeviceStatus? { reading.status }

    /// What Add device shows of the status and of a failed read of it.
    var face: AddDeviceFace {
        access(keyPath: \.face)
        return reading.face
    }

    /// Whether a decision on the request runs.
    var isDeciding: Bool {
        access(keyPath: \.isDeciding)
        return decision.isRunning
    }

    /// Why the last decision on a request failed, until the next one.
    var decisionError: DisplayError? {
        access(keyPath: \.decisionError)
        return decision.error
    }

    private func move(to next: Decision) {
        let changesDeciding = next.isRunning != decision.isRunning
        let changesError = next.error != decision.error
        if changesDeciding {
            _$observationRegistrar.willSet(self, keyPath: \.isDeciding)
        }
        if changesError {
            _$observationRegistrar.willSet(self, keyPath: \.decisionError)
        }
        decision = next
        if changesDeciding {
            _$observationRegistrar.didSet(self, keyPath: \.isDeciding)
        }
        if changesError {
            _$observationRegistrar.didSet(self, keyPath: \.decisionError)
        }
    }

    fileprivate func report(_ status: BridgeAddDeviceStatus) {
        read {
            $0.status = status
            $0.failure = nil
        }
    }

    fileprivate func reportReadFailure(_ failure: DisplayError) {
        read { $0.failure = failure }
    }

    private func read(_ change: (inout Reading) -> Void) {
        var next = reading
        change(&next)
        if next.face == reading.face {
            reading = next
        }
        else {
            withMutation(keyPath: \.face) { reading = next }
        }
    }

    /// Cancel the decision that runs, if one does.
    fileprivate func cancelDecision() {
        if case .running(let deciding) = decision { deciding.cancel() }
    }

    /// Add or decline the request that the status shows, unless it shows
    /// none or a decision already runs.
    fileprivate func decide(
        with decide:
            @escaping @Sendable (BridgeAddDeviceRequest) async throws ->
            Void,
        counting commandCount: UnansweredCount?
    ) {
        if isDeciding {
            logger.debug("A decision on the request already runs")
            return
        }
        guard case .waiting(let request?) = status else {
            let described = String(describing: status)
            logger.warning(
                "No request to decide on; the pairing's status is \(described)"
            )
            return
        }
        let task = UnansweredCommand.task(counting: commandCount) {
            [self] in
            var outcome = Decision.idle
            do {
                try await decide(request)
            }
            catch {
                logger.error(
                    "Deciding on the request failed: \(String(reflecting: error))"
                )
                outcome = DisplayError(error).map { .failed($0) } ?? .idle
            }
            // Closing Add device cancels the decision, which then leaves
            // the closed pairing as it is.
            guard !Task.isCancelled else {
                logger.debug(
                    "Add device closed while deciding on the request"
                )
                return
            }
            move(to: outcome)
        }
        move(to: .running(task))
    }
}

/// Adding another of the person's devices, from Add device to its close:
/// the pairing it starts, and the decision on a new device's request. The
/// view that offers Add device has one of its own, on the iPhone so that the
/// pairing continues while its request shows as an alert in place of the
/// sheet.
/// Closing it, however it closes, ends the pairing, and what it showed
/// stays until the next open, so its sheet keeps it as it slides away.
@MainActor
@Observable
public final class AddDevicePairing {
    /// Where the pairing stands.
    public enum Phase {
        /// bae makes the pairing's code.
        case starting
        /// The pairing started, and its sheet or its request's alert shows.
        case started(StartedPairing)
        /// The pairing could not start, for this reason.
        case failed(DisplayError)
    }

    /// Whether the person has Add device open: its sheet, or its request's
    /// alert.
    public private(set) var isOpen = false
    public private(set) var phase = Phase.starting

    private let pairing = CancellableTaskSlot()

    public init() {}

    /// The pairing, once core has started it.
    public var started: StartedPairing? {
        if case .started(let started) = phase { return started }
        return nil
    }

    /// Whether a decision on the request runs; the Mac turns Add and
    /// Decline off while one does.
    public var isDeciding: Bool {
        started?.isDeciding ?? false
    }

    /// Why the last decision on a request failed, until the next one.
    public var decisionError: DisplayError? {
        started?.decisionError
    }

    /// What Add device shows of the pairing: its code until the pairing has
    /// started and reports.
    public var face: AddDeviceFace {
        started?.face ?? .code
    }

    /// Start a pairing and follow it in `store` until the person closes Add
    /// device, then end it. The start counts in `commandCount` from now, and
    /// the end from the close.
    public func open(
        sync: Sync,
        store: MembershipStore,
        counting commandCount: UnansweredCount?
    ) {
        started?.cancelDecision()
        isOpen = true
        phase = .starting
        // The start's command, which also ends a pairing that nothing will
        // follow. The pairing's task keeps it until it follows or returns, so
        // a close during the start counts from its press until the end call
        // ends.
        var starting: UnansweredCommand? = .pressed(counting: commandCount)
        pairing.replace { [self] in
            let answer = await starting?
                .run {
                    await made(by: sync.addDevice.start)
                }
            // The start made no pairing.
            guard let adding = answer else { return }
            // Add device closed while core made the code: the pairing core
            // started ends here, since nothing follows it.
            guard !Task.isCancelled else {
                logger.debug("Add device closed as its code was made")
                await starting?
                    .run {
                        await store.end(
                            addDevice: adding.id,
                            with: sync.addDevice.end
                        )
                    }
                return
            }
            let followed = StartedPairing(adding)
            phase = .started(followed)
            // While the sheet follows the pairing, nothing counts.
            starting = nil
            await store.followAddDevice(
                adding.id,
                endingWith: sync.addDevice.end,
                counting: commandCount,
                onStatus: { followed.report($0) },
                onReadFailure: { followed.reportReadFailure($0) }
            )
        }
    }

    /// The pairing that `start` makes. A failure makes none, and the sheet
    /// shows it unless Add device closed.
    private func made(
        by start: @Sendable () async throws -> BridgeAddDevice
    ) async -> BridgeAddDevice? {
        do {
            return try await start()
        }
        catch is CancellationError {
            logger.debug("Add device closed before its code was made")
        }
        catch {
            logger.error(
                "Failed to start the pairing: \(String(reflecting: error))"
            )
            // A failure with no line is a cancellation from core: the sheet
            // keeps its spinner until it closes. A closed Add device shows
            // nothing more.
            if !Task.isCancelled, let shown = DisplayError(error) {
                phase = .failed(shown)
            }
        }
        return nil
    }

    /// Close Add device, which ends the pairing once its following stops. A
    /// closed one stays as it is, so each way the sheet or its presenter
    /// goes away may close it.
    public func close() {
        guard isOpen else { return }
        pairing.cancel()
        started?.cancelDecision()
        isOpen = false
    }

    /// The sheet went away: close Add device, unless the sheet went to make
    /// way for a request's alert.
    public func sheetDismissed() {
        if !face.isRequest { close() }
    }

    /// Add or decline the request that the pairing's status shows, with
    /// `decide`, counting the call in `commandCount`. A request the status no
    /// longer shows has gone, and a request with a decision running has one,
    /// so neither takes another.
    public func decide(
        with decide:
            @escaping @Sendable (BridgeAddDeviceRequest) async throws -> Void,
        counting commandCount: UnansweredCount?
    ) {
        guard isOpen, let started else {
            logger.warning("No pairing to decide on a request of")
            return
        }
        started.decide(with: decide, counting: commandCount)
    }
}

/// What Add Device's sheet shows of a pairing's status, as plain values.
public enum AddDeviceFace: Equatable, Sendable {
    /// The code to scan or type: no request has come.
    case code
    /// A new device asks to be added, showing `confirmation`.
    case request(deviceName: String, confirmation: String)
    /// The approved device is on its way in.
    case adding(name: String)
    /// The device is in.
    case added(name: String)
    /// The person declined the request: the sheet closes.
    case declined
    /// The code's time passed with no device added: the sheet says so.
    case expired
    /// coven refused the request, so no device was added: the sheet says so.
    case refused
    /// coven no longer holds the pairing: the sheet says its code has ended,
    /// as for an expired one.
    case forgotten
    /// The pairing's status can't be read, so the sheet can't follow it: it
    /// says why, until a read of the status answers.
    case unreadable(DisplayError)

    /// What the sheet shows for the last `status` a read gave, nil before the
    /// first, and for `readFailure`, why the read since then failed. The
    /// failure takes the place of each step a later status can move on from.
    init(status: BridgeAddDeviceStatus?, readFailure: DisplayError?) {
        let face = status?.face ?? .code
        guard let readFailure else {
            self = face
            return
        }
        switch face {
        case .code, .request, .adding, .unreadable:
            self = .unreadable(readFailure)
        case .added, .declined, .expired, .refused, .forgotten:
            self = face
        }
    }

    /// Whether a new device's request waits for the person's decision.
    public var isRequest: Bool {
        if case .request = self { return true }
        return false
    }
}

extension BridgeAddDeviceStatus {
    /// What the sheet shows for this status.
    public var face: AddDeviceFace {
        switch self {
        case .waiting(let request?):
            let info = request.info()
            return .request(
                deviceName: info.deviceName,
                confirmation: info.confirmation
            )
        case .waiting(nil): return .code
        case .approved(let name): return .adding(name: name)
        case .ended(.added(let name)): return .added(name: name)
        case .ended(.declined): return .declined
        case .ended(.expired): return .expired
        case .ended(.refused): return .refused
        case .forgotten: return .forgotten
        }
    }
}
