package fm.bae.app.shots

import androidx.compose.runtime.Composable
import fm.bae.app.ui.components.SiteMark
import org.junit.Test
import uniffi.bae_bridge_shared.BridgeLinkSite

/**
 * The component shots of `SiteMark`, one for each row of its preview whose site the app links to. The preview's other
 * rows (Apple Music, Deezer, Genius, Musik-Sammler, Rate Your Music and Spotify) draw sites that `BridgeLinkSite` has no
 * value for, so no Android screen draws them.
 */
class SiteMarkShots : BaeBoardShot() {
    @Test
    fun androidComponentSiteMarkWikipedia() = component("android.component.site-mark.wikipedia") { Mark(BridgeLinkSite.WIKIPEDIA) }

    @Test
    fun androidComponentSiteMarkWikidata() = component("android.component.site-mark.wikidata") { Mark(BridgeLinkSite.WIKIDATA) }

    @Test
    fun androidComponentSiteMarkDiscogs() = component("android.component.site-mark.discogs") { Mark(BridgeLinkSite.DISCOGS) }

    @Test
    fun androidComponentSiteMarkAllmusic() = component("android.component.site-mark.allmusic") { Mark(BridgeLinkSite.ALL_MUSIC) }

    @Test
    fun androidComponentSiteMarkBandcamp() = component("android.component.site-mark.bandcamp") { Mark(BridgeLinkSite.BANDCAMP) }

    @Test
    fun androidComponentSiteMarkFacebook() = component("android.component.site-mark.facebook") { Mark(BridgeLinkSite.FACEBOOK) }

    @Test
    fun androidComponentSiteMarkInstagram() = component("android.component.site-mark.instagram") { Mark(BridgeLinkSite.INSTAGRAM) }

    @Test
    fun androidComponentSiteMarkSoundcloud() = component("android.component.site-mark.soundcloud") { Mark(BridgeLinkSite.SOUND_CLOUD) }

    @Test
    fun androidComponentSiteMarkYoutube() = component("android.component.site-mark.youtube") { Mark(BridgeLinkSite.YOU_TUBE) }

    @Test
    fun androidComponentSiteMarkWebsite() = component("android.component.site-mark.website") { Mark(BridgeLinkSite.WEBSITE) }

    /** A site with no mark of its own is a website: the globe. */
    @Test
    fun androidComponentSiteMarkOtherSite() = component("android.component.site-mark.other-site") { Mark(BridgeLinkSite.WEBSITE) }
}

@Composable
private fun Mark(site: BridgeLinkSite) = SiteMark(site)
