import BaeKit
import Foundation

/// One value the records of a pressing state for a fact, worded, and the
/// catalogs that state it. Core names the catalogs only where the records
/// state the fact differently, so a value no catalog is named for is shown
/// as stated.
public struct StatedValue: Equatable, Sendable {
    public let value: String
    /// The catalogs' names as one list ("MusicBrainz and Discogs"); empty
    /// where core names none.
    public let catalogs: String

    init(value: String, catalogs: [BridgeLookupCatalog]) {
        self.value = value
        self.catalogs = ListFormatter.localizedString(
            byJoining: catalogs.map { bridgeLookupCatalogName(catalog: $0) }
        )
    }
}

extension BridgeYearStatement {
    var stated: StatedValue {
        StatedValue(value: PressingText.year(year), catalogs: catalogs)
    }
}

extension BridgeTextStatement {
    public var stated: StatedValue {
        StatedValue(value: text, catalogs: catalogs)
    }
}

extension BridgeTermsStatement {
    func stated(
        reportingTo bugReporter: any BridgeBugReporter
    ) -> StatedValue {
        StatedValue(
            value: PressingText.line(terms, reportingTo: bugReporter),
            catalogs: catalogs
        )
    }
}

extension PressingText {
    /// The values one fact has, each as stated, joined by the catalog's
    /// separator for alternatives: an album's titles, "Low Tide Hours / Low
    /// Tide Hours (Remastered)".
    public static func alternatives(_ values: [String]) -> String {
        values.joined(
            separator: localizedCoreString(
                "core.pressing.alternatives_separator"
            )
        )
    }
}
