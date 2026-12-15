import BaeKit
import Foundation
import Observation

/// Cast state for the playback surfaces: where playback is going (this device,
/// a renderer, or back here after a renderer's link was lost) and the
/// receivers the picker lists. Retained playback values drive the status,
/// including receiver-side ends; the receivers' value stream drives the list,
/// the one cast to first, and its own read says whether it lists nothing.
@MainActor
@Observable
public final class CastStore {
    public var status: BridgeRemotePlayback = .local
    public var receivers: [BridgeListedCastReceiver] = []
    /// Whether the picker lists nothing, which its own read answers. The
    /// apps show a spinner while it does, before the first answer too.
    public var listsNothing = true

    public init() {}

    /// The device playback is on, else `nil`.
    public var castingDevice: BridgeCastReceiver? {
        if case .on(let device) = status {
            return device
        }
        return nil
    }

    /// The name of the receiver playback is on when it takes no volume from
    /// bae, else `nil`: the volume controls then give way to a line saying
    /// where the volume is set.
    public var receiverWithoutVolume: String? {
        guard let device = castingDevice, !device.takesVolume else {
            return nil
        }
        return device.name
    }

    /// The casting device's name, for the cast button's active state and the
    /// "Casting to …" row.
    public var castingDeviceName: String? {
        castingDevice?.name
    }

    /// Why the last device stopped playing, when its link was lost: the line
    /// names the device, the detail is core's reason for the disclosure.
    public var endedFailure: DisplayError? {
        guard case .ended(let device, let detail) = status else { return nil }
        return DisplayError(
            line: String(
                format: localizedCoreString("core.cast.ended"),
                locale: Locale.current,
                device.name
            ),
            detail: detail
        )
    }

    /// Apply the retained playback value.
    public func applyStatus(_ remote: BridgeRemotePlayback) {
        status = remote
    }
}
