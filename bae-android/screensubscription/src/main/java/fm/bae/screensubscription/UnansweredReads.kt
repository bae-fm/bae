package fm.bae.screensubscription

import kotlinx.coroutines.CompletableDeferred
import kotlin.coroutines.AbstractCoroutineContextElement
import kotlin.coroutines.CoroutineContext

/**
 * The reads the app asked for that have not answered yet: each subscription until its first value, each request a
 * screen's read moves to until the value that answers it, each change a read receives until it is handed on, and each
 * one-shot call whose answer a screen shows, such as a save of a file of the app's own or a picture's load
 * ([whileAnswering]). A debug build of the app puts one in the coroutine context of
 * each scope that reads, and an interaction test waits until it counts none; a read in a scope with none is counted
 * nowhere.
 *
 * Answers arrive on other threads, so how many of them reach the main thread between two frames, and so how often a
 * screen redraws, would differ from run to run. An interaction test therefore has the answers held ([holdAnswers]) and
 * handed on one at a time ([releaseAnswer]), in the order the app asked.
 */
class UnansweredReads : AbstractCoroutineContextElement(Key) {
    companion object Key : CoroutineContext.Key<UnansweredReads>

    /** The reads that wait for their answer now, the one asked longest ago first. */
    private val waiting = LinkedHashSet<ReadAnswerWait>()

    /** The answers that have arrived and wait for their turn, by their read; null while answers are not held. */
    private var held: MutableMap<ReadAnswerWait, CompletableDeferred<Unit>>? = null

    /** How many reads wait for their answer now. */
    val count: Int @Synchronized get() = waiting.size

    /** Whether an interaction test has the answers held. */
    val holdsAnswers: Boolean @Synchronized get() = held != null

    /** From now on, each answer that arrives waits until [releaseAnswer] hands it on. */
    @Synchronized
    fun holdAnswers() {
        if (held == null) held = HashMap()
    }

    /**
     * Hands on the held answer of the read asked longest ago, and returns whether it did: it hands on none while that
     * read's answer has not arrived, even when a later read's has.
     */
    fun releaseAnswer(): Boolean {
        val turn = synchronized(this) { waiting.firstOrNull()?.let { held?.remove(it) } } ?: return false
        // Outside the lock: completing may run the answer's reader at once.
        turn.complete(Unit)
        return true
    }

    @Synchronized
    internal fun isWaiting(wait: ReadAnswerWait): Boolean = wait in waiting

    @Synchronized
    internal fun asked(wait: ReadAnswerWait) {
        waiting += wait
    }

    /** [wait] waits no more, whoever answered it, so a value held for it is handed on. */
    internal fun answered(wait: ReadAnswerWait) {
        val turn =
            synchronized(this) {
                waiting -= wait
                held?.remove(wait)
            }
        turn?.complete(Unit)
    }

    /** What an answer to [wait] waits on before it is handed on; null when it need not wait. */
    @Synchronized
    internal fun turn(wait: ReadAnswerWait): CompletableDeferred<Unit>? =
        held?.takeIf { wait in waiting }?.getOrPut(wait) { CompletableDeferred() }
}

/**
 * One read's wait for its answer, which [reads] counts from [ask] until [answer]: asking again while it waits, or
 * answering when it waits for nothing, changes nothing. Any thread may call either. With no [reads], it counts nothing.
 */
class ReadAnswerWait(
    private val reads: UnansweredReads?,
) {
    /** Whether the read was asked and waits for its answer, which [reads] counts. */
    internal val isAsked: Boolean get() = reads?.isWaiting(this) == true

    fun ask() {
        reads?.asked(this)
    }

    fun answer() {
        reads?.answered(this)
    }

    /**
     * Suspends an answer that has arrived until [UnansweredReads.releaseAnswer] hands it on; returns at once while
     * answers are not held, and for a value that answers nothing because the read waits for none.
     */
    suspend fun turn() {
        reads?.turn(this)?.await()
    }
}

/**
 * Runs [call], which answers once on another thread, such as a write of a file of the app's own, and which these reads
 * count as one until it returns and has had its turn, as a read's answer has.
 */
suspend fun <T> UnansweredReads?.whileAnswering(call: suspend () -> T): T {
    val wait = ReadAnswerWait(this)
    wait.ask()
    try {
        return call().also { wait.turn() }
    } finally {
        wait.answer()
    }
}
