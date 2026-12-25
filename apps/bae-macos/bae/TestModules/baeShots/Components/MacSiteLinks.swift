import BaeKit
import SwiftUI

@testable import MacComponents
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacSiteLinks`, one shot for each row of its preview: a few sites,
    /// every catalog, and one site.
    public static let macSiteLinksScenes: [ShotScene] = [
        siteLinks(
            "mac.component.site-links.a-few-sites",
            height: 80,
            [
                ("Wikipedia", .website), ("Discogs", .website),
                ("Website", .website),
            ]
        ),
        siteLinks(
            "mac.component.site-links.every-catalog",
            height: 260,
            [
                ("MusicBrainz", .website), ("Discogs", .website),
                ("AllMusic", .website), ("Apple Music", .website),
                ("Bandcamp", .bandcamp), ("Deezer", .deezer),
                ("Genius", .website), ("Musik-Sammler", .musiksammler),
                ("Rate Your Music", .rateyourmusic), ("Spotify", .website),
                ("Wikidata", .website),
            ]
        ),
        siteLinks(
            "mac.component.site-links.one-site",
            height: 40,
            [("Bandcamp", .bandcamp)]
        ),
    ]

    private static func siteLinks(
        _ id: String,
        height: CGFloat,
        _ sites: [(String, SiteMarkKind)]
    ) -> ShotScene {
        component(id, width: 220, height: height) {
            MacSiteLinks(
                links: sites.map { name, mark in
                    MacSiteLink(
                        mark: mark,
                        name: name,
                        id: name,
                        open: {}
                    )
                }
            )
        }
    }
}
