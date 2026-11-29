import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosRecordLinks`: three catalogs.
    static let iosRecordLinksScenes: [ShotScene] = [
        component("ios.component.record-links.default") {
            IosRecordLinks(
                ["MusicBrainz", "Discogs", "Wikidata"]
                    .map { name in
                        IosRecordLink(name: name, address: "https://example.com/\(name)")
                    }
            ) { _ in }
        }
    ]
}
