package fm.bae.app.ui.library

import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import fm.bae.app.R
import fm.bae.app.data.ListPageState
import fm.bae.app.data.PersonSectionEnd
import fm.bae.app.data.collectShownFor
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.FollowPageRows
import fm.bae.app.ui.RowsFollowed
import fm.bae.app.ui.components.AndroidDiscogsDataNotice
import fm.bae.app.ui.components.AndroidLibraryRowPlaceholder
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.components.PageErrorNotice
import fm.bae.app.ui.navigation.PersonSeeAll
import fm.bae.app.ui.rememberKept
import fm.bae.app.ui.rememberScreenRows
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_shared.bridgeDiscogsDataNotice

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
    val followed = remember { RowsFollowed() }
    FollowPageRows(rows, listState, followed)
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
                LazyColumn(state = listState, modifier = Modifier.fillMaxSize().then(followed.modifier)) {
                    items(
                        count = rows.positionCount,
                        key = { index -> rows.rowAt(index)?.key ?: "see-all-slot-$index" },
                    ) { index ->
                        val row = rows.rowAt(index)
                        if (row == null) AndroidLibraryRowPlaceholder(inset = true) else PersonRowContent(row, opens)
                    }
                    (rows.sectionEnd as? PersonSectionEnd.Members)?.discogs?.seeAll?.let { page ->
                        item(key = "discogs-notice") {
                            AndroidDiscogsDataNotice(words = bridgeDiscogsDataNotice(), page = page)
                        }
                    }
                }
            }
        }
    }
}
