import BaeKit
import Foundation
import Observation
import os.log

private let logger = Logger.bae("AddDevicePairing")

/// Adding another of the person's devices, from Add device to the close of
/// its sheet: the pairing it starts, and the request's decision. The screen
/// that offers Add device owns it, so the pairing lives on while its request
/// shows as an alert in place of the sheet. Closing it, however it closes,
/// ends the pairing.
@MainActor
@Observable
final class AddDevicePairing {
    /// Where Add device stands.
    enum Phase {
        /// The person has not opened Add device, or closed it.
        case closed
        /// bae makes the pairing's code.
        case starting
        /// The pairing started, and its sheet or its request's alert shows.
        case started(BridgeAddDevice)
        /// The pairing could not start, for this reason.
        case failed(DisplayError)
    }

    private(set) var phase = Phase.closed
    /// Why the last decision on a request failed, until the next one.
    private(set) var decisionError: DisplayError?

    @ObservationIgnored
    private var pairing: Task<Void, Never>?
    @ObservationIgnored
    private var deciding: Task<Void, Never>?

    /// Whether the person has Add device open: its sheet, or its request's
    /// alert.
    var isOpen: Bool {
        if case .closed = phase { return false }
        return true
    }

    /// Start a pairing and follow it in `store` until the person closes Add
    /// device, then end it.
    func open(sync: Sync, store: MembershipStore) {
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
                logger.error("Failed to start the pairing: \(String(reflecting: error))")
                // A failure with no line is a cancellation from core: the
                // sheet keeps its spinner until it closes.
                guard let shown = DisplayError(error) else { return }
                phase = .failed(shown)
                return
            }
            phase = .started(adding)
            await store.followAddDevice(adding.id, endingWith: sync.addDevice.end)
        }
    }

    /// Close Add device, which ends the pairing once its following stops.
    func close() {
        pairing?.cancel()
        pairing = nil
        deciding?.cancel()
        deciding = nil
        phase = .closed
    }

    /// The sheet went away: close Add device, unless the sheet went to make
    /// way for a request's alert.
    func sheetDismissed(in store: MembershipStore) {
        if !face(in: store).isRequest { close() }
    }

    /// Add or decline `request`, with `decision`.
    func decide(
        _ request: BridgeAddDeviceRequest,
        with decision: @escaping @Sendable (BridgeAddDeviceRequest) async throws -> Void
    ) {
        decisionError = nil
        deciding = Task {
            defer { deciding = nil }
            do { try await decision(request) }
            catch {
                logger.error("Deciding on the request failed: \(String(reflecting: error))")
                decisionError = DisplayError(error)
            }
        }
    }

    /// What Add device shows of the pairing whose status `store` follows:
    /// its code until the pairing has started and reports.
    func face(in store: MembershipStore) -> AddDeviceFace {
        guard case .started = phase else { return .code }
        return store.addDeviceStatus?.face ?? .code
    }
}

extension AddDeviceFace {
    /// Whether a new device's request waits for the person's decision.
    var isRequest: Bool {
        if case .request = self { return true }
        return false
    }
}
