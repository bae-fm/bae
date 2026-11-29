import BaeKit
import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosRecordLinks`: three catalogs.
    static let iosRecordLinksScenes: [ShotScene] = [
        component("ios.component.record-links.default") {
            IosRecordLinks(
                [
                    BridgeReleaseRecord(
                        catalog: .musicBrainz,
                        url: catalogPage("https://example.com/musicbrainz")
                    ),
                    BridgeReleaseRecord(
                        catalog: .discogs,
                        url: catalogPage("https://example.com/discogs")
                    ),
                    BridgeReleaseRecord(
                        catalog: .wikidata,
                        url: catalogPage("https://example.com/wikidata")
                    ),
                ]
            ) { _ in }
        }
    ]
}

extension ShotScene {
    /// The URL a scene's catalog page address names. Core hands the app
    /// parsed addresses, and each scene's address is a literal that parses.
    static func catalogPage(_ address: String) -> URL {
        guard let url = URL(string: address) else {
            preconditionFailure("the scene's address \(address) does not parse")
        }
        return url
    }
}
