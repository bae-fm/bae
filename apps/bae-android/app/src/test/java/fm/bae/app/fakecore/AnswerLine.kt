package fm.bae.app.fakecore

import android.os.Looper
import fm.bae.app.ui.work.WorkCounter
import fm.bae.screensubscription.AnsweringCall
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlin.coroutines.resume
import kotlin.coroutines.suspendCoroutine

/**
 * What a fake core owes the app: each answer it owes waits here until the test hands it on, one at a time.
 *
 * An answer is a read's value (a subscription's first value, and each value after a test changes the state) or a
 * suspending call's answer. A blocking call answers at once and owes nothing. The test's wait for the app to settle
 * hands on the next answer ([handOn]) only when the app has taken the last one ([hasAnswerOnItsWay]) and nothing
 * else is under way, so the app takes one answer at a time, in the same order in every run.
 *
 * The answers owed together come in this order: reads before calls. Reads come in the order the app made them, which
 * the fake numbers where each read is first pulled ([numberRead]) and fails when that is off the main thread, where
 * the order varies. Calls come by name and arguments, then by arrival, because calls reach the fake from several
 * threads in an order that varies.
 */
internal class AnswerLine {
    /** The reads the app has opened on the fake core that answers through this line. */
    val openReads = OpenReads()

    /** Where an answer comes among the answers owed together. */
    private sealed interface Place : Comparable<Place> {
        /** The answer of the read pulled as number [number]. */
        data class Read(
            val number: Long,
        ) : Place

        /**
         * The answer of the call [name] made with [arguments]. [answeringCall] identifies the one-shot work whose
         * answer depends on this call, when the app counts it.
         */
        data class Call(
            val name: String,
            val arguments: String,
            val answeringCall: AnsweringCall?,
        ) : Place

        override fun compareTo(other: Place): Int =
            when {
                this is Read && other is Read -> number.compareTo(other.number)
                this is Read -> -1
                other is Read -> 1
                else -> compareValuesBy(this as Call, other as Call, Call::name, Call::arguments)
            }
    }

    /** An answer that waits for its turn. */
    private class Owed(
        val place: Place,
        val arrival: Long,
        val takenWhenResumed: Boolean,
        val resume: () -> Unit,
    ) {
        override fun toString(): String =
            when (place) {
                is Place.Read -> "read ${place.number}"
                is Place.Call -> "${place.name}(${place.arguments})"
            }
    }

    private val lock = Any()
    private val owed = mutableListOf<Owed>()
    private val onItsWay = mutableListOf<Owed>()
    private var reads = 0L
    private var arrivals = 0L
    private var released = false
    private val held = mutableSetOf<String>()

    /** Whether the fake owes an answer that waits for [handOn]: one of a call held by [hold] waits for [handOnHeld]. */
    val isOwing: Boolean get() = synchronized(lock) { owed.any { !it.isHeld() } }

    private fun Owed.isHeld(): Boolean = place is Place.Call && place.name in held

    /**
     * From now on the answers of the call [name] wait for [handOnHeld] and no wait for the app to settle hands them
     * on, so a test can look at the screen while the call runs. The fake still owes them: the app does not count
     * the call as work of its own.
     */
    fun hold(name: String) {
        synchronized(lock) { held += name }
    }

    /** Hand on the answer of a held call [name] that arrived first, and return whether there was one. */
    fun handOnHeld(name: String): Boolean =
        handOnFirst { owedNow ->
            owedNow.filter { it.place is Place.Call && it.place.name == name }.minByOrNull { it.arrival }
        }

    /** The one-shot calls whose callers wait for an answer the fake owes, including calls the test holds. */
    val owedAnsweringCalls: Set<AnsweringCall>
        get() = synchronized(lock) { owed.mapNotNullTo(mutableSetOf()) { (it.place as? Place.Call)?.answeringCall } }

    /** Whether the fake handed on an answer that the app has not taken. */
    val hasAnswerOnItsWay: Boolean get() = synchronized(lock) { onItsWay.isNotEmpty() }

    /** The answers owed and the ones on their way, for a test that waits too long to say what it waited on. */
    override fun toString(): String = synchronized(lock) { "owes $owed, on its way $onItsWay" }

    /**
     * The number of a read that is pulled now, which the read keeps from then on. The app pulls its reads on the main
     * thread, in the same order in every run, so a read pulled elsewhere fails.
     */
    fun numberRead(): Long {
        check(Looper.myLooper() === Looper.getMainLooper()) {
            "a read was pulled on ${Thread.currentThread().name}, not on the main thread, " +
                "where the app pulls its reads in the same order in every run"
        }
        return synchronized(lock) { ++reads }
    }

    /** Wait until the test hands on the answer of the read numbered [number], which has its value. */
    suspend fun owedByRead(number: Long) {
        var waiting: Owed? = null
        try {
            suspendCancellableCoroutine { answer ->
                waiting = owe(Place.Read(number), takenWhenResumed = false) { answer.resume(Unit) }
            }
        } finally {
            // The app took the answer once this coroutine resumed, or gave the read up.
            waiting?.let(::withdraw)
        }
    }

    /**
     * Owe the answer of the call [name] made with [arguments]: [resume] gives it to the app once the test hands it
     * on, and the app has taken it once [resume] returns. [answeringCall] identifies the one-shot work that waits
     * for this answer, when the app counts it.
     */
    fun owedByCall(
        name: String,
        arguments: List<Any?>,
        answeringCall: AnsweringCall? = null,
        resume: () -> Unit,
    ) {
        owe(Place.Call(name, arguments.joinToString(", "), answeringCall), takenWhenResumed = true, resume)
    }

    /** Run a suspending call and hand its result or failure to its caller when the test gives its answer. */
    suspend fun <T> answerCall(
        name: String,
        arguments: List<Any?>,
        answer: suspend () -> T,
    ): T {
        val result = runCatching { answer() }
        return suspendCoroutine { caller ->
            owedByCall(name, arguments, caller.context[AnsweringCall]) { caller.resumeWith(result) }
        }
    }

    private fun owe(
        place: Place,
        takenWhenResumed: Boolean,
        resume: () -> Unit,
    ): Owed {
        val now: Owed
        val releasedNow: Boolean
        synchronized(lock) {
            now = Owed(place, ++arrivals, takenWhenResumed, resume)
            releasedNow = released
            if (!releasedNow) owed += now
        }
        if (releasedNow) resume()
        return now
    }

    private fun withdraw(answer: Owed) {
        synchronized(lock) {
            owed -= answer
            onItsWay -= answer
        }
    }

    /**
     * Hand on the answer owed that comes first, and return whether there was one. The caller hands on only once the
     * app has taken every answer handed on and has nothing else under way.
     */
    fun handOn(): Boolean =
        handOnFirst { owedNow ->
            owedNow.filter { !it.isHeld() }.minWithOrNull(compareBy<Owed>({ it.place }, { it.arrival }))
        }

    /** Hand on the answer that [select] picks among those owed, and return whether it picked one. */
    private fun handOnFirst(select: (List<Owed>) -> Owed?): Boolean {
        val next =
            synchronized(lock) {
                select(owed)?.also {
                    owed -= it
                    onItsWay += it
                }
            } ?: return false
        // Outside the lock: the app may take the answer at once, and owe its next one here.
        WorkCounter.running?.handedOnValue()
        next.resume()
        if (next.takenWhenResumed) withdraw(next)
        return true
    }

    /** From now on every answer goes to the app as it is owed, as when the test ends and the app closes its library. */
    fun release() {
        synchronized(lock) {
            released = true
            held.clear()
        }
        while (handOn()) {
            // Each answer handed on may owe the next.
        }
    }
}
