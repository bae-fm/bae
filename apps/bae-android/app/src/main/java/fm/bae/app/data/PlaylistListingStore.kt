package fm.bae.app.data

import android.content.Context
import fm.bae.app.ErrorDisplays
import fm.bae.app.R
import fm.bae.screensubscription.PulledSubscription
import kotlinx.coroutines.CoroutineScope
import uniffi.bae_bridge_playlists.BridgePlaylistListRow
import uniffi.bae_bridge_shared.BridgeException

/**
 * The Playlists screen reads all its rows and the count separately while it shows. A failure
 * replaces the list until the read answers again, or the failure's retry opens another.
 */
class PlaylistListingStore(
    open: () -> PulledSubscription<List<BridgePlaylistListRow>>,
    openCount: () -> PulledSubscription<ULong>,
    private val appContext: Context,
    private val errors: ErrorDisplays,
    scope: CoroutineScope,
) : BrowserPageState {
    private val values = LiveValueStore(open, scope)
    private val counts = LiveValueStore(openCount, scope)

    /** The rows of the last answer, or null while waiting or after a failure. */
    val playlists: List<BridgePlaylistListRow>? get() = values.value

    override val state: ListPageState
        get() {
            val rows = values.read
            val count = counts.read
            if (rows is LiveQueryState.Failed) return failed(rows.error, values::retry)
            if (count is LiveQueryState.Failed) return failed(count.error, counts::retry)
            if (rows is LiveQueryState.Answered && count is LiveQueryState.Answered) {
                return ListPageState.Counted(count.value.toInt())
            }
            return ListPageState.Waiting
        }

    private fun failed(
        error: BridgeException,
        retry: () -> Unit,
    ): ListPageState.Failed {
        val headline = appContext.getString(R.string.library_load_failed)
        return ListPageState.Failed(PageError(headline, error, errors, retry))
    }

    /**
     * The state of the view that also needs [canCreate], whose answer it waits for and whose failure it shows with
     * Retry in place of the playlists, as the list's own failure.
     */
    fun stateWith(canCreate: LiveValueStore<Boolean>): ListPageState =
        when (val own = state) {
            is ListPageState.Failed -> {
                own
            }

            else -> {
                when (val gate = canCreate.read) {
                    is LiveQueryState.Failed -> {
                        failed(gate.error, canCreate::retry)
                    }

                    LiveQueryState.Waiting -> {
                        ListPageState.Waiting
                    }

                    is LiveQueryState.Answered -> {
                        own
                    }
                }
            }
        }

    fun activate() {
        values.activate()
        counts.activate()
    }

    fun deactivate() {
        values.deactivate()
        counts.deactivate()
    }

    /** End both reads for every view, as when the library closes. */
    fun end() {
        values.end()
        counts.end()
    }
}
