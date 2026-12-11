import BaeKit
import SwiftUI

@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `SiteMark`, one shot for each site's mark and one for a site that has
    /// none of its own, which draws the globe.
    public static let siteMarkScenes: [ShotScene] = [
        siteMark("mac.component.site-mark.wikipedia", .wikipedia),
        siteMark("mac.component.site-mark.wikidata", .wikidata),
        siteMark("mac.component.site-mark.discogs", .discogs),
        siteMark("mac.component.site-mark.musicbrainz", .musicbrainz),
        siteMark("mac.component.site-mark.allmusic", .allmusic),
        siteMark("mac.component.site-mark.apple-music", .applemusic),
        siteMark("mac.component.site-mark.bandcamp", .bandcamp),
        siteMark("mac.component.site-mark.deezer", .deezer),
        siteMark("mac.component.site-mark.facebook", .facebook),
        siteMark("mac.component.site-mark.genius", .genius),
        siteMark("mac.component.site-mark.instagram", .instagram),
        siteMark("mac.component.site-mark.musik-sammler", .musiksammler),
        siteMark("mac.component.site-mark.rate-your-music", .rateyourmusic),
        siteMark("mac.component.site-mark.soundcloud", .soundcloud),
        siteMark("mac.component.site-mark.spotify", .spotify),
        siteMark("mac.component.site-mark.youtube", .youtube),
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
