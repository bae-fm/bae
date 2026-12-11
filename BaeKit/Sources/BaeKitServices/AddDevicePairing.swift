import BaeKit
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
        /// `decision` is where the person's answer to a request stands.
        case started(BridgeAddDevice, decision: Decision)
        /// The pairing could not start, for this reason.
        case failed(DisplayError)
    }

    /// Where the person's answer to a new device's request stands.
    public enum Decision {
        /// No answer runs, and the last one went through or none was given.
        case idle
        /// Add or Decline runs.
        case running(Task<Void, Never>)
        /// The last answer failed, for this reason.
        case failed(DisplayError)
    }

    public private(set) var phase = Phase.closed

    @ObservationIgnored
    private var pairing: Task<Void, Never>?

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
        if case .started(_, .running) = phase { return true }
        return false
    }

    /// Why the last decision on a request failed, until the next one.
    public var decisionError: DisplayError? {
        if case .started(_, .failed(let error)) = phase { return error }
        return nil
    }

    /// Start a pairing and follow it in `store` until the person closes Add
    /// device, then end it.
    public func open(sync: Sync, store: MembershipStore) {
        pairing?.cancel()
        phase = .starting
        pairing = Task {
            let adding: BridgeAddDevice
            do {
                adding = try await sync.addDevice.start()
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
                guard !Task.isCancelled, let shown = DisplayError(error) else {
                    return
                }
                phase = .failed(shown)
                return
            }
            // Add device closed while core made the code: the pairing core
            // started ends here, since nothing follows it.
            guard !Task.isCancelled else {
                logger.debug("Add device closed as its code was made")
                await store.end(addDevice: adding.id, with: sync.addDevice.end)
                return
            }
            phase = .started(adding, decision: .idle)
            await store.followAddDevice(
                adding.id,
                endingWith: sync.addDevice.end
            )
        }
    }

    /// Close Add device, which ends the pairing once its following stops.
    public func close() {
        pairing?.cancel()
        pairing = nil
        if case .started(_, .running(let deciding)) = phase {
            deciding.cancel()
        }
        phase = .closed
    }

    /// The sheet went away: close Add device, unless the sheet went to make
    /// way for a request's alert.
    public func sheetDismissed(in store: MembershipStore) {
        if !face(in: store).isRequest { close() }
    }

    /// Add or decline the request whose status `store` follows, with
    /// `decision`. A request the status no longer shows has gone, and a
    /// request with a decision running has one, so neither takes another.
    public func decide(
        in store: MembershipStore,
        with decision:
            @escaping @Sendable (BridgeAddDeviceRequest) async throws -> Void
    ) {
        guard case .started(let adding, let decided) = phase else {
            logger.warning("No pairing to decide on a request of")
            return
        }
        if case .running = decided {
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
        let task = Task {
            let outcome: Decision
            do {
                try await decision(request)
                outcome = .idle
            }
            catch {
                logger.error(
                    "Deciding on the request failed: \(String(reflecting: error))"
                )
                outcome = DisplayError(error).map { .failed($0) } ?? .idle
            }
            // Closing Add device cancels the decision, which then leaves the
            // closed phase as it is.
            guard !Task.isCancelled else {
                logger.debug("Add device closed while deciding on the request")
                return
            }
            phase = .started(adding, decision: outcome)
        }
        phase = .started(adding, decision: .running(task))
    }

    /// What Add device shows of the pairing whose status `store` follows:
    /// its code until the pairing has started and reports.
    public func face(in store: MembershipStore) -> AddDeviceFace {
        guard case .started = phase else { return .code }
        return store.addDeviceStatus?.face ?? .code
    }
}

extension AddDeviceFace {
    /// Whether a new device's request waits for the person's decision.
    public var isRequest: Bool {
        if case .request = self { return true }
        return false
    }
}
