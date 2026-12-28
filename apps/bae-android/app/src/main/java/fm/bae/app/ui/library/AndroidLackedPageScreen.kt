package fm.bae.app.ui.library

import androidx.annotation.StringRes
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import fm.bae.app.data.DetailQueryStore
import fm.bae.app.data.answer
import fm.bae.app.data.collectShownFor
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.components.AndroidDetailScreen
import fm.bae.app.ui.components.BarSubject
import fm.bae.app.ui.playback.AndroidNowPlayingBarContainer
import fm.bae.app.ui.work.countsLayout

/**
 * The page of an album or a work the library lacks, named by [id], under its bar, as the read of [store] answers.
 * While the page shows, its read has bae read the item from its catalog. [loadFailed] heads a read that failed,
 * [unlisted] says that the catalogs no longer list the item and bae keeps no reading of it, [subject] is what the bar
 * shows of the page, and [content] draws the page.
 */
@Composable
internal fun <Page : Any> AndroidLackedPageScreen(
    session: OpenLibrary,
    store: DetailQueryStore<String, Page>,
    id: String,
    onBack: () -> Unit,
    backLabel: String,
    @StringRes loadFailed: Int,
    @StringRes unlisted: Int,
    subject: (Page) -> BarSubject,
    modifier: Modifier,
    content: @Composable (Page, LazyListState) -> Unit,
) {
    val query = store.collectShownFor(id)
    DisposableEffect(id, session) {
        store.activate(id)
        onDispose { store.deactivate(id) }
    }
    AndroidDetailScreen(
        onBack = onBack,
        backLabel = backLabel,
        nowPlayingBar = { AndroidNowPlayingBarContainer(session = session) },
        barSubject = remember(query) { derivedStateOf { query.value.answer?.let(subject) } },
        modifier = modifier.countsLayout("AndroidLackedPageScreen"),
    ) { listState ->
        DetailAnswer(
            query = query,
            loadFailed = loadFailed,
            notFound = unlisted,
            onRetry = store::retry,
        ) { page ->
            content(page, listState)
        }
    }
}
