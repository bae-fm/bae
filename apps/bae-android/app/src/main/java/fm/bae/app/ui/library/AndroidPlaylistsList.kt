package fm.bae.app.ui.library

import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.work.countsLayout

/** The playlists screen: every playlist this device holds, each opening its page, and New playlist. */
@Composable
fun AndroidPlaylistsList(
    session: OpenLibrary,
    onBack: () -> Unit,
    backLabel: String,
    modifier: Modifier = Modifier,
    onSelectPlaylist: (String) -> Unit,
) {
    AndroidScreen(
        title = stringResource(R.string.library_mode_playlists),
        onBack = onBack,
        backLabel = backLabel,
        modifier = modifier.fillMaxSize().countsLayout("AndroidPlaylistsList"),
    ) {
        PlaylistListContent(
            session = session,
            page = rememberPlaylistListing(session),
            listState = rememberLazyListState(),
            onSelectPlaylist = onSelectPlaylist,
        )
    }
}
