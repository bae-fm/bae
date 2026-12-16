package fm.bae.screensubscription

import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.withContext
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
 * handed on one at a time ([releaseAnswer]), in the order the app opened their reads and calls. The app opens each read
 * and call on the main thread while answers are held, so that the order is the same in every run; opening one on
 * another thread fails.
 */
class UnansweredReads(
    private val pendingCalls: PendingCallWaits = PendingCallCount(),
) : AbstractCoroutineContextElement(Key) {
    companion object Key : CoroutineContext.Key<UnansweredReads>

    /** The reads and calls that wait for their answer now. */
    private val waiting = LinkedHashSet<ReadAnswerWait>()

    /** The answers that have arrived and wait for their turn, by their read; null while answers are not held. */
    private var held: MutableMap<ReadAnswerWait, HeldAnswer>? = null

    /** An answer that waits for its turn, with the number of its read or call ([open]). */
    private class HeldAnswer(
        val opening: Long,
        val turn: CompletableDeferred<Unit> = CompletableDeferred(),
    )

    /** The thread that had the answers held, which is the app's main thread. */
    private var holder: Thread? = null

    /** How many reads and calls have been opened. */
    private var opened = 0L

    /** How many reads wait for their answer now. */
    val count: Int @Synchronized get() = waiting.size

    /** One call, which can answer several callers when they share its work. */
    fun newCall(): AnsweringCall = AnsweringCall(this)

    /** Whether an interaction test has the answers held. */
    val holdsAnswers: Boolean @Synchronized get() = held != null

    /** From now on, each answer that arrives waits until [releaseAnswer] hands it on. */
    @Synchronized
    fun holdAnswers() {
        if (held != null) return
        held = HashMap()
        holder = Thread.currentThread()
    }

    /** The number of a read or call opened now, which [releaseAnswer] hands its answers on by. */
    @Synchronized
    internal fun open(): Long {
        check(holder == null || Thread.currentThread() === holder) {
            "a read or call opened on ${Thread.currentThread().name} while answers are held, not on the main thread"
        }
        return ++opened
    }

    /**
     * Hands on the held answer of the read or call the app opened first among those that have one, and returns whether
     * it did. Each pending one-shot call must answer before the next held answer can reach the app.
     */
    fun releaseAnswer(): Boolean {
        val answer =
            synchronized(this) {
                held
                    ?.takeIf { answers -> pendingCalls.count == answers.keys.count { it.answeringCall != null } }
                    ?.let { answers ->
                        answers.entries.minByOrNull { it.value.opening }?.let { answers.remove(it.key) }
                    }
            } ?: return false
        // Outside the lock: completing may run the answer's reader at once.
        answer.turn.complete(Unit)
        return true
    }

    @Synchronized
    internal fun isWaiting(wait: ReadAnswerWait): Boolean = wait in waiting

    @Synchronized
    internal fun asked(wait: ReadAnswerWait) {
        if (waiting.add(wait)) wait.answeringCall?.let(pendingCalls::started)
    }

    /** [wait] waits no more, whoever answered it, so a value held for it is handed on. */
    internal fun answered(wait: ReadAnswerWait) {
        val turn =
            synchronized(this) {
                if (waiting.remove(wait)) wait.answeringCall?.let(pendingCalls::ended)
                held?.remove(wait)
            }
        turn?.turn?.complete(Unit)
    }

    /**
     * What an answer to [wait], of the read or call numbered [opening], waits on before it is handed on; null when it
     * need not wait.
     */
    @Synchronized
    internal fun turn(
        wait: ReadAnswerWait,
        opening: Long,
    ): CompletableDeferred<Unit>? = held?.takeIf { wait in waiting }?.getOrPut(wait) { HeldAnswer(opening) }?.turn
}

/**
 * Counts one-shot waits from request to handoff for each caller. The read tracker calls these methods under its lock.
 */
interface PendingCallWaits {
    val count: Int

    fun started(call: AnsweringCall)

    fun ended(call: AnsweringCall)
}

private class PendingCallCount : PendingCallWaits {
    override var count = 0
        private set

    override fun started(call: AnsweringCall) {
        count++
    }

    override fun ended(call: AnsweringCall) {
        count--
    }
}

/**
 * One read's wait for its answer, which [reads] counts from [ask] until [answer]: asking again while it waits, or
 * answering when it waits for nothing, changes nothing. Any thread may call either. With no [reads], it counts nothing.
 */
class ReadAnswerWait private constructor(
    private val reads: UnansweredReads?,
    /** The one-shot call that answers this wait, or null for a read's wait. */
    internal val answeringCall: AnsweringCall?,
) {
    /** A read's wait. */
    constructor(reads: UnansweredReads?) : this(reads, answeringCall = null)

    internal constructor(call: AnsweringCall) : this(call.reads, call)

    /** Whether the read was asked and waits for its answer, which [reads] counts. */
    internal val isAsked: Boolean get() = reads?.isWaiting(this) == true

    fun ask() {
        reads?.asked(this)
    }

    fun answer() {
        reads?.answered(this)
    }

    /**
     * Suspends an answer that has arrived until [UnansweredReads.releaseAnswer] hands it on, in the place [opening]
     * gives its read or call ([UnansweredReads.open]); returns at once while answers are not held, and for a value that
     * answers nothing because the read waits for none.
     */
    internal suspend fun turn(opening: Long) {
        reads?.turn(this, opening)?.await()
    }
}

/**
 * Runs [call], which answers once on another thread, such as a write of a file of the app's own, and which these reads
 * count as one until it returns and has had its turn, as a read's answer has.
 */
suspend fun <T> UnansweredReads?.whileAnswering(call: suspend () -> T): T {
    val answering = this?.newCall()
    return answering.awaitAnswer { answering.insideAnswering(call) }
}

/** Counts this caller's wait and gives its answer a turn of its own, even when other callers share the call. */
suspend fun <T> AnsweringCall?.awaitAnswer(await: suspend () -> T): T {
    if (this == null) return await()
    val opening = reads.open()
    val wait = ReadAnswerWait(this)
    wait.ask()
    try {
        return await().also { wait.turn(opening) }
    } finally {
        wait.answer()
    }
}

/**
 * Marks [call]'s coroutine with the call that its work answers, even when it runs outside the callers' coroutines.
 */
suspend fun <T> AnsweringCall?.insideAnswering(call: suspend () -> T): T =
    if (this == null) call() else withContext(this) { call() }

/** Identifies the work that answers one or more callers' waits. The fake core records it with the answers it owes. */
class AnsweringCall internal constructor(
    internal val reads: UnansweredReads,
) : AbstractCoroutineContextElement(Key) {
    companion object Key : CoroutineContext.Key<AnsweringCall>
}
