package fm.bae.screensubscription

import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineExceptionHandler
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.async
import kotlinx.coroutines.cancel
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.plus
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

            assertEquals("cancelling the mapped pulls cancels the source", 1, source.cancelCount)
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
            ScreenSubscription(pulled(source::next, source::cancel), screenScope(), values::add, errors::add)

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

            assertEquals(1, source.cancelCount)
            assertTrue("no value reaches the screen after stop", values.isEmpty())
        }

    @Test
    fun cancellingTheScopeWithAPullUnderWayCancelsTheSourceOnce() =
        runTest(main) {
            val source = Pulls<String>()
            val scope = screenScope()
            ScreenSubscription(source, scope, {}, {})
            runCurrent()

            scope.cancel()
            runCurrent()

            assertEquals(1, source.cancelCount)
        }

    @Test
    fun cancellingTheScopeWhileAValueIsHandledCancelsTheSourceOnce() =
        runTest(main) {
            val source = Pulls<String>()
            val scope = screenScope()
            ScreenSubscription(source, scope, { scope.cancel() }, {})

            source.deliver("first")
            runCurrent()

            assertEquals(1, source.cancelCount)
        }

    @Test
    fun aSubscriptionMadeOnAClosedScopeCancelsItsSource() =
        runTest(main) {
            val source = Pulls<String>()
            val scope = screenScope()
            scope.cancel()

            ScreenSubscription(source, scope, {}, {})
            runCurrent()

            assertEquals(1, source.cancelCount)
        }

    @Test
    fun stopFollowedByTheScopesCancellationCancelsTheSourceOnce() =
        runTest(main) {
            val source = Pulls<String>()
            val scope = screenScope()
            val subscription = ScreenSubscription(source, scope, {}, {})
            runCurrent()

            subscription.stop()
            scope.cancel()
            runCurrent()

            assertEquals(1, source.cancelCount)
        }

    @Test
    fun aHandlerThatThrowsCancelsTheSourceOnce() =
        runTest(main) {
            val source = Pulls<String>()
            val failure = IllegalStateException("the screen could not take the value")
            val uncaught = mutableListOf<Throwable>()
            val scope = screenScope() + CoroutineExceptionHandler { _, error -> uncaught += error }
            ScreenSubscription(source, scope, { throw failure }, {})

            source.deliver("first")
            runCurrent()

            assertEquals(listOf<Throwable>(failure), uncaught)
            assertEquals(1, source.cancelCount)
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
    fun aCallIsUnansweredUntilItsAnswerArrives() =
        runTest(main) {
            val waiting = mutableListOf<AnsweringCall>()
            val reads =
                UnansweredReads(
                    object : OneShotWaits {
                        override fun started(call: AnsweringCall) {
                            waiting.add(call)
                        }

                        override fun finished(call: AnsweringCall) {
                            waiting.remove(call)
                        }
                    },
                )
            val written = CompletableDeferred<Unit>()
            val save = async { reads.whileAnswering { written.await() } }
            runCurrent()
            assertEquals(1, waiting.size)

            written.complete(Unit)
            runCurrent()
            save.await()

            assertTrue(waiting.isEmpty())
        }

    @Test
    fun aReadTheCallerAnswersCountsUntilTheCallerRecognizesTheAnswer() =
        runTest(main) {
            val reads = UnansweredReads()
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
            assertEquals("the request is still unanswered", 1, reads.count)

            source.deliver("answer")
            runCurrent()

            assertEquals(listOf("answers the request before", "answer"), values)
            assertEquals(0, reads.count)
        }

    private fun screenScope() = CoroutineScope(SupervisorJob() + main)

    private fun readFailure() = BridgeException.Diagnostic(BridgeErrorCategory.Database, "read failed")

    /**
     * Pulls a test answers: each value or failure answers the next pull, and cancelling ends them. Once a pull has
     * answered that the runtime is shutting down, cancelling answers the same, as core does.
     */
    private class Pulls<V> : PulledSubscription<V> {
        private val answers = Channel<Result<V>>(Channel.UNLIMITED)

        private var shuttingDown: BridgeException.ShuttingDown? = null

        var cancelCount = 0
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
            val answer = answers.receive()
            (answer.exceptionOrNull() as? BridgeException.ShuttingDown)?.let { shuttingDown = it }
            return answer.getOrThrow()
        }

        override suspend fun cancel() {
            cancelCount++
            shuttingDown?.let { throw it }
            answers.close(BridgeException.Cancelled())
        }
    }
}
