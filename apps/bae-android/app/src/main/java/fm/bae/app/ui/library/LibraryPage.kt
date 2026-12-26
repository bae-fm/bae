package fm.bae.app.ui.library

import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import fm.bae.app.R
import fm.bae.app.data.AlbumPageStore
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.rememberScreenSlots
import uniffi.bae_bridge_shared.BridgeSortCriterion

/** The library's views, in the order the heading's menu lists them. */
enum class LibraryBrowserMode(
    @StringRes val label: Int,
) {
    ALBUMS(R.string.library_mode_albums),
    ARTISTS(R.string.library_mode_artists),
    COMPOSERS(R.string.library_mode_composers),
}

/** Reports the album grid's parameters to the session-owned page store. The
 * store owns subscriptions, page data, merge, and errors. */
@Composable
internal fun rememberLibraryPage(
    session: OpenLibrary,
    sortCriterion: BridgeSortCriterion,
    groupByArtist: Boolean,
): AlbumPageStore {
    val page = session.browserPages.albums
    val screenSlots = rememberScreenSlots()
    // The list closes only when the screen leaves: another order or grouping opens beside the one the page draws.
    DisposableEffect(page) { onDispose(page::deactivate) }
    LaunchedEffect(page, sortCriterion, groupByArtist) {
        page.screenRows = screenSlots
        page.activate(sortCriterion, groupByArtist)
    }
    return page
}
