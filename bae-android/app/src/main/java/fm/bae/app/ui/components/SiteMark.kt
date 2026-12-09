package fm.bae.app.ui.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.withLink
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_shared.BridgeLinkSite

/**
 * The drawable of each mark: the site's own logo in the design system's 16-point grid. MusicBrainz draws the website's
 * globe, since its logo is a music note.
 */
private val BridgeLinkSite.drawable: Int
    get() =
        when (this) {
            BridgeLinkSite.WIKIPEDIA -> R.drawable.site_mark_wikipedia
            BridgeLinkSite.WIKIDATA -> R.drawable.site_mark_wikidata
            BridgeLinkSite.DISCOGS -> R.drawable.site_mark_discogs
            BridgeLinkSite.MUSIC_BRAINZ -> R.drawable.site_mark_website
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

/** A row that opens a site: the [site]'s mark and its [name] in the accent, with the link named by [tag]. */
@Composable
fun SiteLinkRow(
    site: BridgeLinkSite,
    name: String,
    tag: String,
    modifier: Modifier = Modifier,
    onClick: () -> Unit,
) {
    val label =
        buildAnnotatedString {
            withLink(
                LinkAnnotation.Clickable(
                    tag = tag,
                    styles = TextLinkStyles(style = SpanStyle(textDecoration = TextDecoration.None)),
                    linkInteractionListener = { onClick() },
                ),
            ) { append(name) }
        }
    Row(
        modifier =
            modifier
                .fillMaxWidth()
                .padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.compact)
                .countsLayout("SiteLinkRow"),
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.group),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        SiteMark(site = site, size = 18.dp)
        Text(text = label, style = ThemeText.body.style, color = MaterialTheme.colorScheme.primary)
    }
}

/** The name a link shows for its site, with no web address. */
@Composable
fun BridgeLinkSite.name(): String =
    stringResource(
        when (this) {
            BridgeLinkSite.WIKIPEDIA -> R.string.site_wikipedia
            BridgeLinkSite.WIKIDATA -> R.string.site_wikidata
            BridgeLinkSite.DISCOGS -> R.string.site_discogs
            BridgeLinkSite.MUSIC_BRAINZ -> R.string.site_musicbrainz
            BridgeLinkSite.ALL_MUSIC -> R.string.site_allmusic
            BridgeLinkSite.BANDCAMP -> R.string.site_bandcamp
            BridgeLinkSite.YOU_TUBE -> R.string.site_youtube
            BridgeLinkSite.INSTAGRAM -> R.string.site_instagram
            BridgeLinkSite.SOUND_CLOUD -> R.string.site_soundcloud
            BridgeLinkSite.FACEBOOK -> R.string.site_facebook
            BridgeLinkSite.WEBSITE -> R.string.site_website
        },
    )
