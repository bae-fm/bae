package fm.bae.app.ui.library

import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Modifier
import fm.bae.app.R
import fm.bae.app.data.ListPageState
import fm.bae.app.data.collectShownFor
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.components.PageErrorNotice
import fm.bae.app.ui.navigation.PersonSeeAll
import fm.bae.app.ui.rememberKept
import fm.bae.app.ui.rememberScreenRows
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.flow.distinctUntilChanged

/**
 * One section of a person's page, whole: the section's rows in the page's place, titled with the section's name and
 * the person's, read in windows as they scroll on screen. A screen whose person leaves the library says so.
 */
@Composable
fun PersonSeeAllScreen(
    session: OpenLibrary,
    seeAll: PersonSeeAll,
    onBack: () -> Unit,
    backLabel: String,
    opens: PersonOpens,
    modifier: Modifier = Modifier,
) {
    val rows = rememberKept(session, seeAll.request) { session.browserPages.personSection() }
    val personId = seeAll.request.personId
    val person = session.libraryQueries.person.collectShownFor(personId)
    DisposableEffect(personId, session) {
        session.libraryQueries.person.activate(personId)
        onDispose { session.libraryQueries.person.deactivate(personId) }
    }
    val screenRows = rememberScreenRows()
    DisposableEffect(rows, seeAll.request) {
        rows.screenRows = screenRows
        rows.activate(seeAll.request)
        onDispose { rows.deactivate() }
    }
    val listState = rememberLazyListState()
    LaunchedEffect(rows, listState) {
        snapshotFlow {
            val visible = listState.layoutInfo.visibleItemsInfo
            (visible.firstOrNull()?.index ?: 0) to (visible.lastOrNull()?.index ?: 0)
        }.distinctUntilChanged().collect { (first, last) -> rows.reportVisibleRange(first, last) }
    }
    AndroidScreen(
        title = seeAll.title,
        onBack = onBack,
        backLabel = backLabel,
        modifier = modifier.fillMaxSize().countsLayout("PersonSeeAllScreen"),
    ) {
        DetailAnswer(
            query = person,
            loadFailed = R.string.person_load_failed,
            notFound = R.string.person_not_in_library,
            onRetry = session.libraryQueries.person::retry,
        ) {
            val failure = (rows.state as? ListPageState.Failed)?.error
            if (failure != null) {
                PageErrorNotice(failure)
            } else {
                LazyColumn(state = listState, modifier = Modifier.fillMaxSize()) {
                    items(
                        count = rows.totalCount,
                        key = { index -> rows.rowAt(index)?.key ?: "see-all-slot-$index" },
                    ) { index ->
                        rows.rowAt(index)?.let { PersonRowContent(it, opens) }
                    }
                }
            }
        }
    }
}
