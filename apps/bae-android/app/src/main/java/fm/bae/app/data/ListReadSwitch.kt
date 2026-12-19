package fm.bae.app.data

import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.structuralEqualityPolicy

/** Keeps the visible list while the reads for a new list open. */
class ListReadSwitch<Read : Any>(
    private val stop: (Read) -> Unit,
) {
    private sealed interface State<out Read> {
        data object Inactive : State<Nothing>

        data class Showing<Read>(
            val shown: Read,
        ) : State<Read>

        data class Switching<Read>(
            val shown: Read,
            val pending: Read,
        ) : State<Read>

        /** A stopped list that stays visible until the reads of another open. */
        data class Stopped<Read>(
            val shown: Read,
        ) : State<Read>
    }

    private var state: State<Read> by mutableStateOf(State.Inactive)

    val shown: Read? by derivedStateOf(structuralEqualityPolicy()) {
        when (val current = state) {
            State.Inactive -> null
            is State.Showing -> current.shown
            is State.Switching -> current.shown
            is State.Stopped -> current.shown
        }
    }

    val pending: Read? get() = (state as? State.Switching)?.pending

    /** The list whose reads run: the pending one, else the visible one; none once stopped. */
    val current: Read? get() = if (state is State.Stopped) null else pending ?: shown

    fun contains(read: Read): Boolean = pending === read || shown === read

    fun open(read: Read) {
        val visible = shown
        val replaced = pending
        state = if (visible == null) State.Showing(read) else State.Switching(visible, read)
        replaced?.let(stop)
    }

    /** Reports whether an answer came from the visible list or replaced it. */
    fun answered(
        read: Read,
        ready: Boolean,
    ): Boolean =
        when (val current = state) {
            State.Inactive, is State.Stopped -> {
                false
            }

            is State.Showing -> {
                read === current.shown
            }

            is State.Switching -> {
                when {
                    read === current.shown -> {
                        true
                    }

                    read === current.pending && ready -> {
                        state = State.Showing(read)
                        stop(current.shown)
                        true
                    }

                    else -> {
                        false
                    }
                }
            }
        }

    fun dropPending() {
        val switching = state as? State.Switching ?: return
        state = State.Showing(switching.shown)
        stop(switching.pending)
    }

    /** Stops every read and keeps the visible list. */
    fun stopReading() {
        val visible = shown ?: return
        val replaced = pending
        state = State.Stopped(visible)
        replaced?.let(stop)
        stop(visible)
    }

    fun close() {
        val visible = shown
        val replaced = pending
        state = State.Inactive
        replaced?.let(stop)
        visible?.let(stop)
    }
}
