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
 * The queue lists Up Next separately from the tracks after the playing one in its context.
 */
internal class FakePlayer(
    private val line: AnswerLine? = null,
    private val libraryTracks: List<BridgeListedTrack> = RunLibrary.tracks,
) : FakePlayback(line) {
    private val lock = Any()
    private var kind = BridgePlaybackSourceKind.RELEASE
    private var tracks: List<BridgeListedTrack> = emptyList()
    private var index = -1
    private var playingFromUpNext: BridgeListedTrack? = null
    private var playing = false
    private var paused = false
    private var shuffled = false

    private val viewReads = mutableListOf<FakeUpcomingViewSubscription>()

    private val valuesRead = Delivery<BridgePlaybackValues>().also { it.add(playbackValues::deliver) }
    private val statusRead = Delivery<BridgeQueueStatus>()
    private val upNextRead = Delivery<List<BridgeQueueEntry>>()
    private var upNext = emptyList<BridgeQueueEntry>()
    private var nextEntry = 0
    private val sessionRead = Delivery<List<BridgeQueueEntry>>()
    private val countRead = Delivery<ULong>()

    /** The transport and queue calls the app made, in order, by name and what they name. */
    val transportCalls = mutableListOf<String>()

    init {
        synchronized(lock) { publish() }
    }

    override fun subscribeQueueStatus(): FakeQueueStatusSubscription =
        synchronized(lock) { FakeQueueStatusSubscription(line).also { statusRead.add(it::deliver) } }

    override fun subscribeUpNext(): FakeUpNextSubscription =
        synchronized(lock) { FakeUpNextSubscription(line).also { upNextRead.add(it::deliver) } }

    override fun subscribeSessionUpNext(limit: UInt): FakeSessionUpNextSubscription =
        synchronized(lock) { FakeSessionUpNextSubscription(line).also { sessionRead.add(it::deliver) } }

    override fun subscribeUpcomingCount(shuffled: Boolean): UpcomingCountSubscription =
        synchronized(lock) { FakeUpcomingCountSubscription(line).also { countRead.add(it::deliver) } }

    override fun subscribeUpcomingView(
        shuffled: Boolean,
        first: ULong,
        last: ULong,
    ): UpcomingViewSubscription =
        synchronized(lock) {
            FakeUpcomingViewSubscription(line, first.toInt()..last.toInt()).also {
                viewReads += it
                it.deliver(tail())
            }
        }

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
        playingFromUpNext = null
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
        val release = libraryTracks.filter { it.display.releaseId == releaseId }
        val start =
            if (startTrackId == null) {
                0
            } else {
                release.indexOfFirst { it.trackId == startTrackId }.also {
                    check(
                        it >= 0,
                    ) { "no track $startTrackId on release $releaseId" }
                }
            }
        play(BridgePlaybackSourceKind.RELEASE, release, start, shuffle)
        return BridgePlayOutcome.Playing
    }

    override suspend fun playTracks(
        trackIds: List<String>,
        startIndex: UInt,
    ): BridgePlayOutcome {
        super.playTracks(trackIds, startIndex)
        play(
            BridgePlaybackSourceKind.TRACKS,
            trackIds.map { id ->
                track(id)
            },
            startIndex.toInt(),
            false,
        )
        return BridgePlayOutcome.Playing
    }

    private fun track(id: String) = libraryTracks.single { it.trackId == id }

    override suspend fun addNext(trackIds: List<String>): UInt {
        val count = super.addNext(trackIds)
        enqueue(trackIds, atFront = true)
        return count
    }

    override suspend fun addToQueue(trackIds: List<String>): UInt {
        val count = super.addToQueue(trackIds)
        enqueue(trackIds, atFront = false)
        return count
    }

    private fun enqueue(
        trackIds: List<String>,
        atFront: Boolean,
    ) = synchronized(lock) {
        val added = trackIds.map { BridgeQueueEntry("next-${++nextEntry}", track(it)) }
        upNext = if (atFront) added + upNext else upNext + added
        publish()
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
            if (upNext.isNotEmpty()) {
                playUpNext(0)
            } else {
                playingFromUpNext = null
                if (index + 1 < tracks.size) index++ else playing = false
            }
            publish()
        }
    }

    override fun previousTrack() {
        synchronized(lock) {
            transportCalls += "previousTrack"
            if (playingFromUpNext != null) {
                if (index < 0) return@synchronized
                playingFromUpNext = null
            } else {
                index = maxOf(0, index - 1)
            }
            publish()
        }
    }

    override suspend fun skipToEntry(entryId: String) {
        synchronized(lock) {
            transportCalls += "skipToEntry $entryId"
            val next = upNext.indexOfFirst { it.entryId == entryId }
            if (next >= 0) {
                playUpNext(next)
            } else {
                val at = tracks.indexOfFirst { entryIdOf(it) == entryId }
                if (at < 0) return@synchronized
                index = at
                playingFromUpNext = null
                playing = true
                paused = false
            }
            publish()
        }
    }

    override suspend fun removeEntry(entryId: String) {
        synchronized(lock) {
            transportCalls += "removeEntry $entryId"
            val next = upNext.indexOfFirst { it.entryId == entryId }
            if (next >= 0) {
                upNext = upNext.filterIndexed { place, _ -> place != next }
            } else {
                val at = tracks.indexOfFirst { entryIdOf(it) == entryId }
                if (at <= index || at < 0) return@synchronized
                tracks = tracks.filterIndexed { place, _ -> place != at }
            }
            publish()
        }
    }

    /** Playing an Up Next entry consumes it and the entries before it, without moving the context cursor. */
    private fun playUpNext(at: Int) {
        playingFromUpNext = upNext[at].track
        upNext = upNext.drop(at + 1)
        playing = true
        paused = false
    }

    /** The queue's tracks after the playing one. */
    private fun tail(): List<BridgeQueueEntry> =
        if (playing) tracks.drop(index + 1).map { BridgeQueueEntry(entryIdOf(it), it) } else emptyList()

    private fun entryIdOf(track: BridgeListedTrack) = "entry-${track.trackId}"

    /** Deliver each read whose value the change moved. */
    private fun publish() {
        val track = (playingFromUpNext ?: tracks.getOrNull(index)).takeIf { playing }
        val state =
            if (track == null) {
                BridgePlaybackValueState.Stopped
            } else {
                val now = BridgeNowPlayingTrack(BridgePlayingTrack(track.trackId, track.durationMs), BridgeNowPlayingDisplay.Library(track))
                if (paused) {
                    BridgePlaybackValueState.Paused(
                        now,
                        BridgePlaybackPauseReason.Manual,
                    )
                } else {
                    BridgePlaybackValueState.Playing(now)
                }
            }
        val values = BridgePlaybackValues(state, volume = 1f, isMuted = false, remote = BridgeRemotePlayback.Local, failure = null)
        valuesRead.publish(values)

        val tail = tail()
        val status =
            BridgeQueueStatus(
                context = if (playing && tracks.isNotEmpty()) BridgePlaybackContext(kind = kind, sourceTitle = null) else null,
                shuffled = shuffled,
                repeatMode = BridgeRepeatMode.OFF,
                hasNext = upNext.isNotEmpty() || tail.isNotEmpty(),
                hasPrevious = playing && (index > 0 || (index == 0 && playingFromUpNext != null)),
                upNextCount = upNext.size.toUInt(),
                isEmpty = tail.isEmpty() && upNext.isEmpty(),
            )
        statusRead.publish(status)
        upNextRead.publish(upNext)
        sessionRead.publish((upNext + tail).take(SESSION_UP_NEXT_LIMIT))
        countRead.publish(tail.size.toULong())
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
internal class FakeUpcomingCountSubscription(
    line: AnswerLine?,
) : UpcomingCountSubscription(PlaybackNoHandle) {
    private val pulls = PullChannel<ULong>(line)

    fun deliver(count: ULong) = pulls.deliver(count)

    override suspend fun next(): ULong = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

/** The queue's tail through a window around the rows the app reports on screen. */
internal class FakeUpcomingViewSubscription(
    line: AnswerLine?,
    shown: IntRange,
) : UpcomingViewSubscription(PlaybackNoHandle) {
    private val pulls = PullChannel<BridgeUpcomingView>(line)
    private val window = FakePlayer.UpcomingWindow(shown)
    private var tail: List<BridgeQueueEntry> = emptyList()
    private val owed = OweOnChange(pulls::deliver)

    /** Deliver the window over [tail] when it differs from the one last delivered. */
    fun deliver(tail: List<BridgeQueueEntry>) {
        this.tail = tail
        owed.owe(window.of(tail))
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
