package fm.bae.app.fakecore

import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.FakeCoreWaits
import fm.bae.screensubscription.UnansweredReads
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import kotlin.coroutines.CoroutineContext

/** What a fake core owes the app comes in one order, one answer at a time. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class AnswerLineTest {
    private val line = AnswerLine()
    private val taken = mutableListOf<String>()

    /** A dispatcher that runs a resumed coroutine only when the test says, as a thread that is slow to run it does. */
    private class Queued : CoroutineDispatcher() {
        val waiting = ArrayDeque<Runnable>()

        override fun dispatch(
            context: CoroutineContext,
            block: Runnable,
        ) {
            waiting += block
        }

        fun runAll() {
            while (waiting.isNotEmpty()) waiting.removeFirst().run()
        }
    }

    @Test
    fun readsAreHandedOnInTheOrderTheyWerePulledBeforeAnyCall() {
        val scope = CoroutineScope(Dispatchers.Main.immediate)
        val first = line.numberRead()
        val second = line.numberRead()
        scope.launch {
            line.owedByRead(second)
            taken += "second read"
        }
        line.owedByCall("fetch", listOf("a")) { taken += "call" }
        scope.launch {
            line.owedByRead(first)
            taken += "first read"
        }

        while (line.handOn()) Unit

        assertEquals(listOf("first read", "second read", "call"), taken)
    }

    @Test
    fun callsAreHandedOnByNameAndArgumentsThenByArrival() {
        line.owedByCall("read", listOf("b")) { taken += "read b, first" }
        line.owedByCall("fetch", listOf("z")) { taken += "fetch z" }
        line.owedByCall("read", listOf("a")) { taken += "read a" }
        line.owedByCall("read", listOf("b")) { taken += "read b, second" }

        while (line.handOn()) Unit

        assertEquals(listOf("fetch z", "read a", "read b, first", "read b, second"), taken)
    }

    @Test
    fun aHeldCallIsHandedOnOnlyWhenTheTestSaysSo() {
        val reads = FakeCoreWaits().core.reads
        val retry = reads.newCall()
        line.hold("retry")
        line.owedByCall("retry", emptyList(), retry) { taken += "retry" }
        line.owedByCall("fetch", listOf("a"), reads.newCall()) { taken += "fetch a" }

        while (line.handOn()) Unit

        assertEquals(listOf("fetch a"), taken)
        assertFalse(line.isOwing)
        assertEquals(setOf(retry), line.owedAnsweringCalls)

        assertTrue(line.handOnHeld("retry"))

        assertEquals(listOf("fetch a", "retry"), taken)
        assertFalse(line.handOnHeld("retry"))
    }

    @Test
    fun anAnswerIsOnItsWayUntilTheReaderResumes() {
        val reader = Queued()
        val scope = CoroutineScope(reader)
        val number = line.numberRead()
        val job: Job =
            scope.launch(start = CoroutineStart.UNDISPATCHED) {
                line.owedByRead(number)
                taken += "read"
            }
        assertTrue(line.isOwing)

        assertTrue(line.handOn())

        assertFalse(line.isOwing)
        assertTrue(line.hasAnswerOnItsWay)
        reader.runAll()
        assertFalse(line.hasAnswerOnItsWay)
        assertTrue(job.isCompleted)
        assertEquals(listOf("read"), taken)
    }

    @Test
    fun aCallHasItsAnswerTakenOnceItResumesTheCaller() {
        line.owedByCall("fetch", emptyList()) { assertTrue(line.hasAnswerOnItsWay) }

        line.handOn()

        assertFalse(line.hasAnswerOnItsWay)
    }

    @Test
    fun aReadThatIsGivenUpOwesNothing() {
        val scope = CoroutineScope(Dispatchers.Main.immediate)
        val job = scope.launch { line.owedByRead(line.numberRead()) }
        assertTrue(line.isOwing)

        job.cancel()

        assertFalse(line.isOwing)
        assertFalse(line.handOn())
    }

    @Test
    fun aReadPulledOffTheMainThreadFailsNamingTheThread() {
        var failure: Throwable? = null
        val thread = Thread({ failure = runCatching { line.numberRead() }.exceptionOrNull() }, "elsewhere")
        thread.start()
        thread.join()

        assertTrue(failure is IllegalStateException)
        assertTrue(failure?.message.orEmpty().contains("elsewhere"))
    }

    @Test
    fun releasingTheLineAnswersWhatIsOwedAndWhatIsOwedAfter() {
        line.owedByCall("first", emptyList()) { taken += "first" }

        line.release()
        line.owedByCall("second", emptyList()) { taken += "second" }

        assertEquals(listOf("first", "second"), taken)
        assertFalse(line.isOwing)
    }

    @Test
    fun owedAnswersIdentifyTheOneShotCallsThatWaitForThem() {
        line.owedByCall("playRelease", emptyList()) {}
        val fetch = FakeCoreWaits().core.reads.newCall()
        line.owedByCall("fetch", listOf("a"), fetch) {}

        assertEquals(setOf(fetch), line.owedAnsweringCalls)
        assertTrue(line.isOwing)
    }

    @Test
    fun readsWithoutAOneShotTrackerCreateNoCallIdentity() {
        assertNull(UnansweredReads().newCall())
    }

    @Test
    fun aLineWithNothingOwedHandsNothingOn() {
        assertFalse(line.handOn())
    }
}
