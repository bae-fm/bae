import BaeKit
import Foundation

extension BridgeLookupFailure {
    /// The localized one-line reason. Core owns the key for every variant,
    /// including the status-vs-no-status split for `provider`; this formats
    /// the HTTP status into it.
    var badgeLine: String {
        let format = localizedCoreString(bridgeLookupFailureKey(failure: self))
        if case .provider(let status) = self, let status {
            return String(format: format, NSNumber(value: status).intValue)
        }
        return format
    }

    /// The line a pressing row shows when its release document could not be
    /// read.
    var unreadDocumentLine: String {
        String(localized: "Failed to load release details: \(badgeLine)")
    }
}

extension BridgeCatalogFailure {
    /// The localized sentence that names the catalog and says how it failed,
    /// under the key core gives it.
    var line: String {
        localizedCoreString(
            bridgeCatalogFailureKey(failure: failure),
            bridgeCatalogName(catalog: source)
        )
    }
}
