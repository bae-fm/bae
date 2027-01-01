import Foundation

extension BridgeActiveDevice {
    /// The device's second line: that it is this one, and that it keeps the
    /// library.
    public var note: String? {
        let facts = FactList.joined([
            isSelf ? String(localized: "This device") : nil,
            keepsLibrary
                ? String(
                    localized: "Keeps this library",
                    table: "KeptLibrary",
                    bundle: .baeKit
                ) : nil,
        ])
        return facts.isEmpty ? nil : facts
    }
}
