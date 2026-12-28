package fm.bae.app.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.data.ImageContent
import fm.bae.app.namesLine
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.ThemeOpacity
import fm.bae.app.ui.appearance.ThemeRadius
import fm.bae.app.ui.appearance.ThemeSize
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_playlists.BridgePlaylistCover
import uniffi.bae_bridge_shared.BridgeImageRef

/**
 * One row of a library list: the picture [art], the [title], a second line [subtitle] and a [trailing]
 * label at the end, a track's duration. A row with a picture keeps its height when [subtitle] is null or
 * blank, with the title centred, and a row without one is then shorter. A track
 * or a credit has no picture ([noArt]); an artist or composer with none is a plain tile ([missing]).
 * A playlist draws its [playlistCover] where the others draw [art]. A [part] is indented under its
 * group's heading work; a [round] picture is a person's; an [accent] title opens the person's page; an [inset]
 * row, on the composer and work pages, sets its text further in, in a taller row. A row with a [who] names whose
 * it is with that person's picture before the [trailing] label. A
 * row with an [onClick] opens something. A row of an album or work that the library lacks is [notInLibrary]: its
 * picture and words show dimmed, and a screen reader says so after its words. Such an album draws the
 * [catalogCover] that a catalog serves at that address, in place of [art].
 */
@Composable
fun AndroidLibraryRow(
    title: String,
    modifier: Modifier = Modifier,
    subtitle: String? = null,
    trailing: String? = null,
    art: BridgeImageRef? = null,
    playlistCover: BridgePlaylistCover? = null,
    noArt: Boolean = false,
    missing: Boolean = false,
    part: Boolean = false,
    inset: Boolean = false,
    round: Boolean = false,
    accent: Boolean = false,
    who: AvatarFace? = null,
    notInLibrary: Boolean = false,
    catalogCover: String? = null,
    onClick: (() -> Unit)? = null,
) {
    AndroidLibraryRow(
        title = AnnotatedString(title),
        modifier = modifier,
        subtitle = subtitle,
        trailing = trailing,
        art = art,
        playlistCover = playlistCover,
        noArt = noArt,
        missing = missing,
        part = part,
        inset = inset,
        round = round,
        accent = accent,
        who = who,
        notInLibrary = notInLibrary,
        catalogCover = catalogCover,
        onClick = onClick,
    )
}

/** The row as above, with a [title] that has links in it, such as a credit's several names. */
@Composable
fun AndroidLibraryRow(
    title: AnnotatedString,
    modifier: Modifier = Modifier,
    subtitle: String? = null,
    trailing: String? = null,
    art: BridgeImageRef? = null,
    playlistCover: BridgePlaylistCover? = null,
    noArt: Boolean = false,
    missing: Boolean = false,
    part: Boolean = false,
    inset: Boolean = false,
    round: Boolean = false,
    accent: Boolean = false,
    who: AvatarFace? = null,
    notInLibrary: Boolean = false,
    catalogCover: String? = null,
    onClick: (() -> Unit)? = null,
) {
    Row(
        modifier =
            modifier
                .fillMaxWidth()
                .then(rowTap(onClick, notInLibrary))
                .then(if (notInLibrary) spokenNotInLibrary(title.text, subtitle, trailing) else Modifier)
                .padding(start = if (part) ThemeSpace.edge else 0.dp)
                .padding(ROW_PADDING)
                .countsLayout("AndroidLibraryRow"),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (!noArt) {
            RowArt(
                art = art,
                playlistCover = playlistCover,
                catalogCover = catalogCover,
                missing = missing,
                round = round,
                dimmed = notInLibrary,
            )
            Spacer(modifier = Modifier.width(ThemeSpace.group))
        }
        RowWords(
            title = title,
            subtitle = subtitle,
            accent = accent,
            keepsHeight = !noArt,
            modifier =
                Modifier
                    .weight(1f)
                    .then(if (notInLibrary) Modifier.alpha(ThemeOpacity.dimmed) else Modifier)
                    .then(textsInset(inset)),
        )
        if (who != null) {
            Spacer(modifier = Modifier.width(ThemeSpace.group))
            Avatar(face = who, size = WHO_PICTURE)
        }
        if (trailing != null) {
            Spacer(modifier = Modifier.width(ThemeSpace.group))
            Text(
                text = trailing,
                style = ThemeText.detail.style,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
    }
}

/**
 * The tap of a row with an [onClick]. A screen reader reads the row of an album or work that the library lacks as a
 * button.
 */
private fun rowTap(
    onClick: (() -> Unit)?,
    notInLibrary: Boolean,
): Modifier =
    if (onClick != null) {
        Modifier.clickable(role = if (notInLibrary) Role.Button else null, onClick = onClick)
    } else {
        Modifier
    }

/**
 * A row's [title] over its [subtitle]. A row that [keepsHeight] is as tall without a subtitle as with one, with the
 * title centred.
 */
@Composable
private fun RowWords(
    title: AnnotatedString,
    subtitle: String?,
    accent: Boolean,
    keepsHeight: Boolean,
    modifier: Modifier,
) {
    // One traversal group: TalkBack reads the title and subtitle together before the trailing duration.
    Box(
        modifier = modifier.semantics { isTraversalGroup = true }.countsLayout("RowWords"),
        contentAlignment = Alignment.CenterStart,
    ) {
        if (keepsHeight && subtitle.isNullOrBlank()) {
            Column(Modifier.clearAndSetSemantics {}) { RowLinesRoom() }
        }
        Column(Modifier.fillMaxWidth()) {
            Text(
                text = title,
                style = ThemeText.rowTitle.style,
                color = if (accent) MaterialTheme.colorScheme.primary else Color.Unspecified,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            if (!subtitle.isNullOrBlank()) {
                Text(
                    text = subtitle,
                    style = ThemeText.detail.style,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}

/**
 * What a screen reader says for the row of an album or work that the library lacks: the row's words as one, then Not
 * in your library, in place of the words each of its parts would give.
 */
@Composable
private fun spokenNotInLibrary(
    title: String,
    subtitle: String?,
    trailing: String?,
): Modifier {
    val words =
        LocalContext.current.namesLine(
            listOf(title, subtitle, trailing, stringResource(R.string.person_item_not_in_library)),
        )
    return Modifier.clearAndSetSemantics { contentDescription = words }
}

/** The space of a library row not read yet, with a picture, a title and a second line; [inset] as the row's. */
@Composable
fun AndroidLibraryRowPlaceholder(inset: Boolean = false) {
    AndroidPlaceholderRow(
        padding = ROW_PADDING,
        picture = ThemeSize.rowArtwork,
        modifier = Modifier.countsLayout("AndroidLibraryRowPlaceholder"),
        linesModifier = textsInset(inset),
    ) {
        RowLinesRoom()
    }
}

/** The room of a library row's two lines of text, which draws nothing. */
@Composable
private fun RowLinesRoom() {
    PlaceholderLine(ThemeText.rowTitle.style)
    PlaceholderLine(ThemeText.detail.style)
}

/** The padding around a library row. */
private val ROW_PADDING = PaddingValues(horizontal = ThemeSpace.edge, vertical = ThemeSpace.related)

/** The padding that sets an [inset] row's text further in, in a taller row. */
private fun textsInset(inset: Boolean): Modifier =
    if (inset) Modifier.padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.related) else Modifier

/** The side of the picture of whose a row is. */
private val WHO_PICTURE = 24.dp

/** The row's picture, or a plain tile where there is none; [dimmed] for an album or work the library lacks. */
@Composable
private fun RowArt(
    art: BridgeImageRef?,
    playlistCover: BridgePlaylistCover?,
    catalogCover: String?,
    missing: Boolean,
    round: Boolean,
    dimmed: Boolean,
) {
    val tile = Modifier.size(ThemeSize.rowArtwork)
    val corner = if (round) ThemeSize.rowArtwork / 2 else ThemeRadius.artwork
    if (playlistCover != null) {
        PlaylistPicture(
            cover = playlistCover,
            cornerRadius = ThemeRadius.artwork,
            modifier = tile.countsLayout("RowArt"),
        )
    } else if (missing) {
        Box(
            tile
                .clip(RoundedCornerShape(corner))
                .alpha(if (dimmed) ThemeOpacity.dimmed else 1f)
                .background(BaeTheme.surfaces.missingArt)
                .countsLayout("RowArt"),
        )
    } else if (catalogCover != null) {
        ImageSlot(
            content = ImageContent.CatalogCover(catalogCover),
            cornerRadius = corner,
            iconPadding = ThemeSpace.group,
            modifier = tile.countsLayout("RowArt"),
            dimmed = dimmed,
        )
    } else {
        Artwork(
            cover = art,
            cornerRadius = corner,
            iconPadding = ThemeSpace.group,
            modifier = tile.countsLayout("RowArt"),
            dimmed = dimmed,
        )
    }
}
