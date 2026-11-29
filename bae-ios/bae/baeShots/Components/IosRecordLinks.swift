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
                        url: "https://example.com/musicbrainz"
                    ),
                    BridgeReleaseRecord(catalog: .discogs, url: "https://example.com/discogs"),
                    BridgeReleaseRecord(catalog: .wikidata, url: "https://example.com/wikidata"),
                ]
            ) { _ in }
        }
    ]
}
