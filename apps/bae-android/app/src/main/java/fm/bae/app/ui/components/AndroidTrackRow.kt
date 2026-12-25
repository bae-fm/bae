package fm.bae.app.ui.components

import android.content.Context
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.traversalIndex
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.creditLineText
import fm.bae.app.durationClockLabel
import fm.bae.app.namesLine
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeRadius
import fm.bae.app.ui.appearance.ThemeSize
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_shared.BridgeCurrentTrackState
import uniffi.bae_bridge_shared.BridgeImageRef
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgeTrackDisplay

/** The position column's least width, which the now-playing icon in the number's place also fits. */
private val positionColumnMinWidth = 40.dp

/** History's time column, a half wider than the position column: the time sits against its end. */
private val timeColumnWidth = positionColumnMinWidth * 1.5f

/**
 * The position column's width: the widest of a release's [positionLabels] in the label's style plus the gap before
 * the title, so no label wraps and every row's title starts at the same x.
 */
@Composable
fun rememberPositionColumnWidth(positionLabels: List<String>): Dp {
    val measurer = rememberTextMeasurer()
    val density = LocalDensity.current
    return remember(positionLabels, measurer, density) {
        val widest =
            positionLabels.maxOfOrNull { label ->
                measurer.measure(label, style = ThemeText.body.style, maxLines = 1, softWrap = false).size.width
            } ?: 0
        maxOf(positionColumnMinWidth, with(density) { widest.toDp() } + ThemeSpace.related)
    }
}

/** What leads a track row: the track's number on the album page, or when the play began in History. */
sealed interface TrackLead {
    /** The track's number, in a column [width] wide that every row of the release shares. */
    data class Position(
        val label: String,
        val width: Dp,
    ) : TrackLead

    /** The time of day a History play began. */
    data class Time(
        val label: String,
    ) : TrackLead
}

/**
 * What a row of a list that draws covers adds: the release's [cover], or the plain tile while the release has none,
 * and, in History, [who] played the track, whose picture ends the row.
 */
data class TrackListing(
    val cover: BridgeImageRef?,
    val who: AvatarFace? = null,
)

/**
 * Whether a track row is the playing track's: [NONE] is any other track, [CURRENT] the track while it is paused and
 * [PLAYING] while it plays or loads. A current track's title is accent, and on a row with a position the number gives
 * way to the play mark while paused and the speaker while it plays.
 */
enum class TrackMark {
    NONE,
    CURRENT,
    PLAYING,
}

/**
 * How a row draws [current], what playback does with the row's track, which the row's read gives. A track that loads
 * draws as playing, as the transport does through a track change.
 */
fun trackMark(current: BridgeCurrentTrackState?): TrackMark =
    when (current) {
        null -> TrackMark.NONE
        BridgeCurrentTrackState.PAUSED -> TrackMark.CURRENT
        BridgeCurrentTrackState.LOADING, BridgeCurrentTrackState.PLAYING -> TrackMark.PLAYING
    }

/**
 * What a track row shows. The album page's row has a position [lead] and no [listing], since the page's header shows
 * the cover; every other list's row has a [listing], and History's a time lead. [line] is the credit line and the
 * album joined by a comma, or null for no line, and [duration] is null while the length is not known.
 */
data class TrackRowData(
    val title: String,
    val line: String?,
    val duration: String?,
    val lead: TrackLead? = null,
    val mark: TrackMark = TrackMark.NONE,
    val listing: TrackListing? = null,
)

/** The line under a track's title in every list but the album page: its credit line and its album joined by a comma. */
fun Context.trackLine(display: BridgeTrackDisplay): String? =
    namesLine(listOf(display.artistLine?.let { creditLineText(it) }, display.albumTitle)).takeIf { it.isNotEmpty() }

/**
 * What a list shows of [track], which every list but the album page gives as every list does: its release cover, its
 * title, its credit line and its album joined by a comma, and its length. [current] marks the playing track, [lead]
 * and [who] are the lead and the listener of the lists that have them.
 */
fun Context.listedTrackRow(
    track: BridgeListedTrack,
    current: BridgeCurrentTrackState?,
    lead: TrackLead? = null,
    who: AvatarFace? = null,
) = TrackRowData(
    title = track.display.title,
    line = trackLine(track.display),
    duration = durationClockLabel(track.durationClock),
    lead = lead,
    mark = trackMark(current),
    listing = TrackListing(track.display.coverImage, who),
)

/**
 * The row every Android track list draws, as the board draws it for each place: [data]'s lead, cover, title and line,
 * the listener and the length. The row has no ⋮ and no drag handle: a long press opens the track's [menu] (a track
 * with none, as a removed one, has none to open), and a tap runs [onClick] when it has one. While the menu is open
 * the row is drawn pressed: the accent tint behind it, 8dp past its contents, so the
 * contents never move. A [reorderable] row is one the person moves by holding it: moving the finger while it holds
 * the row closes the menu and moves the row, which is [dragging] and so raised over the rows on the elevated colour,
 * with a shadow and rounded corners.
 */
@Composable
fun AndroidTrackRow(
    data: TrackRowData,
    menu: TrackMenuActions?,
    modifier: Modifier = Modifier,
    onClick: (() -> Unit)? = null,
    dragging: Boolean = false,
    reorderable: Boolean = false,
) {
    val menuOpen = remember { mutableStateOf(false) }
    AndroidTrackRow(data, menu, menuOpen, { menuOpen.value = it }, modifier, onClick, dragging, reorderable)
}

/**
 * The row with its menu's open state [menuOpen] given and [onMenuOpenChange] told when the row changes it, as the
 * design system's `menu` prop gives it.
 */
@Composable
fun AndroidTrackRow(
    data: TrackRowData,
    menu: TrackMenuActions?,
    menuOpen: State<Boolean>,
    onMenuOpenChange: (Boolean) -> Unit,
    modifier: Modifier = Modifier,
    onClick: (() -> Unit)? = null,
    dragging: Boolean = false,
    reorderable: Boolean = false,
) {
    // A row with a listing is spaced as a list row is; the album page's row is not.
    val listed = data.listing != null
    val inset = if (listed) ThemeSpace.edge else 0.dp
    Box(modifier = Modifier.fillMaxWidth().countsLayout("AndroidTrackRow")) {
        Row(
            modifier =
                Modifier
                    .then(if (dragging && !menuOpen.value) Modifier.lifted() else Modifier)
                    .then(modifier)
                    .fillMaxWidth()
                    // A group of its own, so the lead's traversal index puts it first within its row and not ahead of
                    // the page above the row.
                    .semantics { isTraversalGroup = true }
                    .heldForMenu(menu, onClick, data.title, inset, menuOpen.value, onMenuOpenChange, reorderable)
                    .padding(if (listed) LIST_ROW_PADDING else ALBUM_ROW_PADDING),
            horizontalArrangement = if (listed) Arrangement.spacedBy(ThemeSpace.group) else Arrangement.Start,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            data.lead?.let { AndroidTrackLead(it, mark = if (listed) TrackMark.NONE else data.mark) }
            data.listing?.let { TrackArtwork(it.cover) }
            TrackTexts(data, modifier = Modifier.weight(1f))
            data.listing?.who?.let { Avatar(face = it, size = WHO_PICTURE) }
            data.duration?.let {
                Text(
                    text = it,
                    style = ThemeText.detail.style,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = if (listed) Modifier else Modifier.padding(start = ThemeSpace.related),
                )
            }
        }
        // The anchor spans the row's height so the menu can open below its bottom or above its top.
        menu?.let {
            Box(
                modifier =
                    Modifier
                        .matchParentSize()
                        .wrapContentWidth(Alignment.End)
                        .offset(x = ThemeSpace.related - inset),
            ) {
                AndroidMenu(expanded = menuOpen, onDismissRequest = { onMenuOpenChange(false) }) {
                    TrackMenuItems(it, close = { onMenuOpenChange(false) })
                }
            }
        }
    }
}

/** The raised look of the row under the finger. */
@Composable
private fun Modifier.lifted(): Modifier =
    shadow(DRAG_SHADOW, MaterialTheme.shapes.medium)
        .background(MaterialTheme.colorScheme.surfaceContainerHigh, MaterialTheme.shapes.medium)

@Composable
private fun TrackArtwork(cover: BridgeImageRef?) {
    Artwork(
        cover = cover,
        cornerRadius = ThemeRadius.artwork,
        iconPadding = ThemeSpace.group,
        modifier = Modifier.size(ThemeSize.rowArtwork).countsLayout("TrackArtwork"),
    )
}

/** The title, accent on the current track, and the line under it. */
@Composable
private fun TrackTexts(
    data: TrackRowData,
    modifier: Modifier,
) {
    // One group: a screen reader reads the title and the line under it before the duration beside them.
    Column(modifier = modifier.semantics { isTraversalGroup = true }.countsLayout("TrackTexts")) {
        Text(
            text = data.title,
            style = ThemeText.rowTitle.style,
            color =
                if (data.mark != TrackMark.NONE) {
                    MaterialTheme.colorScheme.primary
                } else {
                    MaterialTheme.colorScheme.onSurface
                },
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
        if (data.line != null) {
            Text(
                text = data.line,
                style = ThemeText.detail.style,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

/**
 * A track row's [lead]: its number, or the accent play glyph or speaker when [mark] says the track is the playing one,
 * or the time a History play began.
 */
@Composable
fun AndroidTrackLead(
    lead: TrackLead,
    mark: TrackMark,
) {
    when (lead) {
        is TrackLead.Time -> {
            Text(
                text = lead.label,
                style = ThemeText.body.style,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                maxLines = 1,
                softWrap = false,
                textAlign = TextAlign.End,
                modifier =
                    Modifier
                        .width(timeColumnWidth)
                        .padding(end = ThemeSpace.related)
                        // A time wider than the column runs into the row's leading padding, as the board draws it.
                        .wrapContentWidth(align = Alignment.End, unbounded = true)
                        .countsLayout("AndroidTrackLead"),
            )
        }

        is TrackLead.Position -> {
            if (mark != TrackMark.NONE) {
                Box(
                    modifier = Modifier.width(lead.width).countsLayout("AndroidTrackLead"),
                    contentAlignment = Alignment.CenterStart,
                ) {
                    Icon(
                        imageVector = if (mark == TrackMark.PLAYING) SymbolIcons.VolumeUp else SymbolIcons.PlayArrow,
                        contentDescription =
                            if (mark == TrackMark.PLAYING) {
                                stringResource(R.string.now_playing)
                            } else {
                                stringResource(R.string.paused)
                            },
                        tint = MaterialTheme.colorScheme.primary,
                        // The lead is a node of its own: the clickable row would merge its name into the row's. It is
                        // read first, ahead of the row's merged words, which the shots' element list needs to list the
                        // image before the title, as the board does. The row is a traversal group, so the index orders
                        // the lead only within its row.
                        modifier = Modifier.semantics(mergeDescendants = true) { traversalIndex = -1f },
                    )
                }
            } else {
                Text(
                    text = lead.label,
                    style = ThemeText.body.style,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    maxLines = 1,
                    softWrap = false,
                    modifier = Modifier.width(lead.width).countsLayout("AndroidTrackLead"),
                )
            }
        }
    }
}

/** The side of the picture of whose a History play is. */
private val WHO_PICTURE = 24.dp

private val DRAG_SHADOW = 6.dp

/** The padding of a listed row: an edge on each side, the related gap above and below. */
private val LIST_ROW_PADDING = PaddingValues(horizontal = ThemeSpace.edge, vertical = ThemeSpace.related)

/** The album page's row pads only above and below, an edge each, which makes it 56dp: the page pads its sides. */
private val ALBUM_ROW_PADDING = PaddingValues(vertical = ThemeSpace.edge)
