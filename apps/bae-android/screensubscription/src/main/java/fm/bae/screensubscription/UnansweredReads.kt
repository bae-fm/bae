package fm.bae.screensubscription

import kotlinx.coroutines.withContext
import kotlin.coroutines.AbstractCoroutineContextElement
import kotlin.coroutines.CoroutineContext

/**
 * The reads the app asked for that have not answered yet: each subscription until its first value, each request a
 * screen's read moves to until the value that answers it, and each one-shot call whose answer a screen shows,
 * such as a save of a file of the app's own or a picture's load
 * ([whileAnswering]). A debug build of the app puts one in the coroutine context of
 * each scope that reads, and an interaction test waits until it counts none; a read in a scope with none is counted
 * nowhere. [onCallWaitChanged] observes each caller starting or ending its wait for a one-shot call.
 */
class UnansweredReads(
    private val onCallWaitChanged: ((call: AnsweringCall, started: Boolean) -> Unit)? = null,
) : AbstractCoroutineContextElement(Key) {
    companion object Key : CoroutineContext.Key<UnansweredReads>

    /** The reads and calls that wait for their answer now. */
    private val waiting = LinkedHashSet<ReadAnswerWait>()

    /** How many reads wait for their answer now. */
    val count: Int @Synchronized get() = waiting.size

    /** One call, which can answer several callers when they share its work. */
    fun newCall(): AnsweringCall = AnsweringCall(this)

    @Synchronized
    internal fun asked(wait: ReadAnswerWait) {
        if (waiting.add(wait)) {
            wait.answeringCall?.let { onCallWaitChanged?.invoke(it, true) }
        }
    }

    @Synchronized
    internal fun answered(wait: ReadAnswerWait) {
        if (waiting.remove(wait)) {
            wait.answeringCall?.let { onCallWaitChanged?.invoke(it, false) }
        }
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

    fun ask() {
        reads?.asked(this)
    }

    fun answer() {
        reads?.answered(this)
    }
}

/**
 * Runs [call], which answers once on another thread, such as a write of a file of the app's own, and which these reads
 * count as one until it returns to its caller.
 */
suspend fun <T> UnansweredReads?.whileAnswering(call: suspend () -> T): T {
    val answering = this?.newCall()
    return answering.awaitAnswer { answering.insideAnswering(call) }
}

/** Counts this caller's wait, even when other callers share the call. */
suspend fun <T> AnsweringCall?.awaitAnswer(await: suspend () -> T): T {
    if (this == null) return await()
    val wait = ReadAnswerWait(this)
    wait.ask()
    try {
        return await()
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
