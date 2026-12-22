package fm.bae.app.ui.library

import androidx.compose.foundation.layout.Box
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.components.AndroidIconButton
import fm.bae.app.ui.components.AndroidMenu
import fm.bae.app.ui.components.AndroidMenuDivider
import fm.bae.app.ui.components.AndroidMenuEntry
import fm.bae.app.ui.components.AndroidMenuHeading
import fm.bae.app.ui.work.countsLayout

/**
 * The header's ⋮ and its menu: the view's sort choices under "Sort by" (the
 * albums view's with Group by artist), then Shuffle library and Libraries.
 */
@Composable
internal fun AndroidLibraryMoreMenu(
    state: LibraryBrowserState,
    onShuffleLibrary: () -> Unit,
    onLibraries: () -> Unit,
) {
    val close = { state.closeMenu() }
    Box(modifier = Modifier.countsLayout("AndroidLibraryMoreMenu")) {
        AndroidIconButton(
            SymbolIcons.MoreVert,
            stringResource(R.string.more_options),
            onClick = { state.open(LibraryHeaderMenu.MORE) },
        )
        AndroidMenu(expanded = state.openState(LibraryHeaderMenu.MORE), onDismissRequest = close) {
            LibraryMoreMenuItems(state = state, onShuffleLibrary = onShuffleLibrary, onLibraries = onLibraries)
        }
    }
}

/**
 * What the ⋮ menu holds; each choice closes the menu. Its own composable so a
 * screenshot scene can show the menu's contents, which layoutlib can't draw in
 * the menu's popup.
 */
@Composable
fun LibraryMoreMenuItems(
    state: LibraryBrowserState,
    onShuffleLibrary: () -> Unit,
    onLibraries: () -> Unit,
) {
    val close = { state.closeMenu() }
    AndroidMenuHeading(stringResource(R.string.sort_by))
    ViewSortItems(state = state, close = close)
    AndroidMenuDivider()
    AndroidMenuEntry(
        text = { Text(stringResource(R.string.shuffle_library)) },
        onClick = {
            close()
            onShuffleLibrary()
        },
    )
    AndroidMenuEntry(
        text = { Text(stringResource(R.string.libraries_title)) },
        onClick = {
            close()
            onLibraries()
        },
    )
}
