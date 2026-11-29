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
    /// Where the pairing's start stands while it shows: nil while bae makes
    /// its code, else the pairing or why it could not start.
    private(set) var started: Result<BridgeAddDevice, DisplayError>?
    /// Whether the person has Add device open: its sheet, or its request's
    /// alert.
    private(set) var isOpen = false
    /// Why the last decision on a request failed, until the next one.
    private(set) var decisionError: DisplayError?
    /// Whether a decision on the request runs.
    var isDeciding: Bool { deciding != nil }

    @ObservationIgnored
    private var pairing: Task<Void, Never>?
    private var deciding: Task<Void, Never>?

    /// Start a pairing and follow it in `store` until the person closes Add
    /// device, then end it.
    func open(sync: Sync, store: MembershipStore) {
        pairing?.cancel()
        started = nil
        decisionError = nil
        isOpen = true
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
                started = .failure(shown)
                return
            }
            started = .success(adding)
            await store.followAddDevice(adding.id, endingWith: sync.addDevice.end)
        }
    }

    /// Close Add device, which ends the pairing once its following stops.
    func close() {
        pairing?.cancel()
        pairing = nil
        deciding?.cancel()
        deciding = nil
        isOpen = false
        started = nil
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
        guard case .success = started else { return .code }
        return store.addDeviceStatus?.face ?? .code
    }
}
