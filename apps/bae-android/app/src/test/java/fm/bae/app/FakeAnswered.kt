package fm.bae.app

import androidx.compose.ui.test.IdlingResource
import fm.bae.app.fakecore.AnswerLine
import fm.bae.app.ui.work.WorkCounter
import fm.bae.screensubscription.AnsweringCall
import fm.bae.screensubscription.PendingCallWaits

/**
 * An interaction test's wait for a fake core, as the compose rule's idling resource. The rule asks it only once the
 * app has nothing left to compose, lay out or animate. The app has settled when the fake has handed on nothing that the
 * app has yet to take, the app waits for no one-shot call ([FakeCallWaits]) that runs on work of its own, and the fake owes
 * nothing. While the fake owes a one-shot call's answer, each caller waiting for it waits for the fake. Once the
 * app's work has settled, this hands on the first owed answer. The rule asks again once the app has taken it, so the
 * app takes one answer at a time in the same order in every run.
 *
 * A read that waits in the fake for its next value, and a call or an open that waits in it for its answer, keep the
 * app from nothing: the test changes the fake's state, or hands the answer on.
 */
internal class FakeAnswered(
    private val line: AnswerLine,
    private val calls: FakeCallWaits,
    private val lifecycle: LifecycleCallsInFlight,
) : IdlingResource {
    override val isIdleNow: Boolean
        get() {
            if (line.hasAnswerOnItsWay || !calls.areOwedBy(line.owedAnsweringCalls)) return false
            if (line.isOwing) {
                line.handOn()
                WorkCounter.running?.handedOnValue()
                return false
            }
            return lifecycle.running.isEmpty()
        }

    override fun getDiagnosticMessageIfBusy(): String =
        "the app waits for the fake core: $line, one-shot calls: ${calls.count}, opens and closes: ${lifecycle.running}"
}

/** Counts the callers waiting for each one-shot call. Several callers can wait for the same fetch. */
internal class FakeCallWaits : PendingCallWaits {
    private val callers = mutableMapOf<AnsweringCall, Int>()

    override val count: Int @Synchronized get() = callers.values.sum()

    @Synchronized
    override fun started(call: AnsweringCall) {
        callers.merge(call, 1, Int::plus)
    }

    @Synchronized
    override fun ended(call: AnsweringCall) {
        val remaining = callers.getValue(call) - 1
        if (remaining == 0) callers.remove(call) else callers[call] = remaining
    }

    @Synchronized
    fun areOwedBy(owed: Set<AnsweringCall>): Boolean = owed.containsAll(callers.keys)
}
