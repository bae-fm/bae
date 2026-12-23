import BaeKit
import Observation

/// The device whose removal the page asks the person about, none while it
/// asks about no device.
@MainActor
@Observable
final class DeviceRemoval {
    var asked: BridgeActiveDevice?
}
