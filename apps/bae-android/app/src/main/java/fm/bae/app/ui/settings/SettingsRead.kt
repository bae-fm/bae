package fm.bae.app.ui.settings

import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import fm.bae.app.ErrorDisplays
import fm.bae.app.data.LiveValue
import fm.bae.app.data.Shown
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.rememberKept
import fm.bae.app.ui.rememberScreenScope
import fm.bae.screensubscription.PulledSubscription
import fm.bae.screensubscription.pulled
import kotlinx.coroutines.CoroutineScope
import uniffi.bae_bridge_shared.BridgeException

/** One live read while its Settings page shows, with Retry if it fails. */
class SettingsRead<Value>(
    what: String,
    private val errors: ErrorDisplays,
    scope: CoroutineScope,
    kept: MutableState<Shown<Unit, Value>?>,
    subscribe: suspend () -> PulledSubscription<Value>,
) {
    private var failure by mutableStateOf<BridgeException?>(null)
    private val read: KeyedRead<Unit, Value> =
        KeyedRead(
            scope,
            what,
            subscribe = { subscribe() },
            onError = { error -> if (error !is BridgeException.Cancelled) fail(error) },
            onValue = { failure = null },
            kept = kept,
        )

    /** A failed read's last value is no longer known to be current, so a retry doesn't show it. */
    private fun fail(error: BridgeException) {
        read.forget()
        failure = error
    }

    val state: LiveValue<Value>?
        get() {
            val displayedFailure = failure?.let(errors::display)
            return displayedFailure?.let { LiveValue.Failed(it) } ?: read.shown?.let { LiveValue.Current(it.value) }
        }

    val value: Value? get() = (state as? LiveValue.Current)?.value

    fun watch() {
        stop()
        read.show(Unit)
    }

    /** End the read and keep its last value, which shows until the next read returns. */
    fun stop() {
        read.stopReading()
        failure = null
    }
}

@Composable
internal fun rememberLibraryNameRead(session: OpenLibrary) =
    rememberSettingsRead(session, "the library's name") {
        session.appHandle.settingsArea
            .subscribeLibraryName()
            .let { pulled(it::next, it::cancel) }
    }

@Composable
internal fun rememberRatingSystemsRead(session: OpenLibrary) =
    rememberSettingsRead(session, "the library's rating systems") {
        session.appHandle.settingsArea
            .subscribeRatingSystems()
            .let { pulled(it::next, it::cancel) }
    }

@Composable
private fun <Value> rememberSettingsRead(
    session: OpenLibrary,
    what: String,
    subscribe: suspend () -> PulledSubscription<Value>,
): SettingsRead<Value> {
    val scope = rememberScreenScope()
    val kept = rememberKept(session, what) { mutableStateOf<Shown<Unit, Value>?>(null) }
    val read = remember(session, scope, kept) { SettingsRead(what, session.errors, scope, kept, subscribe) }
    DisposableEffect(read) {
        read.watch()
        onDispose(read::stop)
    }
    return read
}
