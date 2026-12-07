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
    /// The sentence that names the catalog that did not answer, and why.
    var line: String {
        let catalog = bridgeCatalogName(catalog: source)
        switch failure {
        case .timeout:
            return String(localized: "\(catalog) did not answer in time.")
        case .network:
            return String(localized: "Could not reach \(catalog).")
        case .provider(let status):
            guard let status else {
                return String(localized: "\(catalog) returned an error.")
            }
            return String(
                localized: "\(catalog) returned an error (\(String(status)))."
            )
        }
    }
}
