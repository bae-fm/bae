import BaeKit
import Foundation

extension BridgeDownloadKind {
    /// The words the storage chip and the file mark use while waiting.
    public var queuedLabel: String {
        switch self {
        case .pin: String(localized: "Queued to pin")
        case .moveToThisDevice: String(localized: "Queued to move to This Mac")
        }
    }

    /// The title of the notice for one that failed.
    public var failedLabel: String {
        switch self {
        case .pin: String(localized: "Could not pin")
        case .moveToThisDevice: String(localized: "Could not move to This Mac")
        }
    }
}
