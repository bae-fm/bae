package fm.bae.app.playback

import fm.bae.app.DisplayError
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

/**
 * The failures of the live reads [BaeCorePlayer] mirrors: playback values, the
 * queue's status, Up Next, and the session's up-next list. Each holds until
 * that read delivers again. While one is set, the player can no longer tell
 * whether what it last showed from that read is current, so the now-playing
 * surfaces, or the queue, show the failure in its place: the queue shows a
 * failure of any queue read.
 */
class PlaybackReadFailures {
    private val _values = MutableStateFlow<DisplayError?>(null)
    val values: StateFlow<DisplayError?> = _values.asStateFlow()

    private var queueStatus: DisplayError? = null
    private var upNext: DisplayError? = null
    private var sessionUpNext: DisplayError? = null
    private val _queue = MutableStateFlow<DisplayError?>(null)
    val queue: StateFlow<DisplayError?> = _queue.asStateFlow()

    fun failValues(error: DisplayError) {
        _values.value = error
    }

    fun failQueueStatus(error: DisplayError) {
        queueStatus = error
        showQueue()
    }

    fun failUpNext(error: DisplayError) {
        upNext = error
        showQueue()
    }

    fun failSessionUpNext(error: DisplayError) {
        sessionUpNext = error
        showQueue()
    }

    internal fun valuesArrived() {
        _values.value = null
    }

    internal fun queueStatusArrived() {
        queueStatus = null
        showQueue()
    }

    internal fun upNextArrived() {
        upNext = null
        showQueue()
    }

    internal fun sessionUpNextArrived() {
        sessionUpNext = null
        showQueue()
    }

    private fun showQueue() {
        _queue.value = queueStatus ?: upNext ?: sessionUpNext
    }
}
