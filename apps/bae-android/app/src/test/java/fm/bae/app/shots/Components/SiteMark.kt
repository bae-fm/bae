package fm.bae.app.shots

import androidx.compose.runtime.Composable
import fm.bae.app.ui.components.SiteMark
import org.junit.Test
import uniffi.bae_bridge_shared.BridgeLinkSite

/**
 * The component shots of `SiteMark`, one for each row of its preview whose site the app links to. The preview's other
 * rows (Deezer, Musik-Sammler and Rate Your Music) draw sites that `BridgeLinkSite` has no value for, so no Android
 * screen draws them.
 */
class SiteMarkShots : BaeBoardShot() {
    @Test
    fun androidComponentSiteMarkBandcamp() = component("android.component.site-mark.bandcamp") { Mark(BridgeLinkSite.BANDCAMP) }

    @Test
    fun androidComponentSiteMarkInstagram() = component("android.component.site-mark.instagram") { Mark(BridgeLinkSite.INSTAGRAM) }

    @Test
    fun androidComponentSiteMarkWebsite() = component("android.component.site-mark.website") { Mark(BridgeLinkSite.WEBSITE) }

    /** A site with no mark of its own is a website: the globe. */
    @Test
    fun androidComponentSiteMarkOtherSite() = component("android.component.site-mark.other-site") { Mark(BridgeLinkSite.WEBSITE) }
}

@Composable
private fun Mark(site: BridgeLinkSite) = SiteMark(site)
