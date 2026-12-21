import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `SiteMark`, one shot for each site the iPhone draws a mark for, and
    /// one for a site that has none of its own, which draws the globe. The
    /// iPhone links only the sites of `BridgeLinkSite`, so the preview's rows
    /// of the other catalogs' marks draw for the design only.
    static let siteMarkScenes: [ShotScene] = [
        siteMark("ios.component.site-mark.wikipedia", .wikipedia),
        siteMark("ios.component.site-mark.wikidata", .wikidata),
        siteMark("ios.component.site-mark.discogs", .discogs),
        siteMark("ios.component.site-mark.allmusic", .allMusic),
        siteMark("ios.component.site-mark.bandcamp", .bandcamp),
        siteMark("ios.component.site-mark.facebook", .facebook),
        siteMark("ios.component.site-mark.instagram", .instagram),
        siteMark("ios.component.site-mark.soundcloud", .soundCloud),
        siteMark("ios.component.site-mark.youtube", .youTube),
        siteMark("ios.component.site-mark.website", .website),
        siteMark("ios.component.site-mark.other-site", .website),
    ]

    private static func siteMark(_ id: String, _ site: BridgeLinkSite) -> ShotScene {
        component(id) {
            SiteMark(site, size: 14)
                .background(Theme.surfaceElevated)
        }
    }
}
