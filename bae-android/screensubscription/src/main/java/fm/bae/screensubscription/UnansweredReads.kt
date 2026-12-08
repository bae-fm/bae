package fm.bae.screensubscription

import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicInteger
import kotlin.coroutines.AbstractCoroutineContextElement
import kotlin.coroutines.CoroutineContext

/**
 * The reads the app asked core for that have not answered yet: each subscription until its first value, and each
 * request a screen's read moves to until the value that answers it. A debug build of the app puts one in the
 * coroutine context of each scope that reads, and an interaction test waits until it counts none; a read in a scope
 * with none is counted nowhere.
 */
class UnansweredReads : AbstractCoroutineContextElement(Key) {
    companion object Key : CoroutineContext.Key<UnansweredReads>

    private val waiting = AtomicInteger()

    /** How many reads wait for their answer now. */
    val count: Int get() = waiting.get()

    internal fun asked() {
        waiting.incrementAndGet()
    }

    internal fun answered() {
        check(waiting.decrementAndGet() >= 0) { "a read answered that nobody asked for" }
    }
}

/**
 * One read's wait for its answer, which [reads] counts from [ask] until [answer]: asking again while it waits, or
 * answering when it waits for nothing, changes nothing. Any thread may call either. With no [reads], it counts nothing.
 */
class ReadAnswerWait(
    private val reads: UnansweredReads?,
) {
    private val waiting = AtomicBoolean()

    fun ask() {
        if (reads != null && waiting.compareAndSet(false, true)) reads.asked()
    }

    fun answer() {
        if (reads != null && waiting.compareAndSet(true, false)) reads.answered()
    }
}
