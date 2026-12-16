package fm.bae.screensubscription

import kotlinx.coroutines.withContext
import kotlin.coroutines.AbstractCoroutineContextElement
import kotlin.coroutines.CoroutineContext

/**
 * The reads the app asked for that have not answered yet: each subscription until its first value, each request a
 * screen's read moves to until the value that answers it. A debug build puts one in each scope that reads.
 * An interaction test supplies [calls] to track one-shot answers, such as a preference save or a picture load.
 */
class UnansweredReads(
    private val calls: OneShotWaits? = null,
) : AbstractCoroutineContextElement(Key) {
    companion object Key : CoroutineContext.Key<UnansweredReads>

    /** The live reads that wait for their answer now. */
    private val waiting = LinkedHashSet<ReadAnswerWait>()

    /** How many live reads wait for their answers. */
    val count: Int @Synchronized get() = waiting.size

    /** One call, which can answer several callers when they share its work. */
    fun newCall(): AnsweringCall? = calls?.let(::AnsweringCall)

    @Synchronized
    internal fun asked(wait: ReadAnswerWait) {
        waiting.add(wait)
    }

    @Synchronized
    internal fun answered(wait: ReadAnswerWait) {
        waiting.remove(wait)
    }
}

/** Tracks each caller of one-shot work from the start of its wait until it returns. Calls can arrive on any thread. */
interface OneShotWaits {
    fun started(call: AnsweringCall)

    fun finished(call: AnsweringCall)
}

/**
 * One read's wait for its answer, which [reads] counts from [ask] until [answer]: asking again while it waits, or
 * answering when it waits for nothing, changes nothing. Any thread may call either. With no [reads], it counts nothing.
 */
class ReadAnswerWait(
    private val reads: UnansweredReads?,
) {
    fun ask() {
        reads?.asked(this)
    }

    fun answer() {
        reads?.answered(this)
    }
}

/**
 * Runs [call] and tracks its one-shot answer until it returns when these reads have a tracker.
 */
suspend fun <T> UnansweredReads?.whileAnswering(call: suspend () -> T): T {
    val answering = this?.newCall()
    return answering.awaitAnswer { answering.insideAnswering(call) }
}

/** Counts this caller's wait, even when other callers share the call. */
suspend fun <T> AnsweringCall?.awaitAnswer(await: suspend () -> T): T {
    if (this == null) return await()
    waits.started(this)
    try {
        return await()
    } finally {
        waits.finished(this)
    }
}

/**
 * Marks [call]'s coroutine with the call that its work answers, even when it runs outside the callers' coroutines.
 */
suspend fun <T> AnsweringCall?.insideAnswering(call: suspend () -> T): T =
    if (this == null) call() else withContext(this) { call() }

/** Identifies the work that answers one or more callers' waits. The fake core records it with the answers it owes. */
class AnsweringCall internal constructor(
    internal val waits: OneShotWaits,
) : AbstractCoroutineContextElement(Key) {
    companion object Key : CoroutineContext.Key<AnsweringCall>
}
