package fm.bae.screensubscription

import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.async
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.plus
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import kotlin.concurrent.thread

@OptIn(ExperimentalCoroutinesApi::class)
class ScreenSubscriptionTest {
    private val main = StandardTestDispatcher()

    @Before
    fun setUp() = Dispatchers.setMain(main)

    @After
    fun tearDown() = Dispatchers.resetMain()

    @Test
    fun aMappedSubscriptionReadsEachValueThroughItsTransformAndCancelsTheSource() =
        runTest(main) {
            val source = Pulls<Int>()
            val mapped = source.map { "value $it" }

            source.deliver(1)
            assertEquals("value 1", mapped.next())
            mapped.cancel()

            assertTrue("cancelling the mapped pulls cancels the source", source.cancelled)
        }

    @Test
    fun aScreenSubscriptionKeepsPullingAfterAFailedRead() =
        runTest(main) {
            val source = Pulls<String>()
            val values = mutableListOf<String>()
            val errors = mutableListOf<BridgeException>()
            val failure = readFailure()
            ScreenSubscription(source, screenScope(), values::add, errors::add)

            source.deliver("first")
            source.fail(failure)
            source.deliver("second")
            runCurrent()

            assertEquals(listOf("first", "second"), values)
            assertEquals(listOf<BridgeException>(failure), errors)
        }

    @Test
    fun aCancelledPullEndsTheSubscriptionWithoutAnError() =
        runTest(main) {
            val source = Pulls<String>()
            val errors = mutableListOf<BridgeException>()
            ScreenSubscription(source, screenScope(), {}, errors::add)
            runCurrent()

            source.cancel()
            runCurrent()

            assertTrue("a cancelled pull is not an error", errors.isEmpty())
            assertEquals("no pull after the cancelled one", 1, source.pullCount)
        }

    @Test
    fun aPullAnsweringTheRuntimeIsShuttingDownEndsTheSubscriptionWithoutAnError() =
        runTest(main) {
            val source = Pulls<String>()
            val values = mutableListOf<String>()
            val errors = mutableListOf<BridgeException>()
            ScreenSubscription(source, screenScope(), values::add, errors::add)

            source.deliver("first")
            source.fail(BridgeException.ShuttingDown())
            source.deliver("second")
            runCurrent()

            assertEquals(listOf("first"), values)
            assertTrue("a shutting-down pull is not an error", errors.isEmpty())
            assertEquals("no pull after the shutting-down one", 2, source.pullCount)
        }

    @Test
    fun stopCancelsTheSourceAndNoValueFollows() =
        runTest(main) {
            val source = Pulls<String>()
            val values = mutableListOf<String>()
            val subscription = ScreenSubscription(source, screenScope(), values::add) {}
            runCurrent()

            subscription.stop()
            runCurrent()
            source.deliver("after stop")
            runCurrent()

            assertTrue(source.cancelled)
            assertTrue("no value reaches the screen after stop", values.isEmpty())
        }

    @Test
    fun theScopesReadsCountASubscriptionUntilItsFirstValue() =
        runTest(main) {
            val reads = UnansweredReads()
            val source = Pulls<String>()
            ScreenSubscription(source, screenScope() + reads, {}, {})
            runCurrent()
            assertEquals("the subscription waits for its first value", 1, reads.count)

            source.deliver("first")
            runCurrent()
            assertEquals("the first value answers it", 0, reads.count)

            source.deliver("second")
            runCurrent()
            assertEquals(0, reads.count)
        }

    @Test
    fun aFailedFirstReadAnswersTheSubscription() =
        runTest(main) {
            val reads = UnansweredReads()
            val source = Pulls<String>()
            ScreenSubscription(source, screenScope() + reads, {}, {})

            source.fail(readFailure())
            runCurrent()

            assertEquals(0, reads.count)
        }

    @Test
    fun aStoppedSubscriptionWaitsForNoAnswer() =
        runTest(main) {
            val reads = UnansweredReads()
            val subscription = ScreenSubscription(Pulls<String>(), screenScope() + reads, {}, {})
            runCurrent()

            subscription.stop()
            runCurrent()

            assertEquals(0, reads.count)
        }

    @Test
    fun aSubscriptionOfChangesWaitsForNoAnswer() =
        runTest(main) {
            val reads = UnansweredReads()
            val source = Pulls<String>()
            val values = mutableListOf<String>()
            ScreenSubscription.ofChanges(source, screenScope() + reads, values::add, {})
            runCurrent()
            assertEquals("a source that answers only on a change owes no value", 0, reads.count)

            source.deliver("changed")
            runCurrent()
            assertEquals(listOf("changed"), values)
            assertEquals(0, reads.count)
        }

    @Test
    fun startCountsTheReadUntilItsFirstValue() =
        runTest(main) {
            val reads = UnansweredReads()
            val source = Pulls<String>()
            val started = async(reads) { source.start() }
            runCurrent()
            assertEquals("the start waits for its first value", 1, reads.count)

            source.deliver("first")

            assertEquals("first", started.await().first)
            assertEquals(0, reads.count)
        }

    @Test
    fun heldAnswersReachTheScreenOneAtATimeInTheOrderTheAppOpenedThem() =
        runTest(main) {
            val reads = UnansweredReads()
            reads.holdAnswers()
            val firstSource = Pulls<String>()
            val secondSource = Pulls<String>()
            val values = mutableListOf<String>()
            ScreenSubscription(firstSource, screenScope() + reads, values::add, {})
            ScreenSubscription(secondSource, screenScope() + reads, values::add, {})
            runCurrent()

            secondSource.deliver("second")
            runCurrent()
            firstSource.deliver("first")
            runCurrent()
            assertEquals("no answer reaches the screen before its turn", emptyList<String>(), values)

            assertTrue(reads.releaseAnswer())
            runCurrent()
            assertEquals(listOf("first"), values)
            assertTrue(reads.releaseAnswer())
            runCurrent()

            assertEquals(listOf("first", "second"), values)
            assertEquals(0, reads.count)
        }

    @Test
    fun aChangeTakesItsTurnInTheOrderTheAppOpenedItsRead() =
        runTest(main) {
            val reads = UnansweredReads()
            reads.holdAnswers()
            val firstSource = Pulls<String>()
            val secondSource = Pulls<String>()
            val values = mutableListOf<String>()
            ScreenSubscription.ofChanges(firstSource, screenScope() + reads, values::add, {})
            ScreenSubscription.ofChanges(secondSource, screenScope() + reads, values::add, {})
            runCurrent()

            secondSource.deliver("second changed")
            runCurrent()
            firstSource.deliver("first changed")
            runCurrent()
            assertTrue(reads.releaseAnswer())
            assertTrue(reads.releaseAnswer())
            runCurrent()

            assertEquals(listOf("first changed", "second changed"), values)
        }

    /** A detail page's read makes its wait when the library opens and opens its read only when the page shows. */
    @Test
    fun aReadStandsWhereTheAppOpenedItNotWhereItsWaitWasMade() =
        runTest(main) {
            val reads = UnansweredReads()
            reads.holdAnswers()
            val wait = ReadAnswerWait(reads)
            val earlierSource = Pulls<String>()
            val laterSource = Pulls<String>()
            val values = mutableListOf<String>()
            ScreenSubscription(earlierSource, screenScope() + reads, values::add, {})
            wait.ask()
            ScreenSubscription.answering(laterSource, screenScope() + reads, wait, values::add, {})
            runCurrent()

            laterSource.deliver("opened later")
            earlierSource.deliver("opened earlier")
            runCurrent()
            assertTrue(reads.releaseAnswer())
            runCurrent()

            assertEquals(listOf("opened earlier"), values)
        }

    @Test
    fun aCallIsUnansweredUntilItsAnswerArrives() =
        runTest(main) {
            val reads = UnansweredReads()
            reads.holdAnswers()
            val written = CompletableDeferred<Unit>()
            val save = async { reads.whileAnswering { written.await() } }
            runCurrent()
            assertEquals(1, reads.unansweredCallWaits.size)

            written.complete(Unit)
            runCurrent()
            assertEquals("its answer waits for its turn", 0, reads.unansweredCallWaits.size)

            assertTrue(reads.releaseAnswer())
            save.await()
            assertEquals(0, reads.count)
        }

    @Test
    fun aReadOpenedOffTheMainThreadWhileAnswersAreHeldFails() {
        val reads = UnansweredReads()
        reads.holdAnswers()

        var failure: Throwable? = null
        thread { failure = runCatching { runBlocking { reads.whileAnswering {} } }.exceptionOrNull() }.join()

        assertTrue("$failure", failure is IllegalStateException)
    }

    @Test
    fun aStartedReadsFirstValueTakesNoTurn() =
        runTest(main) {
            val reads = UnansweredReads()
            reads.holdAnswers()
            val source = Pulls<String>()
            source.deliver("first")

            val started = async(reads) { source.start() }

            assertEquals("first", started.await().first)
            assertEquals(0, reads.count)
        }

    @Test
    fun aChangeTakesItsTurnWhileAnswersAreHeld() =
        runTest(main) {
            val reads = UnansweredReads()
            reads.holdAnswers()
            val source = Pulls<String>()
            val values = mutableListOf<String>()
            ScreenSubscription(source, screenScope() + reads, values::add, {})
            source.deliver("first")
            runCurrent()
            reads.releaseAnswer()
            runCurrent()

            source.deliver("changed")
            source.deliver("changed again")
            runCurrent()
            assertEquals("no change reaches the screen before its turn", listOf("first"), values)
            assertEquals(1, reads.count)

            assertTrue(reads.releaseAnswer())
            runCurrent()
            assertEquals("each change has a turn of its own", listOf("first", "changed"), values)
            assertTrue(reads.releaseAnswer())
            runCurrent()

            assertEquals(listOf("first", "changed", "changed again"), values)
            assertEquals(0, reads.count)
        }

    @Test
    fun aFastValueIsHandedToNoScreenWhileAnswersAreHeld() =
        runTest(main) {
            val reads = UnansweredReads()
            reads.holdAnswers()
            val source = Pulls<String>()
            val values = mutableListOf<String>()
            ScreenSubscription.ofFastValues(source, screenScope() + reads, values::add, {})

            source.deliver("moved")
            runCurrent()

            assertEquals(emptyList<String>(), values)
            assertEquals(0, reads.count)
        }

    @Test
    fun aReadTheCallerAnswersTakesATurnForEachRequest() =
        runTest(main) {
            val reads = UnansweredReads()
            reads.holdAnswers()
            val wait = ReadAnswerWait(reads)
            val source = Pulls<String>()
            val values = mutableListOf<String>()
            ScreenSubscription.answering(source, screenScope() + reads, wait, { value ->
                values += value
                if (value == "answer") wait.answer()
            }, {})
            wait.ask()

            source.deliver("answers the request before")
            runCurrent()
            assertTrue(reads.releaseAnswer())
            runCurrent()
            assertEquals("the request is still unanswered", 1, reads.count)

            source.deliver("answer")
            runCurrent()
            assertTrue(reads.releaseAnswer())
            runCurrent()

            assertEquals(listOf("answers the request before", "answer"), values)
            assertEquals(0, reads.count)
        }

    @Test
    fun aHeldValueIsHandedOnOnceTheCallerAnswersItsWait() =
        runTest(main) {
            val reads = UnansweredReads()
            reads.holdAnswers()
            val wait = ReadAnswerWait(reads)
            val source = Pulls<String>()
            val values = mutableListOf<String>()
            ScreenSubscription.answering(source, screenScope() + reads, wait, values::add, {})
            wait.ask()
            source.deliver("held")
            runCurrent()

            wait.answer()
            source.deliver("next")
            runCurrent()
            assertTrue(reads.releaseAnswer())
            runCurrent()

            assertEquals("the read goes on handing on its values", listOf("held", "next"), values)
        }

    @Test
    fun aSaveIsCountedUntilItReturns() =
        runTest(main) {
            val reads = UnansweredReads()
            val written = CompletableDeferred<Unit>()
            val save = async { reads.whileAnswering { written.await() } }
            runCurrent()
            assertEquals("the save has not returned", 1, reads.count)

            written.complete(Unit)
            save.await()

            assertEquals(0, reads.count)
        }

    private fun screenScope() = CoroutineScope(SupervisorJob() + main)

    private fun readFailure() = BridgeException.Diagnostic(BridgeErrorCategory.Database, "read failed")

    /** Pulls a test answers: each value or failure answers the next pull, and cancelling ends them. */
    private class Pulls<V> : PulledSubscription<V> {
        private val answers = Channel<Result<V>>(Channel.UNLIMITED)

        var cancelled = false
            private set
        var pullCount = 0
            private set

        fun deliver(value: V) {
            answers.trySend(Result.success(value))
        }

        fun fail(error: BridgeException) {
            answers.trySend(Result.failure(error))
        }

        override suspend fun next(): V {
            pullCount++
            return answers.receive().getOrThrow()
        }

        override suspend fun cancel() {
            cancelled = true
            answers.close(BridgeException.Cancelled())
        }
    }
}
