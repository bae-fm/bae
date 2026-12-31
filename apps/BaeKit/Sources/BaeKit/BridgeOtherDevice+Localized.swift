import Foundation

extension BridgeOtherDevice {
    /// The line naming this device as the one that alone has a release's audio
    /// ("Only on Ana's Mac"), saying so when it was removed or replaced.
    public var localizedLine: String {
        bridgeOtherDeviceLine(device: self).localizedLine
    }
}
