import BaeKit
import BaeKitViews
import Foundation

extension BridgeActiveDevice {
    /// The device's second line: that it is this Mac, and that it keeps the
    /// library.
    var note: String? {
        let facts = FactList.joined([
            isSelf ? String(localized: "This device") : nil,
            keepsLibrary ? String(localized: "Keeps this library") : nil,
        ])
        return facts.isEmpty ? nil : facts
    }
}
