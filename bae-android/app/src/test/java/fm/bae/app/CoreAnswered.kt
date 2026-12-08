package fm.bae.app

import androidx.compose.ui.test.IdlingResource

/**
 * An interaction test's wait for core, as the compose rule's idling resource: idle once [waits] counts no read
 * unanswered and no call running. The rule's own idle covers the rest of the app's settling: composition, layout,
 * and each motion with an end.
 */
internal class CoreAnswered(
    private val waits: CoreWaits,
) : IdlingResource {
    override val isIdleNow: Boolean get() = waits.isEmpty

    override fun getDiagnosticMessageIfBusy(): String = "the app waits for core: $waits"
}
