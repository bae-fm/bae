package fm.bae.app.ui.albumdetail

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.res.stringResource
import fm.bae.app.OpenLibrary
import fm.bae.app.R
import fm.bae.app.data.LiveQueryState
import fm.bae.app.displayError
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidContentUnavailable
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.retryAction
import fm.bae.app.ui.library.AndroidDetailScreen
import fm.bae.app.ui.playback.AndroidNowPlayingBarContainer
import uniffi.bae_bridge.BridgeAlbum
import uniffi.bae_bridge.BridgePersonLink

/**
 * An album's Details page for the release [releaseId]: the release's facts, catalogs and files, then its credits. It
 * reads them live while it is open, and titles itself with [album], the album the page below it shows.
 */
@Composable
internal fun ReleaseDetailsScreen(
    session: OpenLibrary,
    album: BridgeAlbum,
    releaseId: String,
    onBack: () -> Unit,
    backLabel: String,
    opens: DetailsOpens,
) {
    val store = session.libraryQueries.releaseDetails
    val query by store.state.collectAsState()
    LaunchedEffect(releaseId, session) { store.activate(releaseId) }
    DisposableEffect(releaseId, session) { onDispose { store.deactivate(releaseId) } }

    val failure = (query as? LiveQueryState.Failed)?.error?.let(LocalContext.current::displayError)
    val answered = query as? LiveQueryState.Answered
    AndroidDetailScreen(
        onBack = onBack,
        backLabel = backLabel,
        nowPlayingBar = { AndroidNowPlayingBarContainer(session = session) },
    ) {
        Box(modifier = Modifier.weight(1f).fillMaxWidth()) {
            val details = answered?.value
            when {
                details != null -> {
                    AndroidReleaseDetails(album = album, details = details, opens = opens)
                }

                failure != null -> {
                    AndroidNotice(
                        error = failure,
                        look = NoticeLook.CENTERED,
                        action = failure.retryAction(onClick = store::retry),
                    )
                }

                // The read answered that no such release exists: it was deleted, here or on another device.
                answered != null -> {
                    AndroidContentUnavailable(
                        message = stringResource(R.string.album_not_in_library),
                        modifier = Modifier.align(Alignment.Center).padding(ThemeSpace.page),
                    )
                }
            }
        }
    }
}

/** What a tap on a name, a work or a catalog of Details opens: [openPerson] and [openWork] push a page. */
@Composable
internal fun rememberDetailsOpens(
    openPerson: (BridgePersonLink) -> Unit,
    openWork: (String) -> Unit,
): DetailsOpens {
    val uriHandler = LocalUriHandler.current
    return remember(openPerson, openWork, uriHandler) {
        DetailsOpens(person = openPerson, work = openWork, catalog = { uriHandler.openUri(it.url.toString()) })
    }
}
