import BaeKit
import Foundation

@testable import MacServices

extension PreviewData {
    /// The URL a fixture's catalog page address names. Core hands the app
    /// parsed addresses, and each fixture address is a literal that parses.
    static func web(_ address: String) -> URL {
        guard let url = URL(string: address) else {
            preconditionFailure(
                "the fixture address \(address) does not parse"
            )
        }
        return url
    }

    /// A release every catalog describes: what a MusicBrainz release with
    /// a full set of url-rels seeds.
    public static var releaseRecordsEveryCatalog: [BridgeReleaseRecord] {
        bridgeCatalogs().map { record($0, "key-1") }
    }

    /// The record of `catalog`'s page for the release `key`.
    public static func record(
        _ catalog: BridgeCatalog,
        _ key: String
    ) -> BridgeReleaseRecord {
        BridgeReleaseRecord(
            catalog: catalog,
            url: web("https://example.test/\(key)")
        )
    }
}
