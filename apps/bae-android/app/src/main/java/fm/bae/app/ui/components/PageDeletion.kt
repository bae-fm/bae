package fm.bae.app.ui.components

import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.ui.Modifier
import fm.bae.app.BaeLogger
import fm.bae.app.DisplayError
import fm.bae.app.ErrorDisplays
import fm.bae.app.performBridgeAction
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch

private val logger = BaeLogger("bae.PageDeletion")

/**
 * Deleting what a page shows: what the open confirmation names, and why the last delete failed.
 * [operation] names the delete in the log. When [delete] succeeds, the holder calls [onDeleted] and
 * the page closes; when it fails, the page stays open and shows the error. A read answers with what
 * a delete leaves before [delete] returns, so the page draws its reads through
 * [rememberHeldWhileDeleting].
 */
class PageDeletion<Target : Any>(
    private val operation: String,
    private val errors: ErrorDisplays,
    private val scope: CoroutineScope,
    private val delete: suspend () -> Unit,
    private val onDeleted: () -> Unit,
) {
    /** What the confirmation names while it is open; null while it is closed. */
    var confirming by mutableStateOf<Target?>(null)
        private set

    var error by mutableStateOf<DisplayError?>(null)
        private set

    /** The deletes that are unanswered or succeeded. */
    private var deletes by mutableIntStateOf(0)

    /** Whether the page keeps what it showed: while a delete is unanswered, and after one succeeded. */
    val holdsPage: Boolean get() = deletes > 0

    /** What copies each of the page's reads, for the page to draw while it is held. */
    private val copies = mutableSetOf<() -> Unit>()

    /** Run [copy] each time a delete starts to hold the page, until the returned function is called. */
    fun copyAsHoldStarts(copy: () -> Unit): () -> Unit {
        copies += copy
        return { copies -= copy }
    }

    /** Show the confirmation, naming [target]. */
    fun ask(target: Target) {
        confirming = target
    }

    /** Close the confirmation without deleting. */
    fun dismiss() {
        confirming = null
    }

    /** Close the confirmation and delete. */
    fun confirm() {
        confirming = null
        error = null
        if (!holdsPage) copies.forEach { it() }
        deletes++
        scope.launch {
            performBridgeAction(logger, operation, errors, { error = it }) {
                var deleted = false
                try {
                    delete()
                    deleted = true
                } finally {
                    if (!deleted) deletes--
                }
                onDeleted()
            }
        }
    }
}

/**
 * Remembers the deletion that [operation] names (such as "delete playlist <id>"), runs [delete] in
 * [scope] when the person confirms, and calls [onDeleted] when it succeeds.
 */
@Composable
fun <Target : Any> rememberPageDeletion(
    errors: ErrorDisplays,
    operation: String,
    scope: CoroutineScope,
    onDeleted: () -> Unit,
    delete: suspend () -> Unit,
): PageDeletion<Target> {
    val leave by rememberUpdatedState(onDeleted)
    return remember(operation, errors, scope) {
        PageDeletion(operation, errors, scope, delete) { leave() }
    }
}

/**
 * What the page draws for [read]: its value, or while [deletion] holds the page, the value it had when
 * the hold began. A change of the answer reruns only what reads the returned state.
 */
@Composable
fun <Value> rememberHeldWhileDeleting(
    deletion: PageDeletion<*>,
    read: State<Value>,
): State<Value> {
    val current by rememberUpdatedState(read)
    // A read that the page first composes while it is held starts from what the read answers then.
    val held = remember(deletion) { mutableStateOf(Snapshot.withoutReadObservation { read.value }) }
    // Copied as the delete starts, whether or not anything on screen has read the value.
    DisposableEffect(deletion) {
        val stop = deletion.copyAsHoldStarts { held.value = current.value }
        onDispose(stop)
    }
    return remember(deletion) {
        derivedStateOf { if (deletion.holdsPage) held.value else current.value }
    }
}

/**
 * Shows why the last delete failed, under the page's bar, and the [dialog] for what the open
 * confirmation names. The dialog's buttons call the two functions it receives: confirm, then dismiss.
 * The two parts read their own state, so a change of one runs only it.
 */
@Composable
fun <Target : Any> PageDeletionShown(
    deletion: PageDeletion<Target>,
    dialog: @Composable (target: Target, onConfirm: () -> Unit, onDismiss: () -> Unit) -> Unit,
) {
    PageDeletionError { deletion.error }
    PageDeletionConfirmation(deletion, dialog)
}

/** The notice under the page's bar that says why the last delete failed, when [error] gives one. */
@Composable
fun PageDeletionError(error: () -> DisplayError?) {
    error()?.let {
        AndroidNotice(
            error = it,
            modifier =
                Modifier
                    // The page's content pads its own top, which leaves the same gap under the notice.
                    .padding(start = ThemeSpace.edge, top = ThemeSpace.edge, end = ThemeSpace.edge)
                    .countsLayout("PageDeletionError"),
        )
    }
}

/** The [dialog] for what the open confirmation names. */
@Composable
private fun <Target : Any> PageDeletionConfirmation(
    deletion: PageDeletion<Target>,
    dialog: @Composable (target: Target, onConfirm: () -> Unit, onDismiss: () -> Unit) -> Unit,
) {
    deletion.confirming?.let { dialog(it, deletion::confirm, deletion::dismiss) }
}
