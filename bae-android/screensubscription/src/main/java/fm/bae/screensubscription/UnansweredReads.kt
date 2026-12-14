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
 * handed on one at a time ([releaseAnswer]), in the order the app opened their reads and calls. The app opens each read
 * and call on the main thread while answers are held, so that the order is the same in every run; opening one on
 * another thread fails.
 */
class UnansweredReads : AbstractCoroutineContextElement(Key) {
    companion object Key : CoroutineContext.Key<UnansweredReads>

    /** The reads and calls that wait for their answer now. */
    private val waiting = LinkedHashSet<ReadAnswerWait>()

    /** The answers that have arrived and wait for their turn, by their read; null while answers are not held. */
    private var held: MutableMap<ReadAnswerWait, CompletableDeferred<Unit>>? = null

    /** The thread that had the answers held, which is the app's main thread. */
    private var holder: Thread? = null

    /** How many reads and calls have been opened. */
    private var opened = 0L

    /** How many reads wait for their answer now. */
    val count: Int @Synchronized get() = waiting.size

    /** How many calls ([whileAnswering]) have yet to answer: their answer has neither arrived nor been handed on. */
    val unansweredCalls: Int
        @Synchronized get() = waiting.count { it.isCall && held?.containsKey(it) != true }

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
     * it did. The caller calls this only once nothing else can arrive before the app takes an answer.
     */
    fun releaseAnswer(): Boolean {
        val turn =
            synchronized(this) {
                held?.let { answers -> answers.keys.minByOrNull { it.number }?.let(answers::remove) }
            } ?: return false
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
class ReadAnswerWait private constructor(
    private val reads: UnansweredReads?,
    /** Where the read or call stands in the order the app opened them; null for a wait that takes no turn. */
    private val opening: Long?,
    /** Whether this is a one-shot call's wait ([whileAnswering]) rather than a read's. */
    internal val isCall: Boolean,
) {
    /** A read's wait, opened now. */
    constructor(reads: UnansweredReads?) : this(reads, reads?.open(), isCall = false)

    internal val number: Long get() = checkNotNull(opening) { "a wait that takes no turn has no number" }

    /** Another wait of the same read, for a value that answers nothing this wait asks, handed on in the read's place. */
    internal fun anotherOfTheRead() = ReadAnswerWait(reads, opening, isCall = false)

    internal companion object {
        /** A one-shot call's wait, opened now. */
        fun ofCall(reads: UnansweredReads?) = ReadAnswerWait(reads, reads?.open(), isCall = true)

        /** A wait that is only counted: its value is handed on as it arrives. */
        fun takingNoTurn(reads: UnansweredReads?) = ReadAnswerWait(reads, opening = null, isCall = false)
    }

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
    val wait = ReadAnswerWait.ofCall(this)
    wait.ask()
    try {
        return call().also { wait.turn() }
    } finally {
        wait.answer()
    }
}
