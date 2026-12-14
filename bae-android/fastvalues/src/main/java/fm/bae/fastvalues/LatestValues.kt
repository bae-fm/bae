package fm.bae.fastvalues

import androidx.annotation.VisibleForTesting
import fm.bae.screensubscription.ScreenSubscription
import fm.bae.screensubscription.UnansweredReads
import fm.bae.screensubscription.pulled
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.launch
import uniffi.bae_bridge.AppHandleInterface
import uniffi.bae_bridge.BridgeActivityLine
import uniffi.bae_bridge.BridgeClosingProgress
import uniffi.bae_bridge.BridgeFastValue
import uniffi.bae_bridge.BridgeLibraryClosing
import uniffi.bae_bridge.BridgeLibraryOpening
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge.BridgeTrackBuffered
import uniffi.bae_bridge.FastValueStream
import uniffi.bae_bridge_playback.BridgePlaybackInterface
import uniffi.bae_bridge_playback.TrackBufferedStream
import uniffi.bae_bridge_shared.BridgeBootstrapStep
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeOpenProgress
import uniffi.bae_bridge_shared.BridgeSetupProgress
import uniffi.bae_bridge_shared.BridgeStorageSetupProgress
import uniffi.bae_bridge_sync.BridgeStorageSetupRun
import uniffi.bae_bridge_sync.BridgeStorageSetupStream
import uniffi.bae_bridge_transfers.BridgeDownloadTransferProgress
import uniffi.bae_bridge_transfers.BridgeTransfersFastValue
import uniffi.bae_bridge_transfers.TransfersFastValueStream
import java.util.concurrent.ConcurrentHashMap

// The one place the app touches the bridge's fast value streams: values core
// sends many times a second (transfer bytes and rates, how much of the playing
// track is here, a library open's steps, where a restore or join stands)
// arrive at most four times a second for each key, pulled through a
// ScreenSubscription as every screen value is, and the stream hands each one
// on the main thread to the Views following its key (ValueFollowing), which
// glide to it. App code passes streams and sources around; no Compose state
// holds a value. scripts/fast-value-stream-boundary.py keeps every other file
// off the bridge's streams.

/**
 * One component's fast stream as the pulls read it: each [next] answers the keys
 * that changed with their values, a key with none having gone.
 */
internal class FastPulls(
    val next: suspend () -> List<Pair<ByteArray, Any?>>,
    val cancel: () -> Unit,
)

internal fun FastValueStream.pulls() = FastPulls({ next().map { it.key to it.value } }, ::cancel)

internal fun TrackBufferedStream.pulls() = FastPulls({ next().map { it.key to it.value } }, ::cancel)

internal fun TransfersFastValueStream.pulls() = FastPulls({ next().map { it.key to it.value } }, ::cancel)

internal fun BridgeStorageSetupStream.pulls() = FastPulls({ next().map { it.key to it.value } }, ::cancel)

/**
 * The values of each key of one fast stream, handed to the Views that draw a
 * key. Until it is fed it holds nothing, and a shot's holds fixed values that
 * nothing feeds. It keeps each key's latest value, so a View that starts to
 * follow a key shows what the key holds at once.
 */
class LatestStream<V : Any> private constructor(
    values: Map<String, V>?,
    private val read: (Any) -> V?,
) {
    /** Whether the stream holds a shot's or a test's values, which nothing feeds. */
    private val fixed = values != null

    /** Each key's latest value; the main thread writes it. */
    private val values: MutableMap<String, V> = ConcurrentHashMap(values.orEmpty())

    internal val routes = KeyRoutes<V>()

    @Volatile private var fed = false

    /** One key of the stream, for the View that draws it. */
    fun source(key: String): LatestSource<V> = LatestSource(this, key)

    internal fun latest(key: String): V? = values[key]

    /**
     * A test's write of [key] into a stream [written] made, which reaches the
     * Views following the key at once, as a pulled value does; called on the
     * main thread. App code never writes a stream; only core does.
     */
    @VisibleForTesting
    fun write(
        key: String,
        value: V?,
    ) {
        check(fixed) { "only a written stream is written" }
        val held = if (value == null) values.remove(key) else values.put(key, value)
        if (held != value) routes.hand(key, value)
    }

    /** Take the changes a pull answers: keep each key's latest value and hand it to the Views following the key. */
    private fun take(changes: List<Pair<ByteArray, Any?>>) {
        for ((bytes, pulled) in changes) {
            val key = bytes.decodeToString()
            val value = pulled?.let { checkNotNull(read(it)) { "a stream was fed $it" } }
            if (value == null) values.remove(key) else values[key] = value
            routes.hand(key, value)
        }
    }

    /** The feed ended: hold nothing, and hand every View following a key nothing. */
    private fun empty() {
        values.clear()
        routes.handEveryKeyNothing()
    }

    /**
     * Hold what [open] starts feeding, pulling its values in [scope] until the
     * returned feed is cancelled, and handing each to the Views following its
     * key on the main thread. [onError] hears each failed read on the main
     * thread, and the pulls go on.
     */
    internal fun fed(
        scope: CoroutineScope,
        onError: (BridgeException) -> Unit,
        open: () -> FastPulls,
    ): LatestFeed {
        check(!fixed && !fed) { "a stream is fed twice" }
        val stream = open()
        fed = true
        // A stream answers only once a value is due, so it owes the app no value while nothing moves.
        // How many values core sends while a call runs depends on how long the call takes, so an interaction test,
        // which has the answers held, is handed none, and counts the same work in every run.
        val reads = scope.coroutineContext[UnansweredReads]
        val pulls =
            ScreenSubscription.ofChanges(
                pulled(stream.next, stream.cancel),
                scope,
                { changes -> if (reads?.holdsAnswers != true) take(changes) },
                onError,
            )
        // The feed's end reaches the Views on the main thread, as each pulled value does, even once its scope ends.
        return LatestFeed(pulls) { scope.launch(NonCancellable + Dispatchers.Main.immediate) { empty() } }
    }

    companion object {
        /** A stream a test writes through [write], in place of core. */
        @VisibleForTesting
        fun <V : Any> written(): LatestStream<V> = LatestStream(emptyMap()) { null }

        /** Each downloading release's bytes and rate, by release id; a shot's holds [values], fed by nothing. */
        fun downloads(values: Map<String, BridgeDownloadTransferProgress>? = null) =
            LatestStream(values) { (it as? BridgeTransfersFastValue.Download)?.progress }

        /**
         * The share of each Activity transfer line's batch bytes done, from 0 to 1, by the line's
         * [streamKey]; a shot's stream holds [values] and nothing feeds it.
         */
        fun activityBars(values: Map<BridgeActivityLine, Double>? = null): LatestStream<Double> =
            LatestStream(values?.mapKeys { it.key.streamKey }) { (it as? BridgeFastValue.BatchShare)?.fraction }

        /**
         * The parts of the playing track whose bytes this device holds, by track id; a shot's
         * holds [values] and nothing feeds it.
         */
        fun trackBuffered(values: Map<String, BridgeTrackBuffered>? = null) = LatestStream(values) { it as? BridgeTrackBuffered }

        /**
         * The counted step a restore, join or reset runs, opening or loading, while it runs one; a shot's holds
         * [value], fed by nothing.
         */
        fun bootstrapSteps(value: BridgeBootstrapStep? = null): LatestStream<BridgeBootstrapStep> =
            LatestStream(value?.let { mapOf(ONLY_KEY to it) }) {
                (it as? BridgeFastValue.BootstrapStep)?.step
            }

        /** How far a library's open has come, while it runs a step; a shot's holds [value], fed by nothing. */
        fun openProgress(value: BridgeOpenProgress? = null): LatestStream<BridgeOpenProgress> =
            LatestStream(value?.let { mapOf(ONLY_KEY to it) }) {
                (it as? BridgeFastValue.OpenProgress)?.progress
            }

        /** How far a setup call has come, while it runs a step; a shot's holds [value], fed by nothing. */
        fun setupProgress(value: BridgeSetupProgress? = null): LatestStream<BridgeSetupProgress> =
            LatestStream(value?.let { mapOf(ONLY_KEY to it) }) {
                (it as? BridgeFastValue.SetupProgress)?.progress
            }

        /** How far a storage setup has come, while it runs a step; a shot's holds [value], fed by nothing. */
        fun storageSetupProgress(value: BridgeStorageSetupProgress? = null): LatestStream<BridgeStorageSetupProgress> =
            LatestStream(value?.let { mapOf(ONLY_KEY to it) }) { it as? BridgeStorageSetupProgress }

        /** The step a library's close runs, while it runs one; a shot's holds [value], fed by nothing. */
        fun closingSteps(value: BridgeClosingProgress? = null): LatestStream<BridgeClosingProgress> =
            LatestStream(value?.let { mapOf(ONLY_KEY to it) }) {
                (it as? BridgeFastValue.ClosingStep)?.progress
            }
    }
}

/** The key a stream that holds one value holds it under. */
private const val ONLY_KEY = ""

/** The key core's stream of the Activity bars holds this line's bar under: the line's number as decimal text. */
val BridgeActivityLine.streamKey: String get() = value.toString()

/** The value of a stream that holds one, for the View that draws it. */
val <V : Any> LatestStream<V>.only: LatestSource<V> get() = source(ONLY_KEY)

// Each feed is pulled in the scope it is handed, the one it lives in. A
// stream's failed read is a bug, which its caller reports through `reportBug`.

/** Fill from core. */
@JvmName("feedDownloadTransfers")
fun LatestStream<BridgeDownloadTransferProgress>.feed(
    appHandle: AppHandleInterface,
    scope: CoroutineScope,
    reportBug: (BridgeException) -> Unit,
): LatestFeed = fed(scope, reportBug) { appHandle.transfers().feedDownloadTransfers().pulls() }

/** Fill with the steps of the open [opening] is handed to. */
@JvmName("feedOpenProgress")
fun LatestStream<BridgeOpenProgress>.feed(
    opening: BridgeLibraryOpening,
    scope: CoroutineScope,
    reportBug: (BridgeException) -> Unit,
): LatestFeed = fed(scope, reportBug) { opening.feedOpenSteps().pulls() }

/** Fill with the steps of the close [closing] is handed to. */
@JvmName("feedClosingSteps")
fun LatestStream<BridgeClosingProgress>.feed(
    closing: BridgeLibraryClosing,
    scope: CoroutineScope,
    reportBug: (BridgeException) -> Unit,
): LatestFeed = fed(scope, reportBug) { closing.feedClosingSteps().pulls() }

/** Fill with the steps of the setup call [setup] is handed to. */
@JvmName("feedSetupProgress")
fun LatestStream<BridgeSetupProgress>.feed(
    setup: BridgeLibrarySetup,
    scope: CoroutineScope,
    reportBug: (BridgeException) -> Unit,
): LatestFeed = fed(scope, reportBug) { setup.feedSetupSteps().pulls() }

/** Fill with the steps of the storage setup [setup] is handed to. */
@JvmName("feedStorageSetupProgress")
fun LatestStream<BridgeStorageSetupProgress>.feed(
    setup: BridgeStorageSetupRun,
    scope: CoroutineScope,
    reportBug: (BridgeException) -> Unit,
): LatestFeed = fed(scope, reportBug) { setup.feedSetupSteps().pulls() }

/** Fill with the counted steps of the restore, join or reset [setup] is handed to. */
@JvmName("feedBootstrapSteps")
fun LatestStream<BridgeBootstrapStep>.feed(
    setup: BridgeLibrarySetup,
    scope: CoroutineScope,
    reportBug: (BridgeException) -> Unit,
): LatestFeed = fed(scope, reportBug) { setup.feedSetupSteps().pulls() }

/** Fill from core. */
@JvmName("feedActivityBars")
fun LatestStream<Double>.feed(
    appHandle: AppHandleInterface,
    scope: CoroutineScope,
    reportBug: (BridgeException) -> Unit,
): LatestFeed = fed(scope, reportBug) { appHandle.feedActivityBars().pulls() }

/** Fill from core. */
@JvmName("feedTrackBuffered")
fun LatestStream<BridgeTrackBuffered>.feed(
    playback: BridgePlaybackInterface,
    scope: CoroutineScope,
    reportBug: (BridgeException) -> Unit,
): LatestFeed = fed(scope, reportBug) { playback.feedTrackBuffered().pulls() }

/** A fed stream's feed, which stops when cancelled; the stream then holds nothing. */
class LatestFeed internal constructor(
    private val pulls: ScreenSubscription<List<Pair<ByteArray, Any?>>>,
    private val ended: () -> Unit,
) {
    /** Stop pulling and cancel the stream. */
    fun cancel() {
        pulls.stop()
        ended()
    }
}

/** The Views following each key of one stream, each handed every new value of its key on the main thread. */
internal class KeyRoutes<V : Any> {
    private val byKey = HashMap<String, MutableList<(V?) -> Unit>>()

    /** Hand [hand] each new value of [key] until [remove]. */
    fun add(
        key: String,
        hand: (V?) -> Unit,
    ) {
        byKey.getOrPut(key) { mutableListOf() }.add(hand)
    }

    fun remove(
        key: String,
        hand: (V?) -> Unit,
    ) {
        val hands = byKey[key] ?: return
        hands.remove(hand)
        if (hands.isEmpty()) byKey.remove(key)
    }

    /** Hand [value] to the Views following [key]. */
    fun hand(
        key: String,
        value: V?,
    ) {
        byKey[key]?.toList()?.forEach { it(value) }
    }

    /** Hand every following View nothing: the stream ended. */
    fun handEveryKeyNothing() {
        byKey.values.flatMap { it.toList() }.forEach { it(null) }
    }
}
