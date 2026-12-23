import BaeKit
import BaeKitConcurrency
import BaeKitStore
import Foundation
import Observation
import os.log

private let logger = Logger.bae("AddDevicePairing")

/// Adding another of the person's devices, from Add device to its close:
/// the pairing it starts, and the decision on a new device's request. On
/// the iPhone the screen that offers Add device owns it, so the pairing
/// continues while its request shows as an alert in place of the sheet.
/// Closing it, however it closes, ends the pairing.
@MainActor
@Observable
public final class AddDevicePairing {
    /// Where Add device stands.
    public enum Phase {
        /// The person has not opened Add device, or closed it.
        case closed
        /// bae makes the pairing's code.
        case starting
        /// The pairing started, and its sheet or its request's alert shows.
        case started(BridgeAddDevice)
        /// The pairing could not start, for this reason.
        case failed(DisplayError)
    }

    /// Where the person's answer to a new device's request stands.
    private enum Decision {
        /// No answer runs, and the last one went through or none was given.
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

    public private(set) var phase = Phase.closed
    /// Beside the phase, so a view that reads the phase does not run again
    /// as an answer starts or ends. `isDeciding` and `decisionError` are what
    /// views observe, and `move(to:)` tells each only when it changes.
    @ObservationIgnored
    private var decision = Decision.idle

    private let pairing = CancellableTaskSlot()

    public init() {}

    /// Whether the person has Add device open: its sheet, or its request's
    /// alert.
    public var isOpen: Bool {
        if case .closed = phase { return false }
        return true
    }

    /// Whether a decision on the request runs; the Mac turns Add and
    /// Decline off while one does.
    public var isDeciding: Bool {
        access(keyPath: \.isDeciding)
        return decision.isRunning
    }

    /// Why the last decision on a request failed, until the next one.
    public var decisionError: DisplayError? {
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

    /// Start a pairing and follow it in `store` until the person closes Add
    /// device, then end it. The start counts in `commandCount` from now, and
    /// the end from the close.
    public func open(
        sync: Sync,
        store: MembershipStore,
        counting commandCount: UnansweredCount?
    ) {
        cancelDecision()
        phase = .starting
        pairing.replace(task: {
            UnansweredCommand.task(counting: commandCount) {
                try await sync.addDevice.start()
            } then: { [self] started in
                let adding: BridgeAddDevice
                do {
                    adding = try started.get()
                }
                catch is CancellationError {
                    logger.debug("Add device closed before its code was made")
                    return
                }
                catch {
                    logger.error(
                        "Failed to start the pairing: \(String(reflecting: error))"
                    )
                    // A failure with no line is a cancellation from core: the
                    // sheet keeps its spinner until it closes. A closed Add device
                    // shows nothing more.
                    guard !Task.isCancelled, let shown = DisplayError(error)
                    else {
                        return
                    }
                    phase = .failed(shown)
                    return
                }
                // Add device closed while core made the code: the pairing core
                // started ends here, since nothing follows it.
                guard !Task.isCancelled else {
                    logger.debug("Add device closed as its code was made")
                    await UnansweredCommand.run(counting: commandCount) {
                        await store.end(
                            addDevice: adding.id,
                            with: sync.addDevice.end
                        )
                    }
                    return
                }
                phase = .started(adding)
                await store.followAddDevice(
                    adding.id,
                    endingWith: sync.addDevice.end,
                    counting: commandCount
                )
            }
        })
    }

    /// Close Add device, which ends the pairing once its following stops. A
    /// closed one stays as it is: Done closes Add device, and so does its sheet
    /// as it goes away.
    public func close() {
        guard isOpen else { return }
        pairing.cancel()
        cancelDecision()
        phase = .closed
    }

    /// Cancel the decision that runs, if one does, and forget how the last
    /// one ended.
    private func cancelDecision() {
        if case .running(let deciding) = decision { deciding.cancel() }
        move(to: .idle)
    }

    /// The sheet went away: close Add device, unless the sheet went to make
    /// way for a request's alert.
    public func sheetDismissed(in store: MembershipStore) {
        if !face(in: store).isRequest { close() }
    }

    /// Add or decline the request whose status `store` follows, with
    /// `decide`, counting the call in `commandCount`. A request the status no
    /// longer shows has gone, and a request with a decision running has one,
    /// so neither takes another.
    public func decide(
        in store: MembershipStore,
        with decide:
            @escaping @Sendable (BridgeAddDeviceRequest) async throws -> Void,
        counting commandCount: UnansweredCount?
    ) {
        guard case .started = phase else {
            logger.warning("No pairing to decide on a request of")
            return
        }
        if isDeciding {
            logger.debug("A decision on the request already runs")
            return
        }
        guard case .waiting(let request?) = store.addDeviceStatus else {
            let status = String(describing: store.addDeviceStatus)
            logger.warning(
                "No request to decide on; the pairing's status is \(status)"
            )
            return
        }
        let task = UnansweredCommand.task(counting: commandCount) { [self] in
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
            // Closing Add device cancels the decision, which then leaves the
            // closed pairing as it is.
            guard !Task.isCancelled else {
                logger.debug("Add device closed while deciding on the request")
                return
            }
            move(to: outcome)
        }
        move(to: .running(task))
    }

    /// What Add device shows of the pairing whose status `store` follows:
    /// its code until the pairing has started and reports.
    public func face(in store: MembershipStore) -> AddDeviceFace {
        guard case .started = phase else { return .code }
        return store.addDeviceFace
    }
}

extension AddDeviceFace {
    /// Whether a new device's request waits for the person's decision.
    public var isRequest: Bool {
        if case .request = self { return true }
        return false
    }
}
