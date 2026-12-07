package fm.bae.app.ui.library

import androidx.compose.foundation.layout.size
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge.BridgeLinkSite

/** The drawable of each mark: the site's own logo in the design system's 16-point grid. */
private val BridgeLinkSite.drawable: Int
    get() =
        when (this) {
            BridgeLinkSite.WIKIPEDIA -> R.drawable.site_mark_wikipedia
            BridgeLinkSite.WIKIDATA -> R.drawable.site_mark_wikidata
            BridgeLinkSite.DISCOGS -> R.drawable.site_mark_discogs
            BridgeLinkSite.MUSIC_BRAINZ -> R.drawable.site_mark_musicbrainz
            BridgeLinkSite.ALL_MUSIC -> R.drawable.site_mark_allmusic
            BridgeLinkSite.BANDCAMP -> R.drawable.site_mark_bandcamp
            BridgeLinkSite.YOU_TUBE -> R.drawable.site_mark_youtube
            BridgeLinkSite.INSTAGRAM -> R.drawable.site_mark_instagram
            BridgeLinkSite.SOUND_CLOUD -> R.drawable.site_mark_soundcloud
            BridgeLinkSite.FACEBOOK -> R.drawable.site_mark_facebook
            BridgeLinkSite.WEBSITE -> R.drawable.site_mark_website
        }

/** The mark of a site a person's link goes to, in the secondary text colour, [size] across. */
@Composable
internal fun SiteMark(
    site: BridgeLinkSite,
    modifier: Modifier = Modifier,
    size: Dp = 14.dp,
) {
    Icon(
        painter = painterResource(site.drawable),
        contentDescription = null,
        tint = MaterialTheme.colorScheme.onSurfaceVariant,
        modifier = modifier.size(size).countsLayout("SiteMark"),
    )
}
