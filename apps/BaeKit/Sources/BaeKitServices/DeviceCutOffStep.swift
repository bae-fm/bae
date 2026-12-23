import BaeKit

/// What removing a device, or confirming that it was cut off, leaves for the
/// person to do. The app's own alert asks about each step, and not the page
/// that removed the device, so a removal that ends after the person left that
/// page still shows its step.
public enum DeviceCutOffStep: Sendable {
    /// The step still to do in the provider. When this person's account holds
    /// the library's storage (`offersCutOff`), they then confirm that they cut
    /// the device off.
    case provider(
        device: UInt64,
        instruction: BridgeProviderSignOut,
        offersCutOff: Bool
    )
    /// Confirming the cut-off changed nothing, for `reason`, which confirming
    /// again can get past.
    case retry(device: UInt64, reason: DeviceCutOffRefusal)
}

/// Why confirming a device's cut-off changed nothing.
public enum DeviceCutOffRefusal: Sendable {
    case providerRequestRunning
    case deviceNotGone
}

extension Sync {
    /// Removes the device and returns the step that leaves, none when the
    /// provider needs none.
    public func removeDeviceLeavingStep(
        _ device: UInt64
    ) async throws -> DeviceCutOffStep? {
        let removed = try await removeDevice(device)
        return removed.instruction.map {
            .provider(
                device: device,
                instruction: $0,
                offersCutOff: removed.offersCutOff
            )
        }
    }

    /// Tells the library that the device was cut off, and returns the step to
    /// try again when that changed nothing.
    public func confirmDeviceCutOffLeavingStep(
        _ device: UInt64
    ) async throws -> DeviceCutOffStep? {
        switch try await confirmDeviceCutOff(device) {
        case .confirmed: nil
        case .providerRequestRunning:
            .retry(device: device, reason: .providerRequestRunning)
        case .deviceNotGone:
            .retry(device: device, reason: .deviceNotGone)
        }
    }
}
