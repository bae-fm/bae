package fm.bae.app.ui.playback

import android.content.Context
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import fm.bae.app.BaeLogger
import fm.bae.app.BugReports
import fm.bae.app.DisplayError
import fm.bae.app.LocalBugReports
import fm.bae.app.coreString
import fm.bae.app.described
import fm.bae.app.displayError
import fm.bae.app.session.OpenLibrary
import fm.bae.app.somethingWentWrong
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.retryAction
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.CancellationException
import uniffi.bae_bridge_shared.BridgeException

private val logger = BaeLogger("bae.QueueFailures")

/**
 * The queue sheet's failures as the person sees them: the last queue command that failed, or bug of the
 * queue's own, shown at the top of the sheet, since the library's banner sits under it.
 */
class QueueFailures(
    private val context: Context,
    private val bugs: BugReports,
) {
    var command by mutableStateOf<DisplayError?>(null)
        private set

    /** Take the shown command failure away. */
    fun dismiss() {
        command = null
    }

    /**
     * Run a queue command and hand back its answer; null when it failed, which is shown, or when the
     * command answered that it moved nothing. A queue command fails only with a typed bridge error, so
     * any other exception is a bug: reported, and shown as "Something went wrong". A success clears the
     * last failure. [about] is what [operation] acts on, such as an id, which only the log has.
     */
    suspend fun <T : Any> answer(
        operation: String,
        about: String? = null,
        action: suspend () -> T?,
    ): T? =
        try {
            action().also { command = null }
        } catch (e: CancellationException) {
            throw e
        } catch (e: BridgeException) {
            logger.error("${described(operation, about)} failed", e)
            command = context.displayError(e)
            null
        } catch (e: Exception) {
            bug(operation, e, about)
            null
        }

    /** Report a bug of the sheet's, and show "Something went wrong" at its top, where the person is looking. */
    fun bug(
        operation: String,
        error: Throwable,
        about: String? = null,
    ) {
        bugs.reportShownInPlace(operation, error, about)
        command = context.somethingWentWrong()
    }
}

@Composable
internal fun rememberQueueFailures(): QueueFailures {
    val context = LocalContext.current
    val bugs = LocalBugReports.current
    return remember { QueueFailures(context, bugs) }
}

/** The last queue command that failed, above the lanes. */
@Composable
internal fun QueueCommandFailure(
    failure: DisplayError,
    onDismiss: () -> Unit,
) {
    AndroidNotice(
        error = failure,
        modifier = Modifier.fillMaxWidth().padding(horizontal = ThemeSpace.edge).countsLayout("QueueCommandFailure"),
        look = NoticeLook.QUIET,
        onDismiss = onDismiss,
    )
}

/**
 * Why the read of the context's tail stopped, centred under its lane, with Details and Retry, which
 * opens it again; nothing while it reads. Rows past the first window stay placeholders until it does.
 */
@Composable
internal fun UpcomingFailureNotice(session: OpenLibrary) {
    val playback = session.playback
    val failure by playback.upcoming.failure
        .collectAsState()
    val context = LocalContext.current
    val shown = failure?.let { context.displayError(it) } ?: return
    UpcomingFailure(
        shown,
        onRetry = { playback.upcoming.retry() },
        modifier = Modifier.countsLayout("UpcomingFailureNotice"),
    )
}

/** The notice for the read of the context's tail that stopped with [shown]. */
@Composable
fun UpcomingFailure(
    shown: DisplayError,
    onRetry: () -> Unit,
    modifier: Modifier = Modifier,
) {
    AndroidNotice(
        title = LocalContext.current.coreString("ui.queue.upcoming_failed"),
        advice = null,
        error = shown,
        modifier =
            modifier
                .padding(horizontal = ThemeSpace.group, vertical = ThemeSpace.related)
                .countsLayout("UpcomingFailure"),
        look = NoticeLook.CENTERED,
        action = shown.retryAction(onClick = onRetry),
    )
}
