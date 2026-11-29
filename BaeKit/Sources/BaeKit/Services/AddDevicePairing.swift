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

    public private(set) var phase = Phase.closed
    /// Why the last decision on a request failed, until the next one.
    public private(set) var decisionError: DisplayError?

    @ObservationIgnored
    private var pairing: Task<Void, Never>?
    private var deciding: Task<Void, Never>?

    public init() {}

    /// Whether the person has Add device open: its sheet, or its request's
    /// alert.
    public var isOpen: Bool {
        if case .closed = phase { return false }
        return true
    }

    /// Whether a decision on the request runs; the Mac turns Add and
    /// Decline off while one does.
    public var isDeciding: Bool { deciding != nil }

    /// Start a pairing and follow it in `store` until the person closes Add
    /// device, then end it.
    public func open(sync: Sync, store: MembershipStore) {
        pairing?.cancel()
        phase = .starting
        decisionError = nil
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
                do { try await sync.addDevice.end(adding.id) }
                catch {
                    logger.error(
                        "Ending the closed pairing failed: \(String(reflecting: error))"
                    )
                }
                return
            }
            phase = .started(adding)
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
        deciding?.cancel()
        deciding = nil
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
        guard deciding == nil else {
            logger.debug("A decision on the request already runs")
            return
        }
        guard case .waiting(let request?) = store.addDeviceStatus else {
            logger.notice(
                "No request to decide on; the pairing's status is \(String(describing: store.addDeviceStatus))"
            )
            return
        }
        decisionError = nil
        deciding = Task {
            defer { deciding = nil }
            do { try await decision(request) }
            catch is CancellationError {
                logger.debug("Add device closed while deciding on the request")
            }
            catch {
                logger.error(
                    "Deciding on the request failed: \(String(reflecting: error))"
                )
                decisionError = DisplayError(error)
            }
        }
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
