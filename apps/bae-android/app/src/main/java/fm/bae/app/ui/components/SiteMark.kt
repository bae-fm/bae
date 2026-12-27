package fm.bae.app.ui.components

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.SemanticsPropertyKey
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_shared.BridgeLinkSite

/**
 * The drawable of each mark: the site's own logo in the design system's 16-point grid. MusicBrainz draws the website's
 * globe, since its logo is a music note, and so does each site whose owner's terms do not allow its logo as bae draws
 * marks (apps/BaeKit/SiteMarks.md).
 */
private val BridgeLinkSite.drawable: Int
    get() =
        when (this) {
            BridgeLinkSite.WIKIPEDIA -> R.drawable.site_mark_website
            BridgeLinkSite.WIKIDATA -> R.drawable.site_mark_website
            BridgeLinkSite.DISCOGS -> R.drawable.site_mark_website
            BridgeLinkSite.MUSIC_BRAINZ -> R.drawable.site_mark_website
            BridgeLinkSite.ALL_MUSIC -> R.drawable.site_mark_website
            BridgeLinkSite.BANDCAMP -> R.drawable.site_mark_bandcamp
            BridgeLinkSite.YOU_TUBE -> R.drawable.site_mark_website
            BridgeLinkSite.INSTAGRAM -> R.drawable.site_mark_instagram
            BridgeLinkSite.SOUND_CLOUD -> R.drawable.site_mark_website
            BridgeLinkSite.FACEBOOK -> R.drawable.site_mark_website
            BridgeLinkSite.WEBSITE -> R.drawable.site_mark_website
        }

/** The mark of a site a person's link goes to, in the secondary text colour, [size] across. */
@Composable
fun SiteMark(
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

/**
 * Marks a node that is one link as a whole. Compose has no link role, so the shots harness reads this property, by its
 * name, to list the node as a link.
 */
private val IsLink = SemanticsPropertyKey<Unit>("IsLink")

/** Marks the node as one link as a whole. */
fun Modifier.wholeLink(): Modifier = semantics { this[IsLink] = Unit }

/**
 * A row that opens a site from a tap anywhere on it: the [site]'s mark and its [name] in the accent. [failure], why
 * the last tap opened nothing, shows under the row.
 */
@Composable
fun SiteLinkRow(
    site: BridgeLinkSite,
    name: String,
    modifier: Modifier = Modifier,
    failure: DisplayError? = null,
    onClick: () -> Unit,
) {
    Column(modifier = modifier) {
        Row(
            modifier =
                Modifier
                    .fillMaxWidth()
                    .clickable(onClick = onClick)
                    .wholeLink()
                    .padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.compact)
                    .countsLayout("SiteLinkRow"),
            horizontalArrangement = Arrangement.spacedBy(ThemeSpace.group),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            SiteMark(site = site, size = 18.dp)
            Text(
                text = name,
                style = ThemeText.body.style,
                color = MaterialTheme.colorScheme.primary,
            )
        }
        failure?.let { OpenFailureNotice(it) }
    }
}

/** The notice under a tapped link, which scrolls into view: a link at the bottom of the screen leaves it no room. */
@Composable
internal fun OpenFailureNotice(failure: DisplayError) {
    val requester = remember { BringIntoViewRequester() }
    LaunchedEffect(failure) { requester.bringIntoView() }
    AndroidNotice(
        error = failure,
        modifier =
            Modifier
                .bringIntoViewRequester(requester)
                .padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.compact)
                .countsLayout("OpenFailureNotice"),
    )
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
