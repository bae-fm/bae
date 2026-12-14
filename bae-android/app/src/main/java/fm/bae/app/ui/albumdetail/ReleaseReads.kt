package fm.bae.app.ui.albumdetail

import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import fm.bae.app.data.LiveQueryState
import fm.bae.app.data.at
import fm.bae.app.displayError
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.retryAction
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_albums.BridgeReleaseDetails
import uniffi.bae_bridge_albums.BridgeReleaseStorageBand
import uniffi.bae_bridge_shared.BridgeException

/** The reads of the release [releaseId] that run beside the page's own while the page shows it. */
@Composable
internal fun releaseReads(
    session: OpenLibrary,
    releaseId: String?,
): ReleaseReads {
    val queries = session.libraryQueries
    val storage = releaseStorage(session, releaseId)
    val details = releaseDetails(session, releaseId)
    // Kept while the reads stay the same, so what takes them runs again only for an answer it reads.
    return remember(storage, details) {
        ReleaseReads(
            StorageRead(storage, queries.releaseStorage::retry),
            DetailsRead(details, queries.releaseDetails::retry),
        )
    }
}

/** The live reads the page runs for the release it shows, beside the page's own. */
class ReleaseReads(
    val storage: StorageRead,
    val details: DetailsRead,
)

/** The live read of the shown release's storage, and what retries it after it fails. */
class StorageRead(
    val state: State<LiveQueryState<BridgeReleaseStorageBand>>,
    val retry: () -> Unit,
)

/**
 * The read of the storage of the release [releaseId], live while the page shows it: it waits until it answers for
 * that release.
 */
@Composable
private fun releaseStorage(
    session: OpenLibrary,
    releaseId: String?,
): State<LiveQueryState<BridgeReleaseStorageBand>> {
    val store = session.libraryQueries.releaseStorage
    val query = store.state.collectAsState()
    if (releaseId != null) {
        LaunchedEffect(releaseId, session) { store.activate(releaseId) }
        DisposableEffect(releaseId, session) { onDispose { store.deactivate(releaseId) } }
    }
    return remember(query, releaseId) {
        derivedStateOf {
            when (val state = query.value) {
                is LiveQueryState.Answered -> {
                    releaseId
                        ?.let { state.value.at(it) }
                        ?.let { LiveQueryState.Answered(it) }
                        ?: LiveQueryState.Waiting
                }

                is LiveQueryState.Failed -> {
                    state
                }

                LiveQueryState.Waiting -> {
                    LiveQueryState.Waiting
                }
            }
        }
    }
}

/** The live read of the shown release's details, and what retries it after it fails. */
class DetailsRead(
    val state: State<LiveQueryState<BridgeReleaseDetails?>>,
    val retry: () -> Unit,
)

/**
 * The read of the details of the release [releaseId], live while the page shows it: it waits until it answers for
 * that release, and a release it finds no details for answers null.
 */
@Composable
private fun releaseDetails(
    session: OpenLibrary,
    releaseId: String?,
): State<LiveQueryState<BridgeReleaseDetails?>> {
    val store = session.libraryQueries.releaseDetails
    val query = store.state.collectAsState()
    if (releaseId != null) {
        LaunchedEffect(releaseId, session) { store.activate(releaseId) }
        DisposableEffect(releaseId, session) { onDispose { store.deactivate(releaseId) } }
    }
    // Read where the details draw, so a new answer redraws that block and not the page.
    return remember(query, releaseId) {
        derivedStateOf {
            val state = query.value
            val details = (state as? LiveQueryState.Answered)?.value
            if (details != null && details.releaseId != releaseId) {
                LiveQueryState.Waiting
            } else {
                state
            }
        }
    }
}

/** A read of the shown release that failed: why, with Retry. */
@Composable
internal fun ReadFailure(
    error: BridgeException,
    retry: () -> Unit,
    modifier: Modifier = Modifier,
) {
    LocalContext.current.displayError(error)?.let { shown ->
        AndroidNotice(
            error = shown,
            modifier = modifier.padding(ThemeSpace.edge).countsLayout("ReadFailure"),
            action = shown.retryAction(onClick = retry),
        )
    }
}
