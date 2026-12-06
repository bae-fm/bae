package fm.bae.app.data

import android.content.Context
import fm.bae.app.ErrorDisplays
import fm.bae.app.R
import fm.bae.screensubscription.PulledSubscription
import kotlinx.coroutines.CoroutineScope
import uniffi.bae_bridge.BridgePlaylistList
import uniffi.bae_bridge.BridgePlaylistSummary

/**
 * A list of playlists read live while a view shows it, whole, since the list is as long as the
 * playlists the household made and is not read in windows: the Playlists view's every playlist, or the
 * sheet's playlists a track can go into. A failure replaces the list until the read answers again, or
 * the failure's retry opens another.
 */
internal class PlaylistListingStore(
    open: () -> PulledSubscription<BridgePlaylistList>,
    private val appContext: Context,
    private val errors: ErrorDisplays,
    scope: CoroutineScope,
) : BrowserPageState {
    private val values = LiveValueStore(open, scope)

    /** The playlists the read last delivered; null until the first and after a failure. */
    val playlists: List<BridgePlaylistSummary>? get() = values.value?.playlists

    override val state: ListPageState
        get() =
            when (val answer = values.read) {
                LiveQueryState.Waiting -> {
                    ListPageState.Waiting
                }

                is LiveQueryState.Failed -> {
                    val headline = appContext.getString(R.string.library_load_failed)
                    ListPageState.Failed(PageError(headline, answer.error, errors, values::retry))
                }

                is LiveQueryState.Answered -> {
                    ListPageState.Counted(answer.value.count.toInt())
                }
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
                        val headline = appContext.getString(R.string.library_load_failed)
                        ListPageState.Failed(PageError(headline, gate.error, errors, canCreate::retry))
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

    fun activate() = values.activate()

    fun deactivate() = values.deactivate()

    /** End the read for every view, as when the library closes. */
    fun end() = values.end()
}
