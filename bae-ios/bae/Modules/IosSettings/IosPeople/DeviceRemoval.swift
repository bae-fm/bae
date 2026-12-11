import BaeKit
import Foundation
import Observation

/// Where removing a device stands: the question that asks first, the step
/// the person still does at the provider, and the retry when confirming
/// that step changed nothing. At most one shows at a time.
@MainActor
@Observable
public final class DeviceRemoval {
    /// The provider step a removed device needs. Its own person, who did the
    /// step, tells the library it is done, when their account holds the
    /// library's storage.
    struct CutOff {
        let device: UInt64
        let instruction: BridgeProviderSignOut
        let offersCutOff: Bool
    }

    enum Step {
        /// Asks whether to remove the device.
        case confirm(BridgeActiveDevice)
        /// The step still to do at the provider.
        case cutOff(CutOff)
        /// Confirming the cut-off of the device changed nothing, for this
        /// reason.
        case retry(device: UInt64, reason: BridgeDeviceCutOff)
    }

    var step: Step?

    init(step: Step? = nil) {
        self.step = step
    }
}
