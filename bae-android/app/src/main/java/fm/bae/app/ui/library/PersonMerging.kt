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
import fm.bae.app.R
import fm.bae.app.data.ListPageState
import fm.bae.app.data.PersonMergePageStore
import fm.bae.app.data.PersonMergeSearch
import fm.bae.app.displayError
import fm.bae.app.namesLine
import fm.bae.app.session.OpenLibrary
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
import fm.bae.app.ui.components.PageErrorNotice
import fm.bae.app.ui.components.focusOnShow
import fm.bae.app.ui.rememberScreenRows
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.work.countsLayout
import fm.bae.screensubscription.ScreenSubscription
import kotlinx.coroutines.flow.distinctUntilChanged
import uniffi.bae_bridge_people.BridgeKeptName
import uniffi.bae_bridge_people.BridgeMergeCandidate
import uniffi.bae_bridge_people.BridgeMergePreview
import uniffi.bae_bridge_people.BridgeMergeSection
import uniffi.bae_bridge_people.BridgePersonHead
import uniffi.bae_bridge_shared.BridgeException

/** The width the board gives the merge dialog, which holds the preview. */
private val MERGE_DIALOG_WIDTH = 360.dp

/**
 * The screen that finds the person to merge [person] with: a field of what to find, and the people it finds, everyone
 * bae knows but [person], each with the sections its page has. Picking one hands it to [onPick]; back closes the
 * screen. While the field finds anew, the people found last stay until the new ones arrive.
 */
@Composable
internal fun PersonMergeScreen(
    session: OpenLibrary,
    person: BridgePersonHead,
    onPick: (BridgeMergeCandidate) -> Unit,
    modifier: Modifier = Modifier,
    onBack: () -> Unit,
) {
    var text by remember(person.personId) { mutableStateOf("") }
    val found = session.browserPages.personMerge
    val screenRows = rememberScreenRows()
    LaunchedEffect(found, person.personId, text) {
        found.screenRows = screenRows
        found.activate(PersonMergeSearch(person.personId, text))
    }
    DisposableEffect(found) { onDispose(found::deactivate) }
    BackHandler(onBack = onBack)
    PersonMergePage(
        personName = person.name,
        text = text,
        onTextChange = { text = it },
        onBack = onBack,
        modifier = modifier.countsLayout("PersonMergeScreen"),
    ) {
        MergeCandidates(found, onPick)
    }
}

/** The merge screen as it draws: its bar, the field, and under it [found], what the field finds. */
@Composable
fun PersonMergePage(
    personName: String,
    text: String,
    onTextChange: (String) -> Unit,
    onBack: () -> Unit,
    modifier: Modifier = Modifier,
    found: @Composable ColumnScope.() -> Unit,
) {
    AndroidScreen(
        title = stringResource(R.string.artist_merge_title, personName),
        onBack = onBack,
        modifier = modifier.fillMaxSize().countsLayout("PersonMergePage"),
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

/** The people the merge screen's field finds, a window at a time, or the failure of their read. */
@Composable
private fun ColumnScope.MergeCandidates(
    found: PersonMergePageStore,
    onPick: (BridgeMergeCandidate) -> Unit,
) {
    val failure = (found.state as? ListPageState.Failed)?.error
    if (failure != null) {
        PageErrorNotice(failure, modifier = Modifier.countsLayout("MergeCandidates"))
        return
    }
    val listState = rememberLazyListState()
    LaunchedEffect(found, listState) {
        snapshotFlow {
            val visible = listState.layoutInfo.visibleItemsInfo
            (visible.firstOrNull()?.index ?: 0) to (visible.lastOrNull()?.index ?: 0)
        }.distinctUntilChanged().collect { (first, last) -> found.reportVisibleRange(first, last) }
    }
    MergeCandidateRows(
        found.totalCount,
        found::rowAt,
        listState,
        modifier = Modifier.countsLayout("MergeCandidates"),
        onPick = onPick,
    )
}

/** [count] people a merge could take, each drawn from [rowAt] once its row is read, with its page's sections. */
@Composable
fun ColumnScope.MergeCandidateRows(
    count: Int,
    rowAt: (Int) -> BridgeMergeCandidate?,
    listState: LazyListState,
    modifier: Modifier = Modifier,
    onPick: (BridgeMergeCandidate) -> Unit,
) {
    val context = LocalContext.current
    LazyColumn(state = listState, modifier = modifier.weight(1f).fillMaxWidth().countsLayout("MergeCandidateRows")) {
        items(count, key = { index -> rowAt(index)?.found?.artist?.personId ?: "merge-slot-$index" }) { index ->
            rowAt(index)?.let { other ->
                AndroidLibraryRow(
                    title = other.found.artist.name,
                    subtitle = context.namesLine(other.sections.map { context.sectionTitle(it) }),
                    art = other.found.image,
                    missing = other.found.image == null,
                    onClick = { onPick(other) },
                )
            }
        }
    }
}

/**
 * The dialog that shows what the merge of [person] and [other] makes and asks which name the page keeps, [person]'s
 * checked first. Merge hands the choice to [onMerge] and closes the dialog; Cancel closes it.
 */
@Composable
internal fun PersonMergeDialog(
    session: OpenLibrary,
    person: BridgePersonHead,
    other: BridgeMergeCandidate,
    onMerge: (BridgeKeptName) -> Unit,
    onDismiss: () -> Unit,
) {
    var kept by remember(person.personId, other.found.artist.personId) { mutableStateOf(BridgeKeptName.THIS) }
    val read = rememberMergePreview(session, person.personId, other.found.artist.personId)
    AndroidDialog(
        onDismissRequest = onDismiss,
        personMergeParts(
            personName = person.name,
            otherName = other.found.artist.name,
            read = read,
            kept = kept,
            onKeep = { kept = it },
            onMerge = {
                onDismiss()
                onMerge(kept)
            },
            onDismiss = onDismiss,
        ),
        modifier = Modifier.countsLayout("PersonMergeDialog"),
    )
}

/** What the merge dialog's preview read has answered: nothing yet, the preview, or why it failed. */
sealed interface MergePreviewRead {
    data object Waiting : MergePreviewRead

    data class Answered(
        val preview: BridgeMergePreview?,
    ) : MergePreviewRead

    data class Failed(
        val error: BridgeException,
    ) : MergePreviewRead
}

/** The preview of merging the people [firstId] and [secondId], read while the dialog shows. */
@Composable
private fun rememberMergePreview(
    session: OpenLibrary,
    firstId: String,
    secondId: String,
): MergePreviewRead {
    var read by remember(firstId, secondId) { mutableStateOf<MergePreviewRead>(MergePreviewRead.Waiting) }
    val scope = rememberScreenScope()
    DisposableEffect(session, firstId, secondId) {
        val subscription =
            ScreenSubscription(
                session.library.mergePreview(firstId, secondId),
                scope,
                onValue = { read = MergePreviewRead.Answered(it) },
                onError = { read = MergePreviewRead.Failed(it) },
            )
        onDispose { subscription.stop() }
    }
    return read
}

/** What the merge dialog says and offers; the shots draw it in place. */
@Composable
fun personMergeParts(
    personName: String,
    otherName: String,
    read: MergePreviewRead,
    kept: BridgeKeptName,
    onKeep: (BridgeKeptName) -> Unit,
    onMerge: () -> Unit,
    onDismiss: () -> Unit,
): DialogParts =
    DialogParts(
        title = stringResource(R.string.artist_merge_confirm_title, personName, otherName),
        message = stringResource(R.string.artist_merge_confirm_message),
        width = MERGE_DIALOG_WIDTH,
        action = DialogAction(stringResource(R.string.artist_merge_action), onMerge),
        dismiss = DialogAction(stringResource(R.string.cancel), onDismiss),
        content = {
            Column(
                modifier = Modifier.padding(vertical = ThemeSpace.related),
                verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
            ) {
                when (read) {
                    MergePreviewRead.Waiting -> {}

                    is MergePreviewRead.Failed -> {
                        MergePreviewFailure(read.error)
                    }

                    is MergePreviewRead.Answered -> {
                        val keptName = if (kept == BridgeKeptName.THIS) personName else otherName
                        read.preview?.let { MergePreviewOf(it, keptName) }
                    }
                }
                AndroidRadio(personName, kept == BridgeKeptName.THIS, onClick = { onKeep(BridgeKeptName.THIS) })
                AndroidRadio(otherName, kept == BridgeKeptName.OTHER, onClick = { onKeep(BridgeKeptName.OTHER) })
            }
        },
    )

/** The preview card trio for [preview]: the merged page has the sections and picture core gives it. */
@Composable
private fun MergePreviewOf(
    preview: BridgeMergePreview,
    keptName: String,
) {
    val context = LocalContext.current
    val lines = { sections: List<BridgeMergeSection> ->
        sections.map { MergeLine(context.sectionTitle(it.kind), it.count.toInt()) }
    }
    MergePreview(
        first = MergeCardShown(preview.first.head.name, preview.first.head.picture, lines(preview.first.sections)),
        second = MergeCardShown(preview.second.head.name, preview.second.head.picture, lines(preview.second.sections)),
        merged = MergeCardShown(keptName, preview.merged.picture, lines(preview.merged.sections)),
        modifier = Modifier.countsLayout("MergePreviewOf"),
    )
}

/** Why the merge preview could not be read. */
@Composable
private fun MergePreviewFailure(error: BridgeException) {
    LocalContext.current.displayError(error)?.let {
        AndroidNotice(it, look = NoticeLook.QUIET, modifier = Modifier.countsLayout("MergePreviewFailure"))
    }
}
