package fm.bae.app.ui.albumdetail

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.style.LineBreak
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.creditLineText
import fm.bae.app.factSeparator
import fm.bae.app.text
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeIcon
import fm.bae.app.ui.appearance.ThemeRadius
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidIconButton
import fm.bae.app.ui.components.AndroidMenu
import fm.bae.app.ui.components.AndroidMenuEntry
import fm.bae.app.ui.components.Artwork
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.components.Heart
import fm.bae.app.ui.components.IconTone
import fm.bae.app.ui.components.Stars
import fm.bae.app.ui.work.countsLayout
import fm.bae.app.yearText
import uniffi.bae_bridge.BridgeAlbumRating
import uniffi.bae_bridge.BridgeImageRef
import uniffi.bae_bridge.BridgeReleasePlayability

/** The picture of a page head, as the album page and the playlist page draw it. */
internal val HEAD_PICTURE_SIZE = 240.dp
private val STAR_SIZE = 12.dp

/**
 * How far the stars' mark hangs below its line's top. The mark is the number beside one star, 16 dp tall, so the
 * star's centre sits 3.17 dp above the baseline.
 */
private val STARS_MARK_DROP = 0.83.dp

/** How far the heart hangs below its line's top: alone it is 12 dp tall, so it hangs 2 dp below the star. */
private val HEART_MARK_DROP = STARS_MARK_DROP + 2.dp

/**
 * The album page's head, stacked and centred so its buttons never move with the title's length: the cover, the title,
 * then the artist and the year with the person's rating after them. When the album holds more than one release, the
 * release shown is a button after the year that opens the menu of the album's releases, and wraps under the line when
 * the line is long. Under them [actions] supplies Play, or [onShowWhere] opens the device sheet for a release held
 * elsewhere, with its words where Play would stand.
 */
@Composable
internal fun AndroidAlbumHeader(
    detail: AlbumPage,
    cover: BridgeImageRef?,
    galleryItemCount: UInt,
    onShowGallery: () -> Unit,
    onShowWhere: () -> Unit,
    onSelectRelease: (String) -> Unit,
    shownRating: () -> BridgeAlbumRating,
    modifier: Modifier = Modifier,
    actions: @Composable () -> Unit = {},
) {
    val album = detail.album
    val opensGallery = galleryItemCount > 0u
    val coverSize = Modifier.size(HEAD_PICTURE_SIZE)

    AndroidPageHead(
        title = album.title,
        picture = {
            Artwork(
                cover = cover,
                cornerRadius = ThemeRadius.cover,
                iconPadding = ThemeSpace.page,
                modifier = if (opensGallery) coverSize.clickable(onClick = onShowGallery) else coverSize,
                contentDescription = album.title.takeIf { opensGallery },
            )
        },
        byline = { Byline(detail, shownRating, onSelectRelease) },
        modifier = modifier.countsLayout("AndroidAlbumHeader"),
    ) {
        if (detail.shownRelease.playability is BridgeReleasePlayability.OnOtherDevice) {
            NotOnThisDevice(onShowWhere)
        } else {
            actions()
        }
    }
}

/**
 * The stacked, centred head of a page about one thing, so its buttons never move with the title's length: the
 * [picture], the [title], the [byline] under it, and [actions] across the page.
 */
@Composable
internal fun AndroidPageHead(
    title: String,
    picture: @Composable () -> Unit,
    byline: @Composable () -> Unit,
    modifier: Modifier = Modifier,
    actions: @Composable () -> Unit,
) {
    Column(
        modifier = modifier.fillMaxWidth().countsLayout("AndroidPageHead"),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        picture()
        Text(
            text = title,
            style = ThemeText.hero.style.copy(lineBreak = LineBreak.Heading),
            textAlign = TextAlign.Center,
            modifier = Modifier.padding(top = ThemeSpace.group),
        )
        Box(modifier = Modifier.padding(top = ThemeSpace.inline)) { byline() }
        Column(modifier = Modifier.fillMaxWidth().padding(top = ThemeSpace.group)) { actions() }
    }
}

/** The artist and the year with the rating after them, and under them, centred, the release's button. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Byline(
    detail: AlbumPage,
    shownRating: () -> BridgeAlbumRating,
    onSelectRelease: (String) -> Unit,
) {
    val context = LocalContext.current
    val album = detail.album
    FlowRow(
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.related, Alignment.CenterHorizontally),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.inline),
        itemVerticalAlignment = Alignment.CenterVertically,
        modifier = Modifier.countsLayout("Byline"),
    ) {
        ArtistYearAndRating(context.creditLineText(album.artistLine), album.year?.let(context::yearText), shownRating)
        if (detail.showsReleaseChoices) ReleaseMenu(detail, onSelectRelease)
    }
}

/** The shown release's name as an outlined button with a down arrow, which opens the menu of the album's releases. */
@Composable
private fun ReleaseMenu(
    detail: AlbumPage,
    onSelect: (String) -> Unit,
) {
    val context = LocalContext.current
    var open by remember { mutableStateOf(false) }
    val label = stringResource(R.string.release_picker_label)
    Box(modifier = Modifier.countsLayout("ReleaseMenu")) {
        AndroidButton(
            onClick = { open = true },
            kind = ButtonKind.OUTLINED,
            small = true,
            menu = true,
            modifier = Modifier.semantics { contentDescription = label },
        ) {
            Text(detail.shownRelease.name.text(context))
        }
        AndroidMenu(expanded = open, onDismissRequest = { open = false }) {
            detail.releases.forEachIndexed { index, release ->
                AndroidMenuEntry(
                    text = { Text(release.name.text(context)) },
                    onClick = {
                        open = false
                        onSelect(release.id)
                    },
                    modifier = Modifier.semantics { selected = index == detail.shownReleaseIndex.toInt() },
                )
            }
        }
    }
}

/** The artist, then the year in tertiary text, with the person's rating as the library's system shows it after them. */
@Composable
private fun ArtistYearAndRating(
    artist: String,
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
    val separator = LocalContext.current.factSeparator()
    val tertiary = BaeTheme.colors.textTertiary
    val line =
        buildAnnotatedString {
            append(artist)
            if (year != null) withStyle(SpanStyle(color = tertiary)) { append(" $separator$year") }
        }
    // The board centres the mark on the text's middle, so its foot passes the line's bottom by a little under a
    // point; the mark hangs that far below the line's top and the line grows to hold it.
    Row(verticalAlignment = Alignment.Top, modifier = Modifier.countsLayout("ArtistYearAndRating")) {
        Text(
            text = line,
            style = ThemeText.body.style,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            textAlign = TextAlign.Center,
        )
        mark?.let { Box(modifier = Modifier.padding(start = ThemeSpace.related, top = markDrop)) { it() } }
    }
}

/** The words for a release only another device holds, where Play would stand, and the button that says where it is. */
@Composable
private fun NotOnThisDevice(onShowWhere: () -> Unit) {
    Row(
        modifier = Modifier.fillMaxWidth().countsLayout("NotOnThisDevice"),
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.related, Alignment.CenterHorizontally),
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
