package fm.bae.app

import androidx.compose.ui.test.IdlingResource
import fm.bae.app.fakecore.AnswerLine
import fm.bae.screensubscription.AnsweringCall
import fm.bae.screensubscription.OneShotWaits
import fm.bae.screensubscription.UnansweredReads

/** Tracks callers whose one-shot work has yet to answer, including callers sharing the same call. */
internal class FakeCoreWaits : OneShotWaits {
    val core = CoreWaits(reads = UnansweredReads(this))
    private val waiting = mutableListOf<AnsweringCall>()

    val waitingCallerCount: Int @Synchronized get() = waiting.size

    @Synchronized
    fun hasCallerWaitingOutside(owed: Set<AnsweringCall>): Boolean = waiting.any { it !in owed }

    @Synchronized
    override fun started(call: AnsweringCall) {
        waiting.add(call)
    }

    @Synchronized
    override fun finished(call: AnsweringCall) {
        waiting.remove(call)
    }
}

/**
 * An interaction test's wait for a fake core, as the compose rule's idling resource. The rule asks it only once the
 * app has nothing left to compose, lay out or animate. The app has settled when the fake has handed on nothing that the
 * app has yet to take, the app waits for no one-shot call ([CoreWaits]) that runs on work of its own, and the fake owes
 * nothing. While the fake owes a one-shot call's answer, each caller waiting for it waits for the fake. Once the
 * app's work has settled, this hands on the first owed answer. The rule asks again once the app has taken it, so the
 * app takes one answer at a time in the same order in every run.
 *
 * Before it hands on an answer, this calls [onHandOn], and each time the app has settled, [onSettled].
 *
 * A read that waits in the fake for its next value, and a call or an open that waits in it for its answer, keep the
 * app from nothing: the test changes the fake's state, or hands the answer on.
 */
internal class FakeAnswered(
    private val line: AnswerLine,
    private val waits: FakeCoreWaits = FakeCoreWaits(),
    private val onSettled: () -> Unit = {},
    private val onHandOn: () -> Unit = {},
) : IdlingResource {
    override val isIdleNow: Boolean
        get() {
            if (line.hasAnswerOnItsWay || waits.hasCallerWaitingOutside(line.owedAnsweringCalls)) return false
            onHandOn()
            val settled =
                !line.handOn() &&
                    waits.core.lifecycle.running
                        .isEmpty()
            if (settled) onSettled()
            return settled
        }

    override fun getDiagnosticMessageIfBusy(): String =
        "the app waits for the fake core: $line, one-shot callers: ${waits.waitingCallerCount}, " +
            "opens and closes: ${waits.core.lifecycle.running}"
}
