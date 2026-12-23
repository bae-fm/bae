package fm.bae.fastvalues

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import uniffi.bae_bridge.AppHandle
import uniffi.bae_bridge.BridgeActivityBar
import uniffi.bae_bridge.BridgeActivityLine
import uniffi.bae_bridge.BridgeFastValue
import uniffi.bae_bridge.BridgeFastValueChange
import uniffi.bae_bridge.FastValueStream
import uniffi.bae_bridge.NoHandle
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_transfers.BridgeDownloadTransferProgress
import uniffi.bae_bridge_transfers.BridgeTransfersFastValue
import uniffi.bae_bridge_transfers.BridgeTransfersFastValueChange
import uniffi.bae_bridge_transfers.TransfersFastValueStream
import uniffi.bae_bridge_transfers.NoHandle as TransfersNoHandle

@OptIn(ExperimentalCoroutinesApi::class)
class LatestFeedTest {
    /** The main thread, where a fed stream's values are handed on; the test's clock runs it. */
    private val main = StandardTestDispatcher()

    @Before
    fun setUp() = Dispatchers.setMain(main)

    @After
    fun tearDown() = Dispatchers.resetMain()

    @Test
    fun aPulledValueReachesOnlyItsKeysViewAndCancellingTheFeedCancelsTheStream() =
        runTest(main) {
            val stream = LatestStream.downloads()
            val pulls = PulledTransfers()
            val shown = mutableListOf<Pair<String, FastValueArrival>>()
            ValueFollowing<BridgeDownloadTransferProgress> { _, arrival -> shown += "release-1" to arrival }
                .follow(stream.source("release-1"))
            ValueFollowing<BridgeDownloadTransferProgress> { _, arrival -> shown += "release-3" to arrival }
                .follow(stream.source("release-3"))
            shown.clear()
            val feed = stream.fed(feedScope(), { error -> throw AssertionError("no read failed", error) }) { pulls.pulls() }

            pulls.change("release-1" to download(10uL), "release-2" to download(20uL))
            runCurrent()

            assertEquals(
                "only the changed key's view is handed its value",
                listOf("release-1" to FastValueArrival.PUSHED),
                shown,
            )
            feed.cancel()
            runCurrent()
            assertTrue("cancelling the feed cancels the stream", pulls.cancelled)
        }

    @Test
    fun aPulledFailureReachesOnErrorAndThePullsGoOn() =
        runTest(main) {
            val stream = LatestStream.downloads()
            val pulls = PulledTransfers()
            val errors = mutableListOf<BridgeException>()
            stream.fed(feedScope(), errors::add) { pulls.pulls() }
            val failure = BridgeException.Diagnostic(BridgeErrorCategory.Database, "read failed")

            pulls.fail(failure)
            pulls.change("" to download(5uL))
            runCurrent()

            assertEquals(listOf<BridgeException>(failure), errors)
            assertEquals("the value after the failure is still kept", download(5uL).progress, stream.latest(""))
        }

    @Test
    fun aViewThatStartsToFollowAKeyShowsItsLatestValueAtOnce() =
        runTest(main) {
            val stream = LatestStream.activityBars()
            val pulls = PulledChanges()
            stream.fed(feedScope(), { error -> throw AssertionError("no read failed", error) }) { pulls.pulls() }
            pulls.change(BridgeActivityLine.UPLOADS.streamKey to share(0.43))
            runCurrent()

            val shown = mutableListOf<Pair<Double?, FastValueArrival>>()
            ValueFollowing<Double> { share, arrival -> shown += share to arrival }
                .follow(stream.source(BridgeActivityLine.UPLOADS.streamKey))

            assertEquals(listOf<Pair<Double?, FastValueArrival>>(0.43 to FastValueArrival.CURRENT), shown)
        }

    @Test
    fun aFailedBarNamesItsLineAndLeavesItsKeyEmptyUntilItsNextShare() =
        runTest(main) {
            val stream = LatestStream.activityBars()
            val pulls = PulledChanges()
            val appHandle =
                object : AppHandle(NoHandle) {
                    override fun feedActivityBars(): FastValueStream = pulls
                }
            val reads = mutableListOf<Pair<BridgeActivityLine, BridgeException?>>()
            stream.feed(appHandle, feedScope(), { error -> throw AssertionError("no pull failed", error) }) { line, failure ->
                reads += line to failure
            }
            val line = BridgeActivityLine.PINS
            val failure = BridgeException.Diagnostic(BridgeErrorCategory.Database, "read failed")
            pulls.change(line.streamKey to share(0.43))
            runCurrent()
            reads.clear()

            pulls.change(line.streamKey to BridgeFastValue.ActivityBar(BridgeActivityBar.Failed(failure)))
            runCurrent()

            assertNull(stream.latest(line.streamKey))
            assertEquals(listOf<Pair<BridgeActivityLine, BridgeException?>>(line to failure), reads)

            reads.clear()
            pulls.change(line.streamKey to share(0.57))
            runCurrent()

            assertEquals(listOf<Pair<BridgeActivityLine, BridgeException?>>(line to null), reads)
        }

    private fun feedScope() = CoroutineScope(SupervisorJob() + main)

    private fun share(fraction: Double) = BridgeFastValue.ActivityBar(BridgeActivityBar.Share(fraction))

    private fun download(bytesDone: ULong) =
        BridgeTransfersFastValue.Download(BridgeDownloadTransferProgress(bytesDone, 100uL, bytesDone.toDouble() / 100, null))

    /** A transfers stream whose changes and failures a test hands the pulls. */
    private class PulledTransfers : TransfersFastValueStream(TransfersNoHandle) {
        private val answers = Channel<Result<List<BridgeTransfersFastValueChange>>>(Channel.UNLIMITED)

        var cancelled = false
            private set

        fun change(vararg values: Pair<String, BridgeTransfersFastValue?>) {
            answers.trySend(Result.success(values.map { (key, value) -> BridgeTransfersFastValueChange(key.encodeToByteArray(), value) }))
        }

        fun fail(error: BridgeException) {
            answers.trySend(Result.failure(error))
        }

        override suspend fun next(): List<BridgeTransfersFastValueChange> = answers.receive().getOrThrow()

        override fun cancel() {
            cancelled = true
            answers.close(BridgeException.Cancelled())
        }
    }

    /** A stream whose changes and failures a test hands the pulls. */
    private class PulledChanges : FastValueStream(NoHandle) {
        private val answers = Channel<Result<List<BridgeFastValueChange>>>(Channel.UNLIMITED)

        var cancelled = false
            private set

        fun change(vararg values: Pair<String, BridgeFastValue?>) {
            answers.trySend(Result.success(values.map { (key, value) -> BridgeFastValueChange(key.encodeToByteArray(), value) }))
        }

        fun fail(error: BridgeException) {
            answers.trySend(Result.failure(error))
        }

        override suspend fun next(): List<BridgeFastValueChange> = answers.receive().getOrThrow()

        override fun cancel() {
            cancelled = true
            answers.close(BridgeException.Cancelled())
        }
    }
}
