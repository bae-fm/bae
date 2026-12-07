package fm.bae.app.ui.library

import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.components.AndroidIconButton
import fm.bae.app.ui.components.AndroidMenu
import fm.bae.app.ui.components.AndroidMenuAction
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge.BridgeMergeCandidate

/** What the artist page opens over itself, or in its place: nothing, or one step of an edit or a merge. */
internal sealed interface ArtistTask {
    data object None : ArtistTask

    /** The person editor, in place of the page. */
    data object Editing : ArtistTask

    /** The screen that finds the other artist of a merge. */
    data object PickingMerge : ArtistTask

    /** The dialog that asks which name the merge of the page's artist and [other] keeps. */
    data class ConfirmingMerge(
        val other: BridgeMergeCandidate,
    ) : ArtistTask
}

/** The ⋮ button of the artist page's bar, which opens the page's menu. */
@Composable
internal fun ArtistOptionsMenu(
    onEdit: () -> Unit,
    onMerge: () -> Unit,
) {
    var expanded by remember { mutableStateOf(false) }
    Box(modifier = Modifier.countsLayout("ArtistOptionsMenu")) {
        AndroidIconButton(SymbolIcons.MoreVert, stringResource(R.string.artist_options), onClick = { expanded = true })
        AndroidMenu(expanded = expanded, onDismissRequest = { expanded = false }) {
            ArtistMenuItems(onEdit = onEdit, onMerge = onMerge, close = { expanded = false })
        }
    }
}

/** The artist page's menu: Edit artist and Merge artist. The shots draw it open. */
@Composable
internal fun ArtistMenuItems(
    onEdit: () -> Unit,
    onMerge: () -> Unit,
    close: () -> Unit,
) {
    AndroidMenuAction(stringResource(R.string.artist_edit), close, onEdit)
    AndroidMenuAction(stringResource(R.string.artist_merge), close, onMerge)
}
