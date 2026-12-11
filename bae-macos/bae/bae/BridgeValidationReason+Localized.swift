import BaeKit
import Foundation

extension BridgeValidationReason {
    /// The localized reason text, resolved from the generated `Core` string
    /// table via the key the core owns (`bridgeValidationReasonKey`). The core
    /// decides which reason; this is the UI's locale rendering of it.
    public var localizedMessage: String {
        localizedCoreString(bridgeValidationReasonKey(reason: self))
    }
}
