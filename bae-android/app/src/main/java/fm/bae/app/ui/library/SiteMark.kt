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
import uniffi.bae_bridge.BridgeLinkSite

/** The sites that have a mark of their own. */
internal enum class SiteMarkKind {
    WIKIPEDIA,
    WEBSITE,
    BANDCAMP,
    DISCOGS,
    MUSICBRAINZ,
    YOUTUBE,
    INSTAGRAM,
    SOUNDCLOUD,
    ALLMUSIC,
    WIKIDATA,
    FACEBOOK,
}

/** The mark a link to [this] site shows. */
internal val BridgeLinkSite.markKind: SiteMarkKind
    get() =
        when (this) {
            BridgeLinkSite.WIKIPEDIA -> SiteMarkKind.WIKIPEDIA
            BridgeLinkSite.WIKIDATA -> SiteMarkKind.WIKIDATA
            BridgeLinkSite.DISCOGS -> SiteMarkKind.DISCOGS
            BridgeLinkSite.MUSIC_BRAINZ -> SiteMarkKind.MUSICBRAINZ
            BridgeLinkSite.ALL_MUSIC -> SiteMarkKind.ALLMUSIC
            BridgeLinkSite.BANDCAMP -> SiteMarkKind.BANDCAMP
            BridgeLinkSite.YOU_TUBE -> SiteMarkKind.YOUTUBE
            BridgeLinkSite.INSTAGRAM -> SiteMarkKind.INSTAGRAM
            BridgeLinkSite.SOUND_CLOUD -> SiteMarkKind.SOUNDCLOUD
            BridgeLinkSite.FACEBOOK -> SiteMarkKind.FACEBOOK
            BridgeLinkSite.WEBSITE -> SiteMarkKind.WEBSITE
        }

/** The drawable of each mark: the site's own logo in the design system's 16-point grid. */
private val SiteMarkKind.drawable: Int
    get() =
        when (this) {
            SiteMarkKind.WIKIPEDIA -> R.drawable.site_mark_wikipedia
            SiteMarkKind.WEBSITE -> R.drawable.site_mark_website
            SiteMarkKind.BANDCAMP -> R.drawable.site_mark_bandcamp
            SiteMarkKind.DISCOGS -> R.drawable.site_mark_discogs
            SiteMarkKind.MUSICBRAINZ -> R.drawable.site_mark_musicbrainz
            SiteMarkKind.YOUTUBE -> R.drawable.site_mark_youtube
            SiteMarkKind.INSTAGRAM -> R.drawable.site_mark_instagram
            SiteMarkKind.SOUNDCLOUD -> R.drawable.site_mark_soundcloud
            SiteMarkKind.ALLMUSIC -> R.drawable.site_mark_allmusic
            SiteMarkKind.WIKIDATA -> R.drawable.site_mark_wikidata
            SiteMarkKind.FACEBOOK -> R.drawable.site_mark_facebook
        }

/** The mark of a site a person's link goes to, in the secondary text colour, [size] across. */
@Composable
internal fun SiteMark(
    kind: SiteMarkKind,
    modifier: Modifier = Modifier,
    size: Dp = 14.dp,
) {
    Icon(
        painter = painterResource(kind.drawable),
        contentDescription = null,
        tint = MaterialTheme.colorScheme.onSurfaceVariant,
        modifier = modifier.size(size),
    )
}
