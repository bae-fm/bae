package fm.bae.app.fakecore

import uniffi.bae_bridge_playback.BridgeNowPlayingDisplay
import uniffi.bae_bridge_playback.BridgeNowPlayingTrack
import uniffi.bae_bridge_playback.BridgePlaybackContext
import uniffi.bae_bridge_playback.BridgePlaybackPauseReason
import uniffi.bae_bridge_playback.BridgePlaybackSourceKind
import uniffi.bae_bridge_playback.BridgePlaybackValueState
import uniffi.bae_bridge_playback.BridgePlaybackValues
import uniffi.bae_bridge_playback.BridgePlayingTrack
import uniffi.bae_bridge_playback.BridgeQueueEntry
import uniffi.bae_bridge_playback.BridgeQueueStatus
import uniffi.bae_bridge_playback.BridgeRemotePlayback
import uniffi.bae_bridge_playback.BridgeRepeatMode
import uniffi.bae_bridge_playback.BridgeUpcomingView
import uniffi.bae_bridge_playback.UpcomingCountSubscription
import uniffi.bae_bridge_playback.UpcomingViewSubscription
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgePlayOutcome
import uniffi.bae_bridge_playback.NoHandle as PlaybackNoHandle

/**
 * A player over a library's tracks: what it plays, which track is playing, and whether it is paused. Each call that
 * changes them (a play, a pause, a resume, a skip, a removal from the queue) changes the state and delivers each read
 * the change reaches to the app, once, when the read's value differs from the one it last delivered, as core's live
 * queries do. The calls the base fake records stay recorded.
 *
 * The queue is one context: the tracks a play started with, the playing one among them, and the tracks after it as the
 * queue's tail. Up Next holds nothing.
 */
internal class FakePlayer(
    private val releaseTracks: (releaseId: String) -> List<BridgeListedTrack> = { RunLibrary.tracks.filter { t -> t.display.releaseId == it } },
    private val trackById: (trackId: String) -> BridgeListedTrack? = { id -> RunLibrary.tracks.firstOrNull { it.trackId == id } },
) : FakePlayback() {
    private val lock = Any()
    private var kind = BridgePlaybackSourceKind.RELEASE
    private var tracks: List<BridgeListedTrack> = emptyList()
    private var index = 0
    private var playing = false
    private var paused = false
    private var shuffled = false

    private val statusReads = mutableListOf<FakeQueueStatusSubscription>()
    private val upNextReads = mutableListOf<FakeUpNextSubscription>()
    private val sessionReads = mutableListOf<FakeSessionUpNextSubscription>()
    private val countReads = mutableListOf<FakeUpcomingCountSubscription>()
    private val viewReads = mutableListOf<FakeUpcomingViewSubscription>()

    private var deliveredValues: BridgePlaybackValues? = null
    private var deliveredStatus: BridgeQueueStatus? = null
    private var deliveredSession: List<BridgeQueueEntry>? = null
    private var deliveredCount: ULong? = null

    /** The transport and queue calls the app made, in order, by name and what they name. */
    val transportCalls = mutableListOf<String>()

    init {
        synchronized(lock) { publish() }
    }

    override fun subscribeQueueStatus(): FakeQueueStatusSubscription =
        synchronized(lock) { FakeQueueStatusSubscription().also { statusReads += it; deliveredStatus?.let(it::deliver) } }

    override fun subscribeUpNext(): FakeUpNextSubscription =
        synchronized(lock) { FakeUpNextSubscription().also { upNextReads += it; it.deliver(emptyList()) } }

    override fun subscribeSessionUpNext(limit: UInt): FakeSessionUpNextSubscription =
        synchronized(lock) { FakeSessionUpNextSubscription().also { sessionReads += it; deliveredSession?.let(it::deliver) } }

    override fun subscribeUpcomingCount(shuffled: Boolean): UpcomingCountSubscription =
        synchronized(lock) { FakeUpcomingCountSubscription().also { countReads += it; it.deliver(tail().size.toULong()) } }

    override fun subscribeUpcomingView(
        shuffled: Boolean,
        first: ULong,
        last: ULong,
    ): UpcomingViewSubscription =
        synchronized(lock) { FakeUpcomingViewSubscription(first.toInt()..last.toInt()).also { viewReads += it; it.deliver(tail()) } }

    /** Start playing [tracks] from [startIndex] as the context of [kind]. */
    fun play(
        kind: BridgePlaybackSourceKind,
        tracks: List<BridgeListedTrack>,
        startIndex: Int,
        shuffled: Boolean,
    ) = synchronized(lock) {
        this.kind = kind
        this.tracks = tracks
        this.index = startIndex
        this.shuffled = shuffled
        playing = tracks.isNotEmpty()
        paused = false
        publish()
    }

    override suspend fun playRelease(
        releaseId: String,
        startTrackId: String?,
        shuffle: Boolean,
    ): BridgePlayOutcome {
        super.playRelease(releaseId, startTrackId, shuffle)
        val release = releaseTracks(releaseId)
        play(BridgePlaybackSourceKind.RELEASE, release, release.indexOfFirst { it.trackId == startTrackId }.coerceAtLeast(0), shuffle)
        return BridgePlayOutcome.Playing
    }

    override suspend fun playTracks(
        trackIds: List<String>,
        startIndex: UInt,
    ): BridgePlayOutcome {
        super.playTracks(trackIds, startIndex)
        play(BridgePlaybackSourceKind.TRACKS, trackIds.map { checkNotNull(trackById(it)) { "no track $it" } }, startIndex.toInt(), false)
        return BridgePlayOutcome.Playing
    }

    override fun pause() {
        super.pause()
        synchronized(lock) {
            if (playing) paused = true
            publish()
        }
    }

    override fun resume() {
        super.resume()
        synchronized(lock) {
            paused = false
            publish()
        }
    }

    override fun nextTrack() {
        synchronized(lock) {
            transportCalls += "nextTrack"
            if (index + 1 < tracks.size) index++ else playing = false
            publish()
        }
    }

    override fun previousTrack() {
        synchronized(lock) {
            transportCalls += "previousTrack"
            index = maxOf(0, index - 1)
            publish()
        }
    }

    override suspend fun skipToEntry(entryId: String) {
        synchronized(lock) {
            transportCalls += "skipToEntry $entryId"
            index = tracks.indexOfFirst { entryIdOf(it) == entryId }.also { check(it >= 0) { "no queue entry $entryId" } }
            paused = false
            publish()
        }
    }

    override suspend fun removeEntry(entryId: String) {
        synchronized(lock) {
            transportCalls += "removeEntry $entryId"
            val at = tracks.indexOfFirst { entryIdOf(it) == entryId }
            check(at > index) { "no queued entry $entryId" }
            tracks = tracks.filterIndexed { place, _ -> place != at }
            publish()
        }
    }

    /** The queue's tracks after the playing one. */
    private fun tail(): List<BridgeQueueEntry> =
        if (playing) tracks.drop(index + 1).map { BridgeQueueEntry(entryIdOf(it), it) } else emptyList()

    private fun entryIdOf(track: BridgeListedTrack) = "entry-${track.trackId}"

    /** Deliver each read whose value the change moved. */
    private fun publish() {
        val track = tracks.getOrNull(index)?.takeIf { playing }
        val state =
            if (track == null) {
                BridgePlaybackValueState.Stopped
            } else {
                val now = BridgeNowPlayingTrack(BridgePlayingTrack(track.trackId, track.durationMs), BridgeNowPlayingDisplay.Library(track))
                if (paused) BridgePlaybackValueState.Paused(now, BridgePlaybackPauseReason.Manual) else BridgePlaybackValueState.Playing(now)
            }
        val values = BridgePlaybackValues(state, volume = 1f, isMuted = false, remote = BridgeRemotePlayback.Local, failure = null)
        if (values != deliveredValues) playbackValues.deliver(values)
        deliveredValues = values

        val tail = tail()
        val status =
            BridgeQueueStatus(
                context = if (playing) BridgePlaybackContext(kind = kind, sourceTitle = null) else null,
                shuffled = shuffled,
                repeatMode = BridgeRepeatMode.OFF,
                hasNext = tail.isNotEmpty(),
                hasPrevious = playing && index > 0,
                upNextCount = 0u,
                isEmpty = tail.isEmpty(),
            )
        if (status != deliveredStatus) statusReads.forEach { it.deliver(status) }
        deliveredStatus = status

        val session = tail.take(SESSION_UP_NEXT_LIMIT)
        if (session != deliveredSession) sessionReads.forEach { it.deliver(session) }
        deliveredSession = session

        val count = tail.size.toULong()
        if (count != deliveredCount) countReads.forEach { it.deliver(count) }
        deliveredCount = count
        viewReads.forEach { it.deliver(tail) }
    }

    /** The tail's window around the rows on screen: three screens, from a screen above them. */
    class UpcomingWindow(
        private var shown: IntRange,
    ) {
        fun show(rows: IntRange) {
            shown = rows
        }

        fun of(tail: List<BridgeQueueEntry>): BridgeUpcomingView {
            val screen = shown.last - shown.first + 1
            val start = minOf(maxOf(0, shown.first - screen), tail.size)
            return BridgeUpcomingView(start.toULong(), tail.subList(start, minOf(start + 3 * screen, tail.size)))
        }
    }

    private companion object {
        /** The most tracks the system media session lists after the playing one, as the app asks for them. */
        const val SESSION_UP_NEXT_LIMIT = 100
    }
}

/** How many tracks come after the playing one, a value at a time a test hands the app. */
internal class FakeUpcomingCountSubscription : UpcomingCountSubscription(PlaybackNoHandle) {
    private val pulls = PullChannel<ULong>()

    fun deliver(count: ULong) = pulls.deliver(count)

    override suspend fun next(): ULong = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** The queue's tail through a window around the rows the app reports on screen. */
internal class FakeUpcomingViewSubscription(
    shown: IntRange,
) : UpcomingViewSubscription(PlaybackNoHandle) {
    private val pulls = PullChannel<BridgeUpcomingView>()
    private val window = FakePlayer.UpcomingWindow(shown)
    private var tail: List<BridgeQueueEntry> = emptyList()
    private var delivered: BridgeUpcomingView? = null

    /** Deliver the window over [tail] when it differs from the one last delivered. */
    fun deliver(tail: List<BridgeQueueEntry>) {
        this.tail = tail
        val view = window.of(tail)
        if (view != delivered) pulls.deliver(view)
        delivered = view
    }

    override fun setVisible(
        first: ULong,
        last: ULong,
    ) {
        window.show(first.toInt()..last.toInt())
        deliver(tail)
    }

    override suspend fun next(): BridgeUpcomingView = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}
