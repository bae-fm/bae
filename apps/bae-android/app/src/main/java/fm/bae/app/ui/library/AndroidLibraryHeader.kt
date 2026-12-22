package fm.bae.app.ui.library

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.ScrollableState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.grid.LazyGridState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.takeOrElse
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.text
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.drawText
import androidx.compose.ui.text.lerp
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.constrainHeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.lerp
import androidx.compose.ui.unit.offset
import fm.bae.app.R
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeIcon
import fm.bae.app.ui.appearance.ThemeRadius
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidIconButton
import fm.bae.app.ui.components.AndroidMenu
import fm.bae.app.ui.components.AndroidMenuItem
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.flow.collectLatest
import kotlin.math.roundToInt

/** The header's menus; one is open at a time. */
enum class LibraryHeaderMenu {
    /** The heading's own menu, switching between the library's views. */
    VIEWS,

    /** The ⋮ menu: the view's sort and Shuffle library. */
    MORE,

    /** The person's menu, under their picture. */
    PERSON,
}

/** How far the list scrolls while the heading shrinks from full size into the slim bar, as on macOS. */
private val COLLAPSE_DISTANCE = 64.dp

/** How long the heading takes to follow the scroll, as on macOS. */
private const val COLLAPSE_ANIMATION_MILLIS = 150

/**
 * How far the heading has collapsed at a scroll position: 0 at the top of the
 * list, following the scroll to 1 over [distance], and 1 past the first item.
 * Once the scroll stops part way, the heading takes the nearer end, so it never
 * rests half-size; the next scroll follows the position again.
 */
fun headingCollapse(
    firstIndex: Int,
    firstOffset: Int,
    distance: Float,
    scrolling: Boolean,
): Float {
    val position = if (firstIndex > 0) 1f else (firstOffset / distance).coerceIn(0f, 1f)
    return if (scrolling) position else position.roundToInt().toFloat()
}

@Composable
internal fun rememberHeadingCollapse(grid: LazyGridState): State<Float> =
    rememberHeadingCollapse(grid, { grid.firstVisibleItemIndex }, { grid.firstVisibleItemScrollOffset })

@Composable
internal fun rememberHeadingCollapse(list: LazyListState): State<Float> =
    rememberHeadingCollapse(list, { list.firstVisibleItemIndex }, { list.firstVisibleItemScrollOffset })

@Composable
private fun rememberHeadingCollapse(
    scroll: ScrollableState,
    firstIndex: () -> Int,
    firstOffset: () -> Int,
): State<Float> {
    val distance = with(LocalDensity.current) { COLLAPSE_DISTANCE.toPx() }
    val target =
        remember(scroll, distance) {
            { headingCollapse(firstIndex(), firstOffset(), distance, scroll.isScrollInProgress) }
        }
    // The animation follows the target from an effect, never by a read of it here, so that a scroll runs no composable.
    val collapse = remember(scroll, distance) { Animatable(Snapshot.withoutReadObservation(target)) }
    LaunchedEffect(collapse) {
        snapshotFlow(target).collectLatest { collapse.animateTo(it, tween(COLLAPSE_ANIMATION_MILLIS)) }
    }
    return collapse.asState()
}

/**
 * The library home's header: the view's name as the page's heading, whose menu
 * switches views, and the actions at its end, the last of them the [person]'s picture and menu. It shrinks from the
 * full heading at the top of the list into a slim bar by [collapse], 0 to 1. The collapse changes on every frame
 * of a scroll, so it is read in layout and drawing, never in this composable's body.
 */
@Composable
fun AndroidLibraryHeader(
    state: LibraryBrowserState,
    collapse: () -> Float,
    onShuffleLibrary: () -> Unit,
    onLibraries: () -> Unit,
    syncActivity: @Composable () -> Unit,
    person: @Composable () -> Unit,
) {
    val background = MaterialTheme.colorScheme.background
    val collapsed = MaterialTheme.colorScheme.surface
    Row(
        modifier =
            Modifier
                .fillMaxWidth()
                .drawBehind { drawRect(lerp(background, collapsed, collapse())) }
                .padding(start = ThemeSpace.edge, end = ThemeSpace.inline)
                .collapsingVerticalPadding(collapse)
                .countsLayout("AndroidLibraryHeader"),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        LibraryViewHeading(state = state, collapse = collapse, modifier = Modifier.weight(1f))
        AndroidIconButton(SymbolIcons.Search, stringResource(R.string.search), onClick = { state.searchOpen = true })
        syncActivity()
        AndroidLibraryMoreMenu(state = state, onShuffleLibrary = onShuffleLibrary, onLibraries = onLibraries)
        person()
    }
}

/** Padding above and below that grows from the full heading's to the slim bar's as [collapse] goes from 0 to 1. */
private fun Modifier.collapsingVerticalPadding(collapse: () -> Float): Modifier =
    layout { measurable, constraints ->
        val progress = collapse()
        val top = lerp(ThemeSpace.related, ThemeSpace.inline, progress).roundToPx()
        val bottom = lerp(0.dp, ThemeSpace.inline, progress).roundToPx()
        val placeable = measurable.measure(constraints.offset(vertical = -(top + bottom)))
        layout(placeable.width, constraints.constrainHeight(placeable.height + top + bottom)) {
            placeable.place(0, top)
        }
    }

/** A square of [from] at 0 [collapse] and [to] at 1, whose size the layout reads. */
private fun Modifier.collapsingSize(
    collapse: () -> Float,
    from: Dp,
    to: Dp,
): Modifier =
    layout { measurable, constraints ->
        val side = lerp(from, to, collapse()).roundToPx()
        val placeable =
            measurable.measure(
                Constraints.fixed(
                    side.coerceIn(constraints.minWidth, constraints.maxWidth),
                    side.coerceIn(constraints.minHeight, constraints.maxHeight),
                ),
            )
        layout(placeable.width, placeable.height) { placeable.place(0, 0) }
    }

/**
 * The view's name, in the type that goes from the full heading's to the slim bar's with [collapse]. The type is
 * measured in layout and drawn in drawing, so no frame of the collapse composes.
 */
@Composable
private fun CollapsingTitle(
    text: String,
    collapse: () -> Float,
    modifier: Modifier,
) {
    val full = ThemeText.display.style
    val slim = ThemeText.title.style
    val contentColor = LocalContentColor.current
    val measurer = rememberTextMeasurer()

    fun measured(
        progress: Float,
        maxWidth: Int,
    ) = measurer.measure(
        text = text,
        style = lerp(full, slim, progress).let { it.copy(color = it.color.takeOrElse { contentColor }) },
        overflow = TextOverflow.Ellipsis,
        maxLines = 1,
        constraints = Constraints(maxWidth = maxWidth),
    )
    Spacer(
        modifier =
            modifier
                .semantics { this.text = AnnotatedString(text) }
                .layout { measurable, constraints ->
                    val result = measured(collapse(), constraints.maxWidth)
                    val width = result.size.width.coerceIn(constraints.minWidth, constraints.maxWidth)
                    val height = result.size.height.coerceIn(constraints.minHeight, constraints.maxHeight)
                    // The drawing below belongs to what this modifier measures, so it is measured and placed.
                    val placeable = measurable.measure(Constraints.fixed(width, height))
                    layout(width, height) { placeable.place(0, 0) }
                }.drawBehind { drawText(measured(collapse(), size.width.roundToInt())) }
                .countsLayout("CollapsingTitle"),
    )
}

/** The view's name and the chevron that says it opens a menu of the views. */
@Composable
private fun LibraryViewHeading(
    state: LibraryBrowserState,
    collapse: () -> Float,
    modifier: Modifier,
) {
    Box(modifier = modifier.countsLayout("LibraryViewHeading")) {
        Row(
            modifier =
                Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(ThemeRadius.control))
                    .clickable(
                        onClickLabel = stringResource(R.string.library_switch_view),
                        role = Role.Button,
                    ) { state.open(LibraryHeaderMenu.VIEWS) }
                    .semantics { heading() },
            verticalAlignment = Alignment.CenterVertically,
        ) {
            CollapsingTitle(
                text = stringResource(state.mode.label),
                collapse = collapse,
                modifier = Modifier.weight(1f, fill = false),
            )
            Spacer(modifier = Modifier.width(ThemeSpace.compact))
            Icon(
                imageVector = SymbolIcons.KeyboardArrowDown,
                contentDescription = null,
                tint = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.collapsingSize(collapse, ThemeIcon.medium, ThemeIcon.small),
            )
        }
        AndroidMenu(
            expanded = state.openState(LibraryHeaderMenu.VIEWS),
            onDismissRequest = state::closeMenu,
        ) {
            AndroidLibraryViewMenu(state)
        }
    }
}

/**
 * The heading's menu: the library's views, the one on screen chosen. Its own
 * composable so a screenshot scene can show the menu's contents, which
 * layoutlib can't draw in the menu's popup.
 */
@Composable
fun AndroidLibraryViewMenu(state: LibraryBrowserState) {
    LibraryBrowserMode.entries.forEach { mode ->
        AndroidMenuItem(
            label = stringResource(mode.label),
            selected = mode == state.mode,
            onClick = {
                state.mode = mode
                state.closeMenu()
            },
        )
    }
}
