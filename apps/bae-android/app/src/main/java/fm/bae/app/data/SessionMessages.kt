package fm.bae.app.data

import fm.bae.app.BaeLogger
import fm.bae.app.CoroutineAbout
import fm.bae.app.DisplayError
import fm.bae.app.ErrorDisplays
import fm.bae.app.described
import fm.bae.app.performBridgeAction
import kotlinx.coroutines.CoroutineName
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.receiveAsFlow
import kotlinx.coroutines.launch
import uniffi.bae_bridge_shared.BridgePlayOutcome
import uniffi.bae_bridge_sync.BridgeSyncRetryOutcome

private val logger = BaeLogger("bae.SessionMessages")

private const val RETRY_SYNC = "retry sync"

/**
 * One snackbar's worth: what failed, and, for something the person did whose
 * failure core doesn't rule a retry out for, the Retry that runs it again.
 * Without [retry] the snackbar only dismisses.
 */
data class SessionMessage(
    val error: DisplayError,
    val retry: (() -> Unit)?,
)

/**
 * The open library's snackbar messages, shown on whatever screen of the
 * library is showing: failures of what the person did, with Retry, and
 * failures core reports that have no screen of their own, to dismiss.
 * Messages wait here until the snackbar host takes them, so one sent while no
 * screen shows is shown once one does.
 */
class SessionMessages(
    /**
     * The session's scope, so an action and its Retry outlive the screen they
     * started on; its bug handler reports what isn't an expected failure.
     */
    private val scope: CoroutineScope,
    private val errors: ErrorDisplays,
) {
    private val channel = Channel<SessionMessage>(Channel.UNLIMITED)

    val messages: Flow<SessionMessage> = channel.receiveAsFlow()

    /**
     * A failure core reported with no screen of its own, shown until
     * dismissed. Null is core saying there is nothing to show — a
     * cancellation — so nothing shows.
     */
    fun show(error: DisplayError?) {
        if (error == null) {
            logger.debug("a failure with nothing to show (a cancellation) was not shown")
            return
        }
        channel.trySend(SessionMessage(error, retry = null))
    }

    /**
     * Run [action], something the person did, in the session. Its failure
     * shows as a snackbar whose Retry runs it again, unless core says
     * retrying can't get past it. [operation] is text from the code, which a
     * bug's event names; [about] is what it acts on, such as an id, which only
     * the log has.
     */
    fun perform(
        operation: String,
        about: String? = null,
        action: suspend () -> Unit,
    ) {
        launchAction(operation, about, action)
    }

    /**
     * Run [action] in the session as [perform] does, and return once the action finishes, so a control can keep
     * showing the person's change until then. Leaving the screen that waits does not stop the action.
     */
    suspend fun performAndWait(
        operation: String,
        about: String? = null,
        action: suspend () -> Unit,
    ) {
        launchAction(operation, about, action).join()
    }

    private fun launchAction(
        operation: String,
        about: String?,
        action: suspend () -> Unit,
    ): Job =
        // A failure that isn't a typed bridge error is a bug, for the scope's handler.
        scope.launch(CoroutineName(operation) + CoroutineAbout(about)) {
            val named = described(operation, about)
            performBridgeAction(logger, named, errors, { shown ->
                if (shown == null) {
                    logger.debug("$named was cancelled; nothing to show")
                } else {
                    val retry = if (shown.offersRetry) ({ perform(operation, about, action) }) else null
                    channel.trySend(SessionMessage(shown, retry))
                }
            }, action)
        }

    /**
     * Run [play], something the person played, in the session. What it did
     * shows as a snackbar when it has a line (nothing to play, the start track
     * gone, what it left out); its failure shows with Retry.
     */
    fun play(
        operation: String,
        about: String? = null,
        play: suspend () -> BridgePlayOutcome,
    ) {
        perform(operation, about) { show(errors.display(play())) }
    }

    /**
     * The person's retry: every ordinary wait ends and sync runs now.
     * Returns once the first pass after it ends, so a pull-to-refresh
     * spinner stays until then. A retry that didn't sync shows as a snackbar
     * whose Retry asks again.
     */
    suspend fun retrySync(retry: suspend () -> BridgeSyncRetryOutcome) {
        performBridgeAction(logger, RETRY_SYNC, errors, { shown -> showRetry(shown, retry) }) {
            showRetry(errors.display(retry()), retry)
        }
    }

    /** [retrySync] in the session, for a control with no spinner of its own. */
    fun startRetrySync(retry: suspend () -> BridgeSyncRetryOutcome) {
        scope.launch(CoroutineName(RETRY_SYNC)) { retrySync(retry) }
    }

    /** Null is a retry that synced, or a cancellation: nothing shows. */
    private fun showRetry(
        shown: DisplayError?,
        retry: suspend () -> BridgeSyncRetryOutcome,
    ) {
        if (shown != null) {
            val again = if (shown.offersRetry) ({ startRetrySync(retry) }) else null
            channel.trySend(SessionMessage(shown, again))
        }
    }
}
