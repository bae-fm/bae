package fm.bae.app

import androidx.compose.ui.test.IdlingResource
import fm.bae.app.fakecore.AnswerLine
import fm.bae.app.ui.work.WorkCounter

/**
 * An interaction test's wait for a fake core, as the compose rule's idling resource. The rule asks it only once the
 * app has nothing left to compose, lay out or animate. The app has settled when the fake has handed on nothing that the
 * app has yet to take, the app waits for no one-shot call ([CoreWaits]) that runs on work of its own, and the fake owes
 * nothing. A one-shot call that wraps a call the fake owes waits for the fake, not for work of the app's own, so the
 * calls the fake owes inside such a one-shot call are not counted against the app, and a call it owes outside one is
 * counted nowhere in those waits. When the answers the fake owes are all that is left, this hands
 * on the one that comes first, and the rule asks again once the app has taken it. So the app takes one answer at a time,
 * in the same order in every run.
 *
 * A read that waits in the fake for its next value, and a call or an open that waits in it for its answer, keep the
 * app from nothing: the test changes the fake's state, or hands the answer on.
 */
internal class FakeAnswered(
    private val line: AnswerLine,
    private val waits: CoreWaits,
) : IdlingResource {
    override val isIdleNow: Boolean
        get() {
            if (line.hasAnswerOnItsWay || waits.reads.unansweredCalls > line.owedWhileAnswering) return false
            if (line.isOwing) {
                line.handOn()
                WorkCounter.running?.handedOnValue()
                return false
            }
            return waits.lifecycle.running.isEmpty()
        }

    override fun getDiagnosticMessageIfBusy(): String =
        "the app waits for the fake core: $line, one-shot calls: ${waits.reads.unansweredCalls}, " +
            "opens and closes: ${waits.lifecycle.running}"
}
