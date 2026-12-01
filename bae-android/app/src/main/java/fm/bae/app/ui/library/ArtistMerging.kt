package fm.bae.app.ui.library

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.OpenLibrary
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.data.ArtistMergePageStore
import fm.bae.app.data.ArtistMergeSearch
import fm.bae.app.data.ListPageState
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.AndroidLibraryRow
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidRadio
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.components.AndroidTextField
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.WIDE_DIALOG_WIDTH
import fm.bae.app.ui.components.focusOnShow
import fm.bae.app.ui.components.retryAction
import kotlinx.coroutines.flow.distinctUntilChanged
import uniffi.bae_bridge.BridgeArtistSummary
import uniffi.bae_bridge.BridgeKeptName
import uniffi.bae_bridge.BridgePersonHead

/**
 * The screen that finds the artist to merge [artist] with: a field of what to find, and the artists it finds, every
 * one but [artist]. Picking one hands it to [onPick]; back closes the screen.
 */
@Composable
internal fun ArtistMergeScreen(
    session: OpenLibrary,
    artist: BridgePersonHead,
    onPick: (BridgeArtistSummary) -> Unit,
    onBack: () -> Unit,
) {
    var text by remember(artist.artistId) { mutableStateOf("") }
    val found = session.browserPages.artistMerge
    val screenRows = rememberScreenRows()
    LaunchedEffect(found, artist.artistId, text) {
        found.screenRows = screenRows
        found.activate(ArtistMergeSearch(artist.artistId, text))
    }
    DisposableEffect(found) { onDispose(found::deactivate) }
    BackHandler(onBack = onBack)
    ArtistMergePage(
        artistName = artist.name,
        text = text,
        onTextChange = { text = it },
        onBack = onBack,
    ) {
        MergeCandidates(found, onPick)
    }
}

/** The merge screen as it draws: its bar, the field, and under it [found], what the field finds. */
@Composable
internal fun ArtistMergePage(
    artistName: String,
    text: String,
    onTextChange: (String) -> Unit,
    onBack: () -> Unit,
    found: @Composable ColumnScope.() -> Unit,
) {
    AndroidScreen(
        title = stringResource(R.string.artist_merge_title, artistName),
        onBack = onBack,
        modifier = Modifier.fillMaxSize(),
    ) {
        AndroidTextField(
            value = text,
            onValueChange = onTextChange,
            label = stringResource(R.string.artist_merge_field),
            modifier =
                Modifier
                    .fillMaxWidth()
                    .padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.related)
                    .focusOnShow(),
        )
        found()
    }
}

/** The artists the merge screen's field finds, a window at a time, or the failure of their read. */
@Composable
private fun ColumnScope.MergeCandidates(
    found: ArtistMergePageStore,
    onPick: (BridgeArtistSummary) -> Unit,
) {
    val failure = (found.state as? ListPageState.Failed)?.error
    if (failure != null) {
        AndroidNotice(
            error = failure.error,
            modifier = Modifier.padding(horizontal = ThemeSpace.edge),
            action = failure.error.retryAction(onClick = failure.onRetry),
            look = NoticeLook.QUIET,
        )
        return
    }
    val listState = rememberLazyListState()
    LaunchedEffect(found, listState) {
        snapshotFlow {
            val visible = listState.layoutInfo.visibleItemsInfo
            (visible.firstOrNull()?.index ?: 0) to (visible.lastOrNull()?.index ?: 0)
        }.distinctUntilChanged().collect { (first, last) -> found.reportVisibleRange(first, last) }
    }
    MergeCandidateRows(found.totalCount, found::rowAt, listState, onPick)
}

/** [count] artists a merge could take, each drawn from [rowAt] once its row is read, as the artist list draws it. */
@Composable
internal fun ColumnScope.MergeCandidateRows(
    count: Int,
    rowAt: (Int) -> BridgeArtistSummary?,
    listState: LazyListState,
    onPick: (BridgeArtistSummary) -> Unit,
) {
    val context = LocalContext.current
    LazyColumn(state = listState, modifier = Modifier.weight(1f).fillMaxWidth()) {
        items(count, key = { index -> rowAt(index)?.artistId ?: "merge-slot-$index" }) { index ->
            rowAt(index)?.let { other ->
                AndroidLibraryRow(
                    title = other.name,
                    subtitle = context.coreString(other.countLine),
                    art = other.image,
                    missing = other.image == null,
                    onClick = { onPick(other) },
                )
            }
        }
    }
}

/**
 * The dialog that asks which name the merge of [artist] and [other] keeps, [artist]'s checked first. Merge hands the
 * choice to [onMerge] and closes the dialog; Cancel closes it.
 */
@Composable
internal fun ArtistMergeDialog(
    artist: BridgePersonHead,
    other: BridgeArtistSummary,
    onMerge: (BridgeKeptName) -> Unit,
    onDismiss: () -> Unit,
) {
    var kept by remember(artist.artistId, other.artistId) { mutableStateOf(BridgeKeptName.THIS) }
    AndroidDialog(
        onDismissRequest = onDismiss,
        artistMergeParts(
            artistName = artist.name,
            otherName = other.name,
            kept = kept,
            onKeep = { kept = it },
            onMerge = {
                onDismiss()
                onMerge(kept)
            },
            onDismiss = onDismiss,
        ),
    )
}

/** What the merge dialog says and offers; the shots draw it in place. */
@Composable
internal fun artistMergeParts(
    artistName: String,
    otherName: String,
    kept: BridgeKeptName,
    onKeep: (BridgeKeptName) -> Unit,
    onMerge: () -> Unit,
    onDismiss: () -> Unit,
): DialogParts =
    DialogParts(
        title = stringResource(R.string.artist_merge_confirm_title, artistName, otherName),
        message = stringResource(R.string.artist_merge_confirm_message),
        width = WIDE_DIALOG_WIDTH,
        action = DialogAction(stringResource(R.string.artist_merge_action), onMerge),
        dismiss = DialogAction(stringResource(R.string.cancel), onDismiss),
        content = {
            Column(
                modifier = Modifier.padding(vertical = ThemeSpace.related),
                verticalArrangement = Arrangement.spacedBy(4.dp),
            ) {
                AndroidRadio(artistName, kept == BridgeKeptName.THIS, onClick = { onKeep(BridgeKeptName.THIS) })
                AndroidRadio(otherName, kept == BridgeKeptName.OTHER, onClick = { onKeep(BridgeKeptName.OTHER) })
            }
        },
    )
