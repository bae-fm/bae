package fm.bae.app

import androidx.compose.ui.test.IdlingResource
import fm.bae.app.ui.work.WorkCounter

/**
 * An interaction test's wait for core, as the compose rule's idling resource: idle once [waits] counts no read
 * unanswered and no call running. The rule's own idle covers the rest of the app's settling: composition, layout,
 * and each motion with an end.
 *
 * It also paces what core sends: [waits] holds each answer and each change that arrives, and the rule, which asks
 * this resource only once the app has nothing left to compose or lay out, has the next one handed on. So the app takes
 * them one at a time, in the order it asked, and does the same work in every run, however its threads are scheduled.
 * It hands on none while the app lists, opens, closes or removes a library: how long such a call takes would otherwise
 * decide whether a value reaches the screen that the call shows before or after that screen first composes.
 */
internal class CoreAnswered(
    private val waits: CoreWaits,
) : IdlingResource {
    init {
        waits.reads.holdAnswers()
    }

    override val isIdleNow: Boolean
        get() {
            val handedOn = waits.lifecycle.running.isEmpty() && waits.reads.releaseAnswer()
            if (handedOn) WorkCounter.running?.handedOnValue()
            return !handedOn && waits.isEmpty
        }

    override fun getDiagnosticMessageIfBusy(): String = "the app waits for core: $waits"
}
