package fm.bae.app.ui.library

import androidx.annotation.StringRes
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import fm.bae.app.R
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.components.AndroidMenuEntry
import fm.bae.app.ui.components.AndroidMenuItem
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_albums.BridgeArtistSortCriterion
import uniffi.bae_bridge_albums.BridgeArtistSortField
import uniffi.bae_bridge_albums.BridgeComposerSortCriterion
import uniffi.bae_bridge_albums.BridgeComposerSortField
import uniffi.bae_bridge_shared.BridgeSortCriterion
import uniffi.bae_bridge_shared.BridgeSortDirection
import uniffi.bae_bridge_shared.BridgeSortField

private val ALBUM_SORT_FIELDS =
    listOf(
        BridgeSortField.TITLE,
        BridgeSortField.ARTIST,
        BridgeSortField.YEAR,
        BridgeSortField.DATE_ADDED,
    )

private val ARTIST_SORT_FIELDS =
    listOf(
        BridgeArtistSortField.NAME,
        BridgeArtistSortField.ALBUM_COUNT,
    )

private val COMPOSER_SORT_FIELDS =
    listOf(
        BridgeComposerSortField.NAME,
        BridgeComposerSortField.WORK_COUNT,
        BridgeComposerSortField.LINKED_RELEASE_COUNT,
    )

@StringRes
private fun BridgeSortField.label(): Int =
    when (this) {
        BridgeSortField.TITLE -> R.string.sort_title
        BridgeSortField.ARTIST -> R.string.sort_artist
        BridgeSortField.YEAR -> R.string.sort_year
        BridgeSortField.DATE_ADDED -> R.string.sort_date_added
    }

@StringRes
private fun BridgeArtistSortField.label(): Int =
    when (this) {
        BridgeArtistSortField.NAME -> R.string.sort_name
        BridgeArtistSortField.ALBUM_COUNT -> R.string.search_section_albums
    }

@StringRes
private fun BridgeComposerSortField.label(): Int =
    when (this) {
        BridgeComposerSortField.NAME -> R.string.sort_name
        BridgeComposerSortField.WORK_COUNT -> R.string.search_section_works
        BridgeComposerSortField.LINKED_RELEASE_COUNT -> R.string.search_section_releases
    }

private fun BridgeSortDirection.reversed(): BridgeSortDirection =
    when (this) {
        BridgeSortDirection.ASCENDING -> BridgeSortDirection.DESCENDING
        BridgeSortDirection.DESCENDING -> BridgeSortDirection.ASCENDING
    }

/** The sort choices of the view on screen; choosing one closes the menu. */
@Composable
internal fun ViewSortItems(
    state: LibraryBrowserState,
    close: () -> Unit,
) {
    when (state.mode) {
        LibraryBrowserMode.ALBUMS -> AlbumSortItems(state, close)
        LibraryBrowserMode.ARTISTS -> ArtistSortItems(state, close)
        LibraryBrowserMode.COMPOSERS -> ComposerSortItems(state, close)
    }
}

/** The albums view's sort choices, then Group by artist. */
@Composable
private fun AlbumSortItems(
    state: LibraryBrowserState,
    close: () -> Unit,
) {
    val criterion = state.sortCriterion
    SortItems(
        fields = ALBUM_SORT_FIELDS,
        label = { it.label() },
        field = criterion.field,
        direction = criterion.direction,
        onChoose = { field ->
            state.sortCriterion = BridgeSortCriterion(field, state.sortCriterion.direction)
            close()
        },
        onReverse = { shown ->
            state.sortCriterion = BridgeSortCriterion(state.sortCriterion.field, shown.reversed())
            close()
        },
    )
    GroupByArtistItem(
        grouped = state.groupAlbumsByArtist,
        onChange = {
            state.groupAlbumsByArtist = it
            close()
        },
    )
}

/** The artists view's sort choices. */
@Composable
private fun ArtistSortItems(
    state: LibraryBrowserState,
    close: () -> Unit,
) {
    val criterion = state.artistSortCriterion
    SortItems(
        fields = ARTIST_SORT_FIELDS,
        label = { it.label() },
        field = criterion.field,
        direction = criterion.direction,
        onChoose = { field ->
            state.artistSortCriterion = BridgeArtistSortCriterion(field, state.artistSortCriterion.direction)
            close()
        },
        onReverse = { shown ->
            state.artistSortCriterion = BridgeArtistSortCriterion(state.artistSortCriterion.field, shown.reversed())
            close()
        },
    )
}

/** The composers view's sort choices. */
@Composable
private fun ComposerSortItems(
    state: LibraryBrowserState,
    close: () -> Unit,
) {
    val criterion = state.composerSortCriterion
    SortItems(
        fields = COMPOSER_SORT_FIELDS,
        label = { it.label() },
        field = criterion.field,
        direction = criterion.direction,
        onChoose = { field ->
            state.composerSortCriterion = BridgeComposerSortCriterion(field, state.composerSortCriterion.direction)
            close()
        },
        onReverse = { shown ->
            state.composerSortCriterion =
                BridgeComposerSortCriterion(state.composerSortCriterion.field, shown.reversed())
            close()
        },
    )
}

/**
 * A view's sort fields, the current one chosen, then the item that reverses the direction it names. [onChoose] reads
 * the view's sort when an item is tapped, and [onReverse] gets the direction the item shows, so a change of the sort
 * runs again only the items whose words or mark it changes.
 */
@Composable
private fun <F> SortItems(
    fields: List<F>,
    label: (F) -> Int,
    field: F,
    direction: BridgeSortDirection,
    onChoose: (F) -> Unit,
    onReverse: (BridgeSortDirection) -> Unit,
) {
    fields.forEach { choice ->
        AndroidMenuItem(
            label = stringResource(label(choice)),
            selected = choice == field,
            onClick = { onChoose(choice) },
        )
    }
    val shown by rememberUpdatedState(direction)
    val reverse by rememberUpdatedState(onReverse)
    val onReverseShown = remember { { reverse(shown) } }
    val directionLabel =
        when (direction) {
            BridgeSortDirection.ASCENDING -> R.string.sort_ascending
            BridgeSortDirection.DESCENDING -> R.string.sort_descending
        }
    AndroidMenuEntry(
        text = { Text(stringResource(directionLabel)) },
        onClick = onReverseShown,
    )
}

/** Group by artist, its check showing whether the grid is grouped. */
@Composable
fun GroupByArtistItem(
    grouped: Boolean,
    onChange: (Boolean) -> Unit,
) {
    // The design draws the item with no toggle state; the item says on or off in words.
    val state = stringResource(if (grouped) R.string.settings_summary_on else R.string.settings_summary_off)
    AndroidMenuEntry(
        text = { Text(stringResource(R.string.group_by_artist)) },
        onClick = { onChange(!grouped) },
        modifier = Modifier.semantics { stateDescription = state }.countsLayout("GroupByArtistItem"),
        trailingIcon = {
            Icon(
                imageVector = SymbolIcons.Check,
                contentDescription = null,
                tint = MaterialTheme.colorScheme.primary,
                modifier = Modifier.alpha(if (grouped) 1f else 0f),
            )
        },
    )
}
