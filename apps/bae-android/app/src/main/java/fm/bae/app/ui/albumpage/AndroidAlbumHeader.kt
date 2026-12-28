package fm.bae.app.ui.albumpage

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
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
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.LineBreak
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.creditLineText
import fm.bae.app.data.ImageContent
import fm.bae.app.factSeparator
import fm.bae.app.text
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeIcon
import fm.bae.app.ui.appearance.ThemeRadius
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidIconButton
import fm.bae.app.ui.components.AndroidPageHead
import fm.bae.app.ui.components.Artwork
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.components.HEAD_PICTURE_SIZE
import fm.bae.app.ui.components.Heart
import fm.bae.app.ui.components.IconTone
import fm.bae.app.ui.components.ImageSlot
import fm.bae.app.ui.components.Stars
import fm.bae.app.ui.work.countsLayout
import fm.bae.app.yearText
import uniffi.bae_bridge_albums.BridgeAlbumRating
import uniffi.bae_bridge_albums.BridgeAlbumReleaseChoices
import uniffi.bae_bridge_albums.BridgeReleasePlayability
import uniffi.bae_bridge_shared.BridgeCreditLine
import uniffi.bae_bridge_shared.BridgeImageRef
import uniffi.bae_bridge_shared.BridgeReleaseName

private val STAR_SIZE = 12.dp

/**
 * How far the stars' mark hangs below its line's top. The mark is the number beside one star, 16 dp tall, so the
 * star's centre sits 3.17 dp above the baseline.
 */
private val STARS_MARK_DROP = 2.83.dp

/** How far the heart hangs below its line's top: alone it is 12 dp tall, so it hangs 2 dp below the star. */
private val HEART_MARK_DROP = STARS_MARK_DROP + 2.dp

/**
 * The album page's head, stacked and centred so its buttons never move with the title's length: the cover, the title,
 * then the artist and the year with the person's rating after them. When the album holds more than one release, the
 * release shown is a button after the year that opens a sheet of the album's releases, and wraps under the line when
 * the line is long. Under them [actions] supplies Play, or [onShowWhere] opens the device sheet for a release held
 * elsewhere, with its words where Play would stand.
 */
@Composable
fun AndroidAlbumHeader(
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
                // The tile names the button, since the tile shows whether or not the cover's image does.
                modifier =
                    if (opensGallery) {
                        coverSize.clickable(onClick = onShowGallery).semantics { contentDescription = album.title }
                    } else {
                        coverSize
                    },
            )
        },
        byline = {
            Byline(
                detail.album.artistLine,
                detail.album.year,
                detail.shownRelease.name,
                detail.choices,
                shownRating,
                onSelectRelease,
            )
        },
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
 * The head of the page of an album the library lacks, as [AndroidAlbumHeader] draws an album's: the cover a catalog
 * serves at [coverUrl], the title, then the artist and the year. Where Play would stand are the words Not in your
 * library, or once the library holds the album, the button that [onViewInLibrary] runs.
 */
@Composable
fun AndroidLackedAlbumHeader(
    title: String,
    artist: String,
    year: Int?,
    coverUrl: String?,
    onViewInLibrary: (() -> Unit)?,
    modifier: Modifier = Modifier,
) {
    val context = LocalContext.current
    AndroidPageHead(
        title = title,
        picture = {
            ImageSlot(
                content = coverUrl?.let(ImageContent::CatalogCover),
                cornerRadius = ThemeRadius.cover,
                iconPadding = ThemeSpace.page,
                modifier = Modifier.size(HEAD_PICTURE_SIZE),
            )
        },
        byline = {
            ArtistYearAndRating(artist, year?.let(context::yearText)) {
                BridgeAlbumRating.Hidden
            }
        },
        modifier = modifier.countsLayout("AndroidLackedAlbumHeader"),
    ) {
        Box(modifier = Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
            if (onViewInLibrary == null) {
                Text(
                    text = stringResource(R.string.person_item_not_in_library),
                    style = ThemeText.body.style,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            } else {
                AndroidButton(onClick = onViewInLibrary, kind = ButtonKind.TEXT) {
                    Text(stringResource(R.string.view_in_library))
                }
            }
        }
    }
}

/** The artist and the year with the rating after them, and under them, centred, the release's button. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Byline(
    artistLine: BridgeCreditLine,
    year: Int?,
    releaseName: BridgeReleaseName,
    choices: BridgeAlbumReleaseChoices,
    shownRating: () -> BridgeAlbumRating,
    onSelectRelease: (String) -> Unit,
) {
    val context = LocalContext.current
    FlowRow(
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.related, Alignment.CenterHorizontally),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.inline),
        itemVerticalAlignment = Alignment.CenterVertically,
        modifier = Modifier.countsLayout("Byline"),
    ) {
        ArtistYearAndRating(context.creditLineText(artistLine), year?.let(context::yearText), shownRating)
        if (choices.showsReleaseChoices) ReleaseButton(releaseName, choices, onSelectRelease)
    }
}

/** The shown release's name as an outlined button with a down arrow, which opens the sheet of the album's releases. */
@Composable
private fun ReleaseButton(
    releaseName: BridgeReleaseName,
    choices: BridgeAlbumReleaseChoices,
    onSelect: (String) -> Unit,
) {
    val context = LocalContext.current
    var open by remember { mutableStateOf(false) }
    AndroidButton(
        onClick = { open = true },
        kind = ButtonKind.OUTLINED,
        small = true,
        menu = true,
        modifier = Modifier.countsLayout("ReleaseButton"),
    ) {
        Text(releaseName.text(context))
    }
    if (open) {
        AndroidAlbumReleaseSheet(choices, onSelect, onDismiss = { open = false })
    }
}

/** The artist, then the year, with the person's rating as the library's system shows it after them. */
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
    val line = listOfNotNull(artist.ifEmpty { null }, year).joinToString(separator)
    // The board centres the mark on the text's middle, so its foot passes the line's bottom by a little under a
    // point; the mark hangs that far below the line's top and the line grows to hold it.
    Row(verticalAlignment = Alignment.Top, modifier = Modifier.countsLayout("ArtistYearAndRating")) {
        Text(
            text = line,
            style = ThemeText.body.style.copy(lineBreak = LineBreak.Heading),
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
