package fm.bae.app.data

import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.mutableStateOf
import fm.bae.app.BugReports
import fm.bae.fastvalues.LatestSource
import fm.bae.screensubscription.pullEach
import fm.bae.screensubscription.pulled
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.launch
import uniffi.bae_bridge.BridgeLibraryLoading
import uniffi.bae_bridge.BridgeStartWork
import uniffi.bae_bridge_shared.BridgeBootstrapState
import uniffi.bae_bridge_shared.BridgeBootstrapStatus
import uniffi.bae_bridge_shared.BridgeBootstrapStep
import uniffi.bae_bridge_shared.BridgeCancellation
import uniffi.bae_bridge_shared.BridgeOpenProgress

/**
 * One start of the app, or one open of a library, as the app follows it: the bridge's [loading], which the call is
 * handed with its [cancellation], and the steps of the work core says it runs. Make one for each call, and [close] it
 * once the call ends. The steps are pulled in [scope]; a failed pull is a bug, reported to [bugs].
 */
class LibraryLoading(
    val loading: BridgeLibraryLoading,
    val cancellation: BridgeCancellation,
    private val scope: CoroutineScope,
    private val bugs: BugReports,
) : AutoCloseable {
    private val opening = LibraryOpenProgress(loading.opening(), scope, bugs)
    private val setup = LibrarySetupStatus.of(loading.setup(), scope, bugs)
    private val work = loading.subscribeWork().let { pulled(it::next, it::cancel) }
    private val reported = mutableStateOf<BridgeBootstrapState?>(null)

    /** The steps of the open. */
    val openSteps: LatestSource<BridgeOpenProgress> get() = opening.steps

    /** Where finishing a reset or a restore stands, null before its first report. */
    val finishing: State<BridgeBootstrapState?> = reported

    /** The status of [finishing], whose reader runs only when it changes. */
    val finishingStatus: State<BridgeBootstrapStatus?> = derivedStateOf { reported.value?.status }

    /** The counted step that finishing a reset or a restore runs. */
    val finishingSteps: LatestSource<BridgeBootstrapStep> get() = setup.steps

    /**
     * Make [call], handing [onWork] the work it begins with, [first], then each other work core says it runs, in the
     * calling coroutine, until the call answers.
     */
    suspend fun <T> following(
        first: BridgeStartWork,
        onWork: (BridgeStartWork) -> Unit,
        call: suspend () -> T,
    ): T {
        var running = first
        onWork(first)
        return coroutineScope {
            val following =
                listOf(
                    launch {
                        work.pullEach(
                            onValue = { now ->
                                if (now != running) {
                                    running = now
                                    onWork(now)
                                }
                            },
                            onError = { bugs.report("read a library's loading", it) },
                        )
                    },
                    launch { setup.followStates { reported.value = it } },
                )
            try {
                call()
            } finally {
                following.forEach { it.cancel() }
            }
        }
    }

    override fun close() {
        opening.close()
        setup.close()
        // Ends even when the session's scope is closing.
        scope.launch(NonCancellable) { work.cancel() }
        loading.close()
    }
}
