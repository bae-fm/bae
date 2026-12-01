package fm.bae.app.ui.library

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import uniffi.bae_bridge.BridgeLinkSite

/** The sites that have a mark of their own; any other site draws the globe. */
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

/** The mark a link to [this] site shows. A site core names only by its host gets the mark of the host's site. */
internal val BridgeLinkSite.markKind: SiteMarkKind
    get() =
        when (this) {
            BridgeLinkSite.Wikipedia -> SiteMarkKind.WIKIPEDIA
            BridgeLinkSite.Wikidata -> SiteMarkKind.WIKIDATA
            BridgeLinkSite.Discogs -> SiteMarkKind.DISCOGS
            BridgeLinkSite.MusicBrainz -> SiteMarkKind.MUSICBRAINZ
            is BridgeLinkSite.Other -> otherSiteMark(host)
        }

private val HOST_MARKS =
    listOf(
        "bandcamp.com" to SiteMarkKind.BANDCAMP,
        "youtube.com" to SiteMarkKind.YOUTUBE,
        "youtu.be" to SiteMarkKind.YOUTUBE,
        "instagram.com" to SiteMarkKind.INSTAGRAM,
        "soundcloud.com" to SiteMarkKind.SOUNDCLOUD,
        "allmusic.com" to SiteMarkKind.ALLMUSIC,
        "facebook.com" to SiteMarkKind.FACEBOOK,
        "discogs.com" to SiteMarkKind.DISCOGS,
        "musicbrainz.org" to SiteMarkKind.MUSICBRAINZ,
        "wikipedia.org" to SiteMarkKind.WIKIPEDIA,
        "wikidata.org" to SiteMarkKind.WIKIDATA,
    )

/** The mark of the site whose lowercase [host] a link goes to: the mark of a site that host is or is under. */
internal fun otherSiteMark(host: String): SiteMarkKind =
    HOST_MARKS.firstOrNull { (site, _) -> host == site || host.endsWith(".$site") }?.second ?: SiteMarkKind.WEBSITE

/** How one shape of a mark is painted: filled, or stroked at [width] in the design's 16-point grid. */
private class MarkShape(
    val path: String,
    val width: Float? = null,
    val alpha: Float = 1f,
    val cutout: Boolean = false,
)

private const val YOUTUBE_BODY =
    "M3.6 3.5H12.4A2.6 2.6 0 0 1 15 6.1V9.9A2.6 2.6 0 0 1 12.4 12.5" +
        "H3.6A2.6 2.6 0 0 1 1 9.9V6.1A2.6 2.6 0 0 1 3.6 3.5Z"

private const val INSTAGRAM_BODY =
    "M5.5 2H10.5A3.5 3.5 0 0 1 14 5.5V10.5A3.5 3.5 0 0 1 10.5 14" +
        "H5.5A3.5 3.5 0 0 1 2 10.5V5.5A3.5 3.5 0 0 1 5.5 2Z"

private const val DISC = "M8 1.5A6.5 6.5 0 1 1 8 14.5A6.5 6.5 0 1 1 8 1.5Z"

/** Each mark as the design system draws it, in a 16 by 16 grid. */
private val MARKS: Map<SiteMarkKind, List<MarkShape>> =
    mapOf(
        SiteMarkKind.WIKIPEDIA to emptyList(),
        SiteMarkKind.WEBSITE to
            listOf(
                MarkShape("M8 2A6 6 0 1 1 8 14A6 6 0 1 1 8 2Z", width = 1.3f),
                MarkShape("M2 8H14M8 2C5.8 4 5.8 12 8 14M8 2C10.2 4 10.2 12 8 14", width = 1.1f),
            ),
        SiteMarkKind.BANDCAMP to listOf(MarkShape("M1.5 12L5.5 4H14.5L10.5 12Z")),
        SiteMarkKind.DISCOGS to
            listOf(
                MarkShape(DISC, width = 1.3f),
                MarkShape("M8 4.4A3.6 3.6 0 1 1 8 11.6A3.6 3.6 0 1 1 8 4.4Z", width = 1f),
                MarkShape("M8 7A1 1 0 1 1 8 9A1 1 0 1 1 8 7Z"),
            ),
        SiteMarkKind.MUSICBRAINZ to
            listOf(
                MarkShape("M8 1.5L2 5V11L8 14.5Z", alpha = 0.55f),
                MarkShape("M8 1.5L14 5V11L8 14.5Z"),
            ),
        SiteMarkKind.YOUTUBE to
            listOf(
                MarkShape(
                    YOUTUBE_BODY,
                ),
                MarkShape("M6.6 5.8V10.2L10.4 8Z", cutout = true),
            ),
        SiteMarkKind.INSTAGRAM to
            listOf(
                MarkShape(
                    INSTAGRAM_BODY,
                    width = 1.4f,
                ),
                MarkShape("M8 5.2A2.8 2.8 0 1 1 8 10.8A2.8 2.8 0 1 1 8 5.2Z", width = 1.4f),
                MarkShape("M11.6 3.5A0.9 0.9 0 1 1 11.6 5.3A0.9 0.9 0 1 1 11.6 3.5Z"),
            ),
        SiteMarkKind.SOUNDCLOUD to
            listOf(
                MarkShape("M5 12V7M7 12V5.5M3 12V8.5", width = 1.3f),
                MarkShape(
                    "M9 12V5C10.8 5 12.2 6.2 12.4 7.9A2.1 2.1 0 0 1 12.9 12Z",
                    width = 1.3f,
                ),
            ),
        SiteMarkKind.ALLMUSIC to listOf(MarkShape(DISC)),
        SiteMarkKind.WIKIDATA to listOf(MarkShape("M2 3V13M4 3V13M7 3V13M8.5 3V13M11 3V13M13.5 3V13", width = 1.2f)),
        SiteMarkKind.FACEBOOK to
            listOf(
                MarkShape(DISC),
                MarkShape(
                    "M8.8 14V8.9H10.4L10.7 7H8.8V5.9C8.8 5.3 9 5 9.7 5H10.6V3.4A11 11 0 0 0 9.2 3.3" +
                        "C7.8 3.3 6.9 4.2 6.9 5.7V7H5.4V8.9H7V14Z",
                    cutout = true,
                ),
            ),
    )

/** A mark's letter: its text, whether it is cut out of a filled disc, and its size as a share of the mark's. */
private class MarkLetter(
    val text: String,
    val cutout: Boolean,
    val share: Float,
)

private val LETTERS =
    mapOf(
        SiteMarkKind.WIKIPEDIA to MarkLetter("W", cutout = false, share = 0.75f),
        SiteMarkKind.ALLMUSIC to MarkLetter("A", cutout = true, share = 0.56f),
    )

/** The side of the design's grid the marks are drawn in. */
private const val MARK_GRID = 16f

/**
 * The mark of a site a person's link goes to, in one colour, [size] across, in the design's 16-point grid. The
 * cut-outs of the YouTube, AllMusic and Facebook marks show the page's colour.
 */
@Composable
internal fun SiteMark(
    kind: SiteMarkKind,
    modifier: Modifier = Modifier,
    size: Dp = 14.dp,
) {
    val color = MaterialTheme.colorScheme.onSurfaceVariant
    val cutout = MaterialTheme.colorScheme.background
    Box(modifier = modifier.size(size).clearAndSetSemantics {}, contentAlignment = Alignment.Center) {
        Canvas(modifier = Modifier.size(size)) {
            scale(scale = this.size.width / MARK_GRID, pivot = Offset.Zero) {
                for (shape in MARKS.getValue(kind)) drawShape(shape, color, cutout)
            }
        }
        LETTERS[kind]?.let { letter ->
            Text(
                text = letter.text,
                color = if (letter.cutout) cutout else color,
                fontSize = (size.value * letter.share).sp,
                fontFamily = if (kind == SiteMarkKind.WIKIPEDIA) FontFamily.Serif else FontFamily.SansSerif,
                fontWeight = if (kind == SiteMarkKind.ALLMUSIC) FontWeight.Bold else FontWeight.Normal,
            )
        }
    }
}

private fun DrawScope.drawShape(
    shape: MarkShape,
    color: Color,
    cutout: Color,
) {
    val path: Path = PathParser().parsePathString(shape.path).toPath()
    val paint = if (shape.cutout) cutout else color
    if (shape.width == null) {
        drawPath(path, paint, alpha = shape.alpha)
    } else {
        drawPath(path, paint, alpha = shape.alpha, style = Stroke(width = shape.width, cap = StrokeCap.Round))
    }
}
