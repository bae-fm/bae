import BaeKit
import SwiftUI

@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `SiteMark`, one shot for each site's mark and one for a site that has
    /// none of its own, which draws the globe.
    public static let siteMarkScenes: [ShotScene] = [
        siteMark("mac.component.site-mark.bandcamp", .bandcamp),
        siteMark("mac.component.site-mark.deezer", .deezer),
        siteMark("mac.component.site-mark.instagram", .instagram),
        siteMark("mac.component.site-mark.musik-sammler", .musiksammler),
        siteMark("mac.component.site-mark.rate-your-music", .rateyourmusic),
        siteMark("mac.component.site-mark.website", .website),
        siteMark("mac.component.site-mark.other-site", .website),
    ]

    private static func siteMark(_ id: String, _ kind: SiteMarkKind)
        -> ShotScene
    {
        component(id, width: 40, height: 40) {
            SiteMark(kind: kind)
        }
    }
}
