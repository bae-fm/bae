package fm.bae.app.ui.albumdetail

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.creditLineText
import fm.bae.app.factSeparator
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeIcon
import fm.bae.app.ui.appearance.ThemeRadius
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidIconButton
import fm.bae.app.ui.components.Artwork
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.components.Heart
import fm.bae.app.ui.components.IconTone
import fm.bae.app.ui.components.Stars
import fm.bae.app.yearText
import uniffi.bae_bridge.BridgeAlbumDetail
import uniffi.bae_bridge.BridgeAlbumRating
import uniffi.bae_bridge.BridgeImageRef
import uniffi.bae_bridge.BridgeReleasePlayability

private val COVER_SIZE = 150.dp
private val STAR_SIZE = 12.dp

/**
 * How far the stars' mark hangs below its line's top. The mark is the number beside one star, 16 dp tall, so the
 * star's centre sits 3.17 dp above the baseline.
 */
private val STARS_MARK_DROP = 0.83.dp

/** How far the heart hangs below its line's top: alone it is 12 dp tall, so it hangs 2 dp below the star. */
private val HEART_MARK_DROP = STARS_MARK_DROP + 2.dp

/**
 * The album page's head: the cover, then the title, the artist and the year with the person's rating after it.
 * Under them, [actions] supplies Play, or [onShowWhere] opens the device sheet for a release held elsewhere, and
 * Details opens [onShowDetails].
 */
@Composable
internal fun AndroidAlbumHeader(
    detail: BridgeAlbumDetail,
    cover: BridgeImageRef?,
    galleryItemCount: UInt,
    onShowGallery: () -> Unit,
    onShowWhere: () -> Unit,
    onShowDetails: () -> Unit,
    shownRating: () -> BridgeAlbumRating,
    actions: @Composable () -> Unit = {},
) {
    val album = detail.album
    val context = LocalContext.current
    val coverSize = Modifier.size(COVER_SIZE)
    val opensGallery = galleryItemCount > 0u

    Row(modifier = Modifier.height(IntrinsicSize.Min), verticalAlignment = Alignment.Top) {
        Artwork(
            cover = cover,
            cornerRadius = ThemeRadius.cover,
            iconPadding = ThemeSpace.page,
            modifier = if (opensGallery) coverSize.clickable(onClick = onShowGallery) else coverSize,
            contentDescription = album.title.takeIf { opensGallery },
        )
        Column(modifier = Modifier.weight(1f).fillMaxHeight().padding(start = ThemeSpace.edge)) {
            Text(text = album.title, style = ThemeText.hero.style)
            Text(
                text = context.creditLineText(album.artistLine),
                style = ThemeText.body.style,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            YearAndRating(album.year?.let(context::yearText), shownRating)
            Spacer(modifier = Modifier.weight(1f))
            Row(
                modifier = Modifier.padding(top = ThemeSpace.compact),
                horizontalArrangement = Arrangement.spacedBy(ThemeSpace.related),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                if (detail.shownRelease.playability is BridgeReleasePlayability.OnOtherDevice) {
                    NotOnThisDevice(onShowWhere, modifier = Modifier.weight(1f, fill = false))
                } else {
                    actions()
                }
                AndroidButton(onClick = onShowDetails, kind = ButtonKind.OUTLINED) {
                    Text(stringResource(R.string.details))
                }
            }
        }
    }
}

/** The year, followed by the person's rating as the library's system shows it. */
@Composable
private fun YearAndRating(
    year: String?,
    shownRating: () -> BridgeAlbumRating,
) {
    var markDrop = STARS_MARK_DROP
    val mark: (@Composable () -> Unit)? =
        when (val rating = shownRating()) {
            BridgeAlbumRating.Hidden -> {
                null
            }

            is BridgeAlbumRating.Stars -> {
                val stars = rating.mine
                if (stars == null) null else ({ Stars(rating = stars, size = STAR_SIZE) })
            }

            is BridgeAlbumRating.Heart -> {
                markDrop = HEART_MARK_DROP
                if (rating.hearted) ({ Heart(on = true, size = STAR_SIZE) }) else null
            }
        }
    if (year == null && mark == null) return
    val color = MaterialTheme.colorScheme.onSurfaceVariant
    // The board centres the mark on the text's middle, so its foot passes the line's bottom by a little under a
    // point; the mark hangs that far below the line's top and the line grows to hold it.
    Row(verticalAlignment = Alignment.Top) {
        year?.let { Text(text = it, style = ThemeText.detail.style, color = color) }
        if (year != null && mark != null) {
            Text(text = LocalContext.current.factSeparator(), style = ThemeText.detail.style, color = color)
        }
        mark?.let { Box(modifier = Modifier.padding(top = markDrop)) { it() } }
    }
}

/** The words for a release only another device holds, where Play would stand, and the button that says where it is. */
@Composable
private fun NotOnThisDevice(
    onShowWhere: () -> Unit,
    modifier: Modifier = Modifier,
) {
    Row(
        modifier = modifier,
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.related),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = stringResource(R.string.release_not_on_this_device),
            style = ThemeText.body.style,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier = Modifier.weight(1f, fill = false),
        )
        AndroidIconButton(
            icon = SymbolIcons.Info,
            contentDescription = stringResource(R.string.release_show_where),
            onClick = onShowWhere,
            tone = IconTone.MUTED,
            glyph = ThemeIcon.medium,
        )
    }
}
