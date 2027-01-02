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
import uniffi.bae_bridge_playback.BridgeQueueGap
import uniffi.bae_bridge_playback.BridgeQueueLane
import uniffi.bae_bridge_playback.BridgeQueueStatus
import uniffi.bae_bridge_playback.BridgeRemotePlayback
import uniffi.bae_bridge_playback.BridgeRepeatMode
import uniffi.bae_bridge_playback.BridgeUpcomingView
import uniffi.bae_bridge_playback.UpcomingCountSubscription
import uniffi.bae_bridge_playback.UpcomingViewSubscription
import uniffi.bae_bridge_shared.BridgeCurrentTrackState
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgePlayOutcome
import uniffi.bae_bridge_shared.BridgeRowsOnScreen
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
    private val line: AnswerLine?,
    private val tracksById: Map<String, BridgeListedTrack>,
    private val warn: (String) -> Unit,
) : FakePlayback(line) {
    private val lock = Any()
    private var kind = BridgePlaybackSourceKind.RELEASE
    private var context: List<BridgeQueueEntry> = emptyList()
    private var index = -1
    private var playingFromUpNext: BridgeListedTrack? = null
    private var playing = false
    private var paused = false
    private var shuffled = false
    private var muted = false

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
        rows: BridgeRowsOnScreen,
    ): UpcomingViewSubscription =
        synchronized(lock) {
            FakeUpcomingViewSubscription(line, rows.first.toInt()..rows.last.toInt()).also {
                viewReads += it
                it.deliver(tail())
            }
        }

    /** The rows on screen the app last told the upcoming view; null until it tells them. */
    val reportedUpcoming: BridgeRowsOnScreen? get() = synchronized(lock) { viewReads.last().reported }

    /** The entry of the upcoming track that the view follows, the one the app last reported as its top row. */
    val followedUpcoming: String? get() = synchronized(lock) { viewReads.last().followed }

    /** A sync adds [tracks] to the context, right after the playing one. */
    fun syncAddsNext(tracks: List<BridgeListedTrack>) {
        synchronized(lock) {
            val added = tracks.map { BridgeQueueEntry("entry-${++nextEntry}", it) }
            context = context.take(index + 1) + added + context.drop(index + 1)
            publish()
        }
    }

    /** Start a context whose tracks and starting index the caller has resolved. */
    fun startPlaying(
        kind: BridgePlaybackSourceKind,
        tracks: List<BridgeListedTrack>,
        startIndex: Int,
        shuffled: Boolean,
    ): BridgePlayOutcome {
        synchronized(lock) {
            this.kind = kind
            context = tracks.map { BridgeQueueEntry("entry-${++nextEntry}", it) }
            index = startIndex
            upNext = emptyList()
            playingFromUpNext = null
            this.shuffled = shuffled
            playing = true
            paused = false
            publish()
        }
        return BridgePlayOutcome.Playing
    }

    override suspend fun playRelease(
        releaseId: String,
        startTrackId: String?,
        shuffle: Boolean,
    ): BridgePlayOutcome {
        super.playRelease(releaseId, startTrackId, shuffle)
        val release = tracksById.values.filter { it.display.releaseId == releaseId }
        if (release.isEmpty()) return BridgePlayOutcome.NothingToPlay
        val start = if (startTrackId == null) 0 else release.indexOfFirst { it.trackId == startTrackId }
        if (start < 0) return BridgePlayOutcome.StartMissing
        return startPlaying(BridgePlaybackSourceKind.RELEASE, release, start, shuffle)
    }

    override suspend fun playTracks(
        trackIds: List<String>,
        startIndex: UInt,
    ): BridgePlayOutcome {
        super.playTracks(trackIds, startIndex)
        if (trackIds.isEmpty()) return BridgePlayOutcome.NothingToPlay
        val requested = trackIds.map(tracksById::get)
        val start = startIndex.toInt()
        if (requested.getOrNull(start) == null) return BridgePlayOutcome.StartMissing

        val tracks =
            requested.mapIndexedNotNull { position, track ->
                track ?: missingTrack("play", trackIds[position])
            }
        val cursor = requested.subList(0, start).count { it != null }
        startPlaying(BridgePlaybackSourceKind.TRACKS, tracks, cursor, shuffled = false)
        val omitted = requested.size - tracks.size
        return if (omitted == 0) BridgePlayOutcome.Playing else BridgePlayOutcome.PlayingWithoutTracks(omitted.toUInt())
    }

    private fun missingTrack(
        method: String,
        id: String,
    ): Nothing? {
        warn("$method skipped missing track $id")
        return null
    }

    override suspend fun addNext(trackIds: List<String>): UInt {
        super.addNext(trackIds)
        return enqueue(trackIds, atFront = true, method = "addNext")
    }

    override suspend fun addToQueue(trackIds: List<String>): UInt {
        super.addToQueue(trackIds)
        return enqueue(trackIds, atFront = false, method = "addToQueue")
    }

    private fun enqueue(
        trackIds: List<String>,
        atFront: Boolean,
        method: String,
    ): UInt {
        val tracks = trackIds.mapNotNull { tracksById[it] ?: missingTrack(method, it) }
        if (tracks.isEmpty()) return 0u
        synchronized(lock) {
            val added = tracks.map { BridgeQueueEntry("next-${++nextEntry}", it) }
            upNext = if (atFront) added + upNext else upNext + added
            publish()
        }
        return tracks.size.toUInt()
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
                if (index + 1 < context.size) index++ else playing = false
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
            val (lane, position) = locateEntry(entryId, "skipToEntry") ?: return@synchronized
            when (lane) {
                BridgeQueueLane.MANUAL -> {
                    playUpNext(position)
                }

                BridgeQueueLane.CONTEXT -> {
                    index = position
                    playingFromUpNext = null
                    playing = true
                    paused = false
                }
            }
            publish()
        }
    }

    override suspend fun removeEntry(entryId: String) {
        synchronized(lock) {
            transportCalls += "removeEntry $entryId"
            val (lane, position) = locateEntry(entryId, "removeEntry") ?: return@synchronized
            when (lane) {
                BridgeQueueLane.MANUAL -> {
                    upNext = upNext.filterIndexed { place, _ -> place != position }
                }

                BridgeQueueLane.CONTEXT -> {
                    context = context.filterIndexed { place, _ -> place != position }
                    if (position == index && playingFromUpNext == null) playing = false
                    if (position <= index) index--
                }
            }
            publish()
        }
    }

    /** What a mute fails with; null while no test makes it fail. */
    var muteFailure: BridgeException? = null

    override suspend fun setMuted(muted: Boolean) {
        synchronized(lock) {
            transportCalls += "setMuted $muted"
            muteFailure?.let { throw it }
            this.muted = muted
            publish()
        }
    }

    /** What a Clear up next fails with; null while no test makes it fail. */
    var clearUpNextFailure: BridgeException? = null

    override suspend fun clearUpNext() {
        clearUpNextFailure?.let { throw it }
        super.clearUpNext()
    }

    /** What a reorder fails with; null while no test makes it fail. */
    var reorderFailure: BridgeException? = null

    override suspend fun reorderEntry(
        entryId: String,
        gap: BridgeQueueGap,
    ): ULong? {
        synchronized(lock) {
            transportCalls += "reorderEntry $entryId"
            reorderFailure?.let { throw it }
            val (lane, position) = locateEntry(entryId, "reorderEntry") ?: return null
            if (lane != BridgeQueueLane.CONTEXT) unfaked("reorderEntry of the Up Next entry $entryId")
            val moved = context[position]
            val rest = context - moved

            fun placeOf(id: String) = rest.indexOfFirst { it.entryId == id }.also { check(it >= 0) { "no queue entry $id" } }
            val to =
                when (gap) {
                    is BridgeQueueGap.Above -> placeOf(gap.entryId)
                    is BridgeQueueGap.Between -> placeOf(gap.below)
                    is BridgeQueueGap.Below -> placeOf(gap.entryId) + 1
                }
            context = rest.take(to) + moved + rest.drop(to)
            publish()
            return (position - index - 1).toULong()
        }
    }

    private data class EntryPosition(
        val lane: BridgeQueueLane,
        val position: Int,
    )

    private fun locateEntry(
        entryId: String,
        method: String,
    ): EntryPosition? {
        if (entryId.substringAfter('-', "").toIntOrNull()?.let { it > 0 } != true) {
            unfaked("$method for queue entry $entryId")
        }
        val lane =
            when (entryId.substringBefore('-')) {
                "next" -> BridgeQueueLane.MANUAL
                "entry" -> BridgeQueueLane.CONTEXT
                else -> unfaked("$method for queue entry $entryId")
            }
        val entries =
            when (lane) {
                BridgeQueueLane.MANUAL -> upNext
                BridgeQueueLane.CONTEXT -> context
            }
        val position = entries.indexOfFirst { it.entryId == entryId }
        if (position >= 0) return EntryPosition(lane, position)
        warn("$method could not find queue entry $entryId")
        return null
    }

    /** Playing an Up Next entry consumes it and the entries before it, without moving the context cursor. */
    private fun playUpNext(at: Int) {
        playingFromUpNext = upNext[at].track
        upNext = upNext.drop(at + 1)
        playing = true
        paused = false
    }

    /** The queue's tracks after the playing one. */
    private fun tail(): List<BridgeQueueEntry> = context.drop(index + 1)

    /** Deliver each read whose value the change moved. */
    private fun publish() {
        val track = if (playing) playingFromUpNext ?: context[index].track else null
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
        val values = BridgePlaybackValues(state, volume = 1f, isMuted = muted, remote = BridgeRemotePlayback.Local, failure = null)
        valuesRead.publish(values)
        nameCurrentTrack(
            track?.let { FakeCurrentTrack(it.trackId, if (paused) BridgeCurrentTrackState.PAUSED else BridgeCurrentTrackState.PLAYING) },
        )

        val tail = tail()
        val status =
            BridgeQueueStatus(
                context = if (context.isNotEmpty()) BridgePlaybackContext(kind = kind, sourceTitle = null) else null,
                shuffled = shuffled,
                repeatMode = BridgeRepeatMode.OFF,
                hasNext = upNext.isNotEmpty() || tail.isNotEmpty(),
                hasPrevious = index > 0,
                isEmpty = tail.isEmpty() && upNext.isEmpty(),
            )
        statusRead.publish(status)
        upNextRead.publish(upNext)
        sessionRead.publish((upNext + tail).take(SESSION_UP_NEXT_LIMIT))
        countRead.publish(tail.size.toULong())
        viewReads.forEach { it.deliver(tail) }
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
    private var tail: List<BridgeQueueEntry> = emptyList()
    private val owed = OweOnChange(pulls::deliver)

    /** The rows on screen, which move with the row the screen keeps. */
    private val onScreen = FakeRowsOnScreen(shown)

    /** The rows on screen the app last reported; null until it reports. */
    var reported: BridgeRowsOnScreen? = null
        private set

    /** The entry the view follows. */
    val followed: String? get() = onScreen.keptId

    /** Deliver the window over [tail] when it differs from the one last delivered. */
    fun deliver(tail: List<BridgeQueueEntry>) {
        this.tail = tail
        val movedBy = onScreen.follow { id -> tail.indexOfFirst { it.entryId == id }.takeIf { it >= 0 } }
        val window = fakeWindow(onScreen.positions, tail.size)
        owed.owe(BridgeUpcomingView(window.start.toULong(), 1, window.of(tail), movedBy.toLong()))
    }

    override fun setVisible(rows: BridgeRowsOnScreen) {
        reported = rows
        onScreen.report(rows) { tail.getOrNull(it)?.entryId }
        deliver(tail)
    }

    override suspend fun next(): BridgeUpcomingView = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}
