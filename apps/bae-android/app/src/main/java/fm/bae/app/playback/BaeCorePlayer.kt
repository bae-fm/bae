package fm.bae.app.playback

import android.content.Context
import android.net.Uri
import android.os.Looper
import androidx.media3.common.C
import androidx.media3.common.MediaItem
import androidx.media3.common.MediaMetadata
import androidx.media3.common.Player
import androidx.media3.common.SimpleBasePlayer
import androidx.media3.common.util.Util
import com.google.common.util.concurrent.Futures
import com.google.common.util.concurrent.ListenableFuture
import com.google.common.util.concurrent.SettableFuture
import fm.bae.app.BaeLogger
import fm.bae.app.CoroutineAbout
import fm.bae.app.OpenLibraryHandle
import fm.bae.fastvalues.LatestStream
import kotlinx.coroutines.CoroutineName
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.channels.BufferOverflow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import uniffi.bae_bridge_playback.BridgeLoadingTrack
import uniffi.bae_bridge_playback.BridgeNowPlayingDisplay
import uniffi.bae_bridge_playback.BridgeNowPlayingTrack
import uniffi.bae_bridge_playback.BridgePlaybackPauseReason
import uniffi.bae_bridge_playback.BridgePlaybackSourceKind
import uniffi.bae_bridge_playback.BridgePlaybackTimeline
import uniffi.bae_bridge_playback.BridgePlaybackValueState
import uniffi.bae_bridge_playback.BridgePlaybackValues
import uniffi.bae_bridge_playback.BridgePlayingTrack
import uniffi.bae_bridge_playback.BridgeQueueEntry
import uniffi.bae_bridge_playback.BridgeQueueStatus
import uniffi.bae_bridge_playback.BridgeRepeatMode
import uniffi.bae_bridge_playback.BridgeTrackBuffered
import uniffi.bae_bridge_playback.BridgeUpNext
import uniffi.bae_bridge_shared.BridgeCreditLine
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgePlayOutcome

private const val TAG = "bae.BaeCorePlayer"
private val logger = BaeLogger(TAG)

/**
 * Media3 [Player] that mirrors the core's playback, which plays the audio itself,
 * so the [androidx.media3.session.MediaSession] and the in-app UI show what core
 * is doing. Transport commands go to core, and the value core publishes back
 * updates [State]; only an in-track seek shows its target before core confirms.
 */
@androidx.annotation.OptIn(androidx.media3.common.util.UnstableApi::class)
// One function takes in each of core's reads, and Media3's Player has a method for each command.
@Suppress("TooManyFunctions")
class BaeCorePlayer(
    applicationLooper: Looper,
    private val appHandle: OpenLibraryHandle,
    private val system: PlaybackSystem,
    /** The credit line in the person's language, for the media session's artist. */
    private val creditLineText: (BridgeCreditLine) -> String,
    private val scope: CoroutineScope,
    private val queueUpcomingSource: QueueUpcomingSource = QueueUpcomingSource(appHandle),
) : SimpleBasePlayer(applicationLooper) {
    val systemHooks =
        PlaybackSystemHooks(
            system = system,
            playback = appHandle.playbackArea,
            scope = scope,
            isPlaying = { _isPlaying.value },
            hasCurrentTrack = { currentMeta != null },
        )

    /** One track of the Media3 playlist, from a queue entry or, for the current
     *  track, from the playback value. */
    data class Meta(
        /** Null for the current track's metadata, which is not a queue entry. */
        val entryId: String?,
        val trackId: String,
        /** What the library shows of the track; a queue entry's is always in the library. */
        val display: BridgeNowPlayingDisplay,
    ) {
        /** The playlist item's id, which Media3 requires unique in a playlist: a
         *  queue entry's id, or the current track's. A track queued twice is two
         *  entries, so the track alone can't name an item. */
        val uid: Any get() = entryId ?: CurrentItem(trackId)
    }

    /** The current track's playlist item id, never equal to an entry's. */
    private data class CurrentItem(
        val trackId: String,
    )

    /** What the queue plays from (a release, a list of tracks or the library); its tracks come
     *  from [upcoming]. */
    internal data class ContextLane(
        val kind: BridgePlaybackSourceKind,
    )

    companion object {
        /**
         * The MediaSession playlist: the current track, then [entries], which
         * exclude it. A queued entry of the current track is an entry of its
         * own, which plays it again, so it stays where it is queued.
         */
        fun orderedMetas(
            entries: List<Meta>,
            current: Meta?,
        ): List<Meta> = listOfNotNull(current) + entries

        /**
         * An empty playlist is always [Player.STATE_IDLE]: [SimpleBasePlayer]
         * crashes on an empty playlist in STATE_BUFFERING.
         */
        fun playbackStateFor(
            transport: Transport,
            playlistIsEmpty: Boolean,
        ): Int =
            if (playlistIsEmpty) {
                Player.STATE_IDLE
            } else {
                when (transport) {
                    Transport.IDLE -> Player.STATE_IDLE
                    Transport.BUFFERING -> Player.STATE_BUFFERING
                    Transport.READY -> Player.STATE_READY
                }
            }

        /** The current track's [durationMs]; a queue entry's is unknown. */
        internal fun itemDurationMs(
            meta: Meta,
            durationMs: Long,
        ): Long {
            if (meta.entryId != null) return C.TIME_UNSET
            if (durationMs == C.TIME_UNSET) {
                logger.warning("itemDurationMs missing duration for current track ${meta.trackId}")
            }
            return durationMs
        }

        private fun mediaItemData(
            meta: Meta,
            durationMs: Long,
            artworkUri: Uri?,
            creditLineText: (BridgeCreditLine) -> String,
            context: Context,
        ): MediaItemData {
            val currentDurationMs = itemDurationMs(meta, durationMs)
            val metadata =
                mediaMetadata(
                    meta,
                    if (currentDurationMs == C.TIME_UNSET) null else currentDurationMs,
                    artworkUri,
                    creditLineText,
                    context,
                )
            return MediaItemData
                .Builder(meta.uid)
                .setMediaItem(
                    MediaItem
                        .Builder()
                        .setMediaId(meta.trackId)
                        .setMediaMetadata(metadata)
                        .build(),
                ).setMediaMetadata(metadata)
                .setDurationUs(
                    if (currentDurationMs == C.TIME_UNSET) C.TIME_UNSET else Util.msToUs(currentDurationMs),
                ).build()
        }

        /** The metadata Media3 shows for [meta]. For a track the library no longer holds, it shows the title core's
         *  catalog gives a removed track, with no artist or album. */
        fun mediaMetadata(
            meta: Meta,
            durationMs: Long?,
            artworkUri: Uri?,
            creditLineText: (BridgeCreditLine) -> String,
            context: Context,
        ): MediaMetadata {
            val library = meta.display.library
            return MediaMetadata
                .Builder()
                .setTitle(meta.display.title(context))
                .setArtist(library?.artistLine?.let { creditLineText(it) })
                .setAlbumTitle(library?.albumTitle)
                .setDurationMs(durationMs)
                .setMediaType(MediaMetadata.MEDIA_TYPE_MUSIC)
                .setIsPlayable(true)
                .setIsBrowsable(false)
                .setArtworkUri(artworkUri)
                .build()
        }
    }

    /** What the Media3 playlist is built from: the up-next [entries], the
     *  [current] track, and its duration ([C.TIME_UNSET] when unknown). */
    private data class PlaylistSource(
        val entries: List<Meta>,
        val current: Meta?,
        val durationMs: Long,
    )

    /** The Media3 playlist built from [source]. */
    private class Playlist(
        val source: PlaylistSource,
        /** The tracks in play order; see [orderedMetas]. */
        val metas: List<Meta>,
        /** The current track's index in [metas], or [C.INDEX_UNSET]. */
        val currentIndex: Int,
        /**
         * A [State] holding only the playlist. [getState] builds each state on it,
         * so while the playlist is unchanged every state carries the same
         * [androidx.media3.common.Timeline], and Media3's comparison of the old and
         * new state finds the timelines equal by identity instead of comparing
         * every item.
         */
        val state: State,
    )

    enum class Transport { IDLE, BUFFERING, READY }

    private var transport: Transport = Transport.IDLE
    private var playWhenReady: Boolean = false

    /** The up-next tracks in play order that core sends for the session (Up Next, then the context's tracks, at
     *  most [fm.bae.app.session.SESSION_UP_NEXT_LIMIT]), for the Media3 playlist. */
    private var entries: List<Meta> = emptyList()

    /** The queue's two sections, kept apart for the in-app queue. */
    private var manualEntries: List<BridgeQueueEntry> = emptyList()
    private var contextLane: ContextLane? = null

    /** The context's tail as the queue screen reads it, open while a screen shows it. */
    val upcoming = UpcomingTail(queueUpcomingSource, scope) { publish() }

    /** Whether the queue screen is showing the context's tail. */
    private var upcomingShown = false

    /** The current track's metadata, from the latest playback value; null when stopped. */
    private var currentMeta: Meta? = null

    /** The current track's id, read from [currentMeta]. */
    private val playingTrackId: String?
        get() = currentMeta?.trackId

    private var sidePausePrompt: SidePausePrompt? = null

    private val latestLine = MutableStateFlow<TimelineLine?>(null)

    /**
     * The latest library line core's timeline told, for the seek bars that move along it. It arrives on its own
     * subscription, so one can come before the value that makes its track current; it is folded in once that track
     * is.
     */
    val line: StateFlow<TimelineLine?> = latestLine.asStateFlow()
    private var hasNext: Boolean = false
    private var shuffled: Boolean = false

    /** Core's count of Up Next, which its last Up Next value gave with the entries. */
    private var upNextCount: UInt = 0u

    /** Whether core's last queue value says nothing is to play after the playing track; null before the first one. */
    private var queueIsEmpty: Boolean? = null
    private var hasPrevious: Boolean = false
    private var media3RepeatMode: Int = Player.REPEAT_MODE_OFF

    private val positionModel = PlaybackPositionModel()

    /** The latest playlist [currentPlaylist] built. */
    private var playlist: Playlist = playlistFor(PlaylistSource(emptyList(), null, C.TIME_UNSET))

    private val _nowPlaying = MutableStateFlow<NowPlaying?>(null)
    val nowPlaying: StateFlow<NowPlaying?> = _nowPlaying.asStateFlow()

    private val _isPlaying = MutableStateFlow(false)
    val isPlaying: StateFlow<Boolean> = _isPlaying.asStateFlow()

    /** Failed reads of the values and the queue this player mirrors, each until its next value. */
    val readFailures = PlaybackReadFailures()

    /**
     * Whether the transport shows pause: while a track plays, and while one
     * loads to play, which a press lands paused.
     */
    private val _isPlayingOrLoading = MutableStateFlow(false)
    val isPlayingOrLoading: StateFlow<Boolean> = _isPlayingOrLoading.asStateFlow()

    /** Whether core's load of a track waits on a download, for the arc around Play. */
    private val _waitsOnStorage = MutableStateFlow(false)
    val waitsOnStorage: StateFlow<Boolean> = _waitsOnStorage.asStateFlow()

    /** Whether core's load waits on a download; [publish] shows it. */
    private var loadWaitsOnStorage = false

    /**
     * The parts of the playing track whose bytes this device holds, by track
     * id, which the stream hands the seek bar: the session's
     * to feed.
     */
    val trackBuffered: LatestStream<BridgeTrackBuffered> = LatestStream.trackBuffered()

    // The in-app queue; the current track is not in it.
    private val _queue = MutableStateFlow(QueueProjection.EMPTY)
    val queue: StateFlow<QueueProjection> = _queue.asStateFlow()

    private val _repeatMode = MutableStateFlow(BridgeRepeatMode.OFF)
    val repeatMode: StateFlow<BridgeRepeatMode> = _repeatMode.asStateFlow()

    // Volume in [0,1].
    private val _volume = MutableStateFlow(1f)
    val volume: StateFlow<Float> = _volume.asStateFlow()

    private val _isMuted = MutableStateFlow(false)
    val isMuted: StateFlow<Boolean> = _isMuted.asStateFlow()

    // "N added to queue" events. No replay, so a collector that resubscribes
    // never shows an old one again.
    private val _queueItemsAdded =
        MutableSharedFlow<Int>(
            replay = 0,
            extraBufferCapacity = 8,
            onBufferOverflow = BufferOverflow.DROP_OLDEST,
        )
    val queueItemsAdded: SharedFlow<Int> = _queueItemsAdded.asSharedFlow()

    init {
        systemHooks.attach()
    }

    fun togglePlayPause() {
        if (_isPlayingOrLoading.value) pause() else play()
    }

    // ── Values and events from core, on the main thread ──

    fun applyValues(values: BridgePlaybackValues) {
        readFailures.valuesArrived()
        val previousTrackId = playingTrackId
        loadWaitsOnStorage = (values.state as? BridgePlaybackValueState.Loading)?.waitsOnStorage == true
        val becameActive =
            when (val state = values.state) {
                BridgePlaybackValueState.Stopped -> {
                    onStopped()
                    false
                }

                is BridgePlaybackValueState.Loading -> {
                    onLoading(state.track)
                }

                is BridgePlaybackValueState.Playing -> {
                    activate(Transport.READY, state.track)
                }

                is BridgePlaybackValueState.Paused -> {
                    applyPaused(state)
                    false
                }
            }
        latestLine.value
            ?.takeIf { playingTrackId != previousTrackId && it.trackId == playingTrackId }
            ?.let { fold(it) }
        _volume.value = values.volume
        _isMuted.value = values.isMuted
        publish()
        if (becameActive) {
            systemHooks.onPlaybackActivated()
        }
    }

    /**
     * Fold core's latest line into Media3's position: Media3 moves the position
     * on from the state's playing speed, so it is told only as playback leaves
     * the line it holds, which is when core sends one. Each line counts the
     * seeks playback has taken, so after a seek this player sent, the first
     * line to count it is at the seek's target.
     */
    fun applyTimeline(timeline: BridgePlaybackTimeline) {
        val line = timeline.library?.let { TimelineLine(it) }
        latestLine.value = line
        line ?: return
        when (fold(line)) {
            PositionUpdate.Applied -> {
                publish()
            }

            PositionUpdate.HeldByPendingSeek -> {
                Unit
            }

            PositionUpdate.StaleTrack -> {
                logger.debug("not showing position of ${line.trackId}; playing $playingTrackId")
            }
        }
    }

    /** Fold [line] into the position model. */
    private fun fold(line: TimelineLine): PositionUpdate = positionModel.onLine(playingTrackId, line)

    /** Enter loading for [track]; true when that made playback active. */
    private fun onLoading(track: BridgeLoadingTrack): Boolean {
        // Showing the loading track right away lets Media3 post the notification
        // and start the service while the app is still on screen; once the screen
        // locks, Android may refuse the start.
        val current =
            when (track) {
                is BridgeLoadingTrack.Unprepared -> {
                    // Core has not prepared the track, so its length is not known yet.
                    BridgeNowPlayingTrack(BridgePlayingTrack(track.trackId, durationMs = null), track.display)
                }

                is BridgeLoadingTrack.Prepared -> {
                    track.track
                }
            }
        return activate(Transport.BUFFERING, current)
    }

    /**
     * Enter play-when-ready for [transport] on [track].
     * True when that made playback active, which asks for the playback service.
     */
    private fun activate(
        transport: Transport,
        track: BridgeNowPlayingTrack,
    ): Boolean {
        // A value also arrives when only the volume, mute, repeat mode or the
        // playing track's display changed, repeating the state already in force;
        // only a change of transport, of track, or into play-when-ready asks for
        // the playback service.
        val becameActive =
            !playWhenReady ||
                this.transport != transport ||
                track.track.trackId != playingTrackId
        this.transport = transport
        playWhenReady = true
        sidePausePrompt = null
        makeCurrent(track)
        return becameActive
    }

    /** Make [track] the current track. */
    private fun makeCurrent(track: BridgeNowPlayingTrack) {
        positionModel.setActiveTrack(
            trackChanged = track.track.trackId != playingTrackId,
            durationMs = track.track.durationMs?.toLong(),
        )
        currentMeta =
            Meta(
                entryId = null,
                trackId = track.track.trackId,
                display = track.display,
            )
    }

    private fun applyPaused(state: BridgePlaybackValueState.Paused) {
        transport = Transport.READY
        playWhenReady = false
        makeCurrent(state.track)
        sidePausePrompt =
            when (val reason = state.reason) {
                BridgePlaybackPauseReason.Manual -> null
                is BridgePlaybackPauseReason.SideEnded -> SidePausePrompt.of(reason.prompt)
            }
    }

    private fun onStopped() {
        transport = Transport.IDLE
        playWhenReady = false
        currentMeta = null
        sidePausePrompt = null
        positionModel.reset()
    }

    /**
     * [count] tracks went into Up Next: emit the number to whoever collects [queueItemsAdded] now. When no
     * tracks went in, the function emits nothing.
     */
    fun onTracksAdded(count: Int) {
        if (count > 0) _queueItemsAdded.tryEmit(count)
    }

    /** Core sent the queue's status: what the context plays from, shuffle, repeat and the transport flags. */
    fun onQueueStatus(value: BridgeQueueStatus) {
        readFailures.queueStatusArrived()
        contextLane = value.context?.let { ContextLane(kind = it.kind) }
        if (contextLane == null) {
            upcoming.close()
        } else if (upcomingShown) {
            upcoming.open(value.shuffled)
        }
        shuffled = value.shuffled
        hasNext = value.hasNext
        hasPrevious = value.hasPrevious
        queueIsEmpty = value.isEmpty
        media3RepeatMode =
            when (value.repeatMode) {
                BridgeRepeatMode.OFF -> Player.REPEAT_MODE_OFF
                BridgeRepeatMode.TRACK -> Player.REPEAT_MODE_ONE
                BridgeRepeatMode.CONTEXT -> Player.REPEAT_MODE_ALL
            }
        _repeatMode.value = value.repeatMode
        publish()
    }

    /** Core sent Up Next. */
    fun onUpNext(value: BridgeUpNext) {
        readFailures.upNextArrived()
        manualEntries = value.entries
        upNextCount = value.count
        publish()
    }

    /** Core sent the tracks after the current one: make them the Media3 playlist. */
    fun onSessionUpNext(value: List<BridgeQueueEntry>) {
        readFailures.sessionUpNextArrived()
        entries = value.map { it.toMeta() }
        publish()
    }

    /** The queue screen shows the context's tail from now on: the upcoming tail reads it in the lane's order, around
     *  the rows the screen reports with [UpcomingTail.show], until the returned closer runs. */
    fun showUpcoming(): AutoCloseable {
        upcomingShown = true
        if (contextLane != null) upcoming.open(shuffled)
        return AutoCloseable {
            upcomingShown = false
            upcoming.hide()
            publish()
        }
    }

    /** Refresh the Media3 [State] and the in-app flows from the same fields. */
    private fun publish() {
        invalidateState()
        val meta = currentMeta
        _nowPlaying.value =
            meta?.let { NowPlaying(it.trackId, it.display, sidePausePrompt, positionModel.durationMs) }
        _isPlaying.value = transport == Transport.READY && playWhenReady
        _isPlayingOrLoading.value = playWhenReady
        systemHooks.followPlaying(playWhenReady)
        _waitsOnStorage.value = loadWaitsOnStorage
        _queue.value =
            QueueProjection(
                manual = manualEntries,
                context =
                    contextLane?.let { lane ->
                        QueueContext(
                            kind = lane.kind,
                            upcomingTotal = upcoming.total,
                            upcoming = upcoming.delivery,
                            topRowMovedBy = upcoming.topRowMovedBy,
                        )
                    },
                shuffled = shuffled,
                upNextCount = upNextCount,
                isEmpty = queueIsEmpty,
            )
    }

    private fun BridgeQueueEntry.toMeta(): Meta =
        Meta(
            entryId = entryId,
            trackId = track.trackId,
            display = BridgeNowPlayingDisplay.Library(track),
        )

    // ── Media3 state ─────────────────────────────────────────────────────

    override fun getState(): State {
        val playlist = currentPlaylist()
        val playbackState = playbackStateFor(transport, playlistIsEmpty = playlist.metas.isEmpty())

        val now = system.wallNow()
        return playlist.state
            .buildUpon()
            .setAvailableCommands(availableCommands(hasNext, hasPrevious))
            .setPlaybackState(playbackState)
            .setPlayWhenReady(playWhenReady, Player.PLAY_WHEN_READY_CHANGE_REASON_USER_REQUEST)
            .setRepeatMode(media3RepeatMode)
            .setCurrentMediaItemIndex(playlist.currentIndex)
            .setContentPositionMs(
                PositionSupplier.getExtrapolating(
                    positionModel.positionAt(now),
                    // Media3 moves the position on at this speed.
                    speedAt(playbackState, now),
                ),
            ).build()
    }

    /** The speed the position moves at in [playbackState] when the wall clock reads [nowMs]. */
    private fun speedAt(
        playbackState: Int,
        nowMs: Long,
    ): Float = if (playbackState == Player.STATE_READY && playWhenReady && positionModel.movesAt(nowMs)) 1.0f else 0.0f

    /** The playlist for the queue, the current track and its duration as they
     *  are now, built again only when one of them changed. */
    private fun currentPlaylist(): Playlist {
        val source = PlaylistSource(entries, currentMeta, positionModel.durationMs ?: C.TIME_UNSET)
        if (source != playlist.source) {
            playlist = playlistFor(source)
        }
        return playlist
    }

    private fun playlistFor(source: PlaylistSource): Playlist {
        val metas = orderedMetas(source.entries, source.current)
        // The notification and lock screen show only the current track's cover,
        // which Media3 reads through the artwork provider.
        val artworkUri =
            source.current
                ?.display
                ?.library
                ?.coverImage
                ?.let { coverUri(system.context, it) }
        val items =
            metas.map { meta ->
                val itemArtworkUri = if (meta.entryId == null) artworkUri else null
                mediaItemData(meta, source.durationMs, itemArtworkUri, creditLineText, system.context)
            }
        // The current track leads the playlist.
        val currentIndex = if (source.current != null) 0 else C.INDEX_UNSET

        return Playlist(source, metas, currentIndex, State.Builder().setPlaylist(items).build())
    }

    // ── Transport commands, forwarded to core ────────────────────────────────

    override fun handleSetPlayWhenReady(playWhenReady: Boolean): ListenableFuture<*> {
        if (playWhenReady) {
            appHandle.playbackArea.resume()
        } else {
            // A user pause must not be undone when audio focus comes back.
            systemHooks.disarmResumeOnFocusGain()
            appHandle.playbackArea.pause()
        }
        return Futures.immediateVoidFuture()
    }

    override fun handleStop(): ListenableFuture<*> {
        appHandle.playbackArea.stop()
        return Futures.immediateVoidFuture()
    }

    override fun handleSeek(
        mediaItemIndex: Int,
        positionMs: Long,
        seekCommand: Int,
    ): ListenableFuture<*> {
        when (seekCommand) {
            Player.COMMAND_SEEK_TO_NEXT,
            Player.COMMAND_SEEK_TO_NEXT_MEDIA_ITEM,
            -> {
                // The session scope's handler reports this as a bug if it fails.
                scope.launch(CoroutineName("nextTrack")) { appHandle.playbackArea.nextTrack() }
            }

            Player.COMMAND_SEEK_TO_PREVIOUS,
            Player.COMMAND_SEEK_TO_PREVIOUS_MEDIA_ITEM,
            -> {
                scope.launch(CoroutineName("previousTrack")) { appHandle.playbackArea.previousTrack() }
            }

            Player.COMMAND_SEEK_TO_MEDIA_ITEM -> {
                // The current track's slot has no entry id, so seeking to it does nothing.
                val entryId = currentPlaylist().metas.getOrNull(mediaItemIndex)?.entryId
                if (entryId != null) {
                    positionModel.clearPendingSeek()
                    val skipped = SettableFuture.create<Unit>()
                    scope.launch(CoroutineName("skipToEntry") + CoroutineAbout(entryId.toString())) {
                        try {
                            appHandle.playbackArea.skipToEntry(entryId)
                            skipped.set(Unit)
                        } catch (e: BridgeException) {
                            logger.error("skipping to $entryId failed", e)
                            skipped.setException(e)
                        }
                    }
                    return skipped
                } else {
                    logger.warning("handleSeek to media item $mediaItemIndex has no queue entry id")
                }
            }

            else -> {
                // COMMAND_SEEK_IN_CURRENT_MEDIA_ITEM. Core seeks by ratio, and
                // Media3 shows the requested position until core sends a line
                // that counts the seek.
                val ratio = playingTrackId?.let { positionModel.beginInTrackSeek(it, positionMs) }
                if (ratio != null) {
                    appHandle.playbackArea.seekByRatio(ratio)
                    publish()
                } else {
                    logger.warning("handleSeek ignored: no track with a duration for in-track seek")
                }
            }
        }
        return Futures.immediateVoidFuture()
    }

    /**
     * Play what a controller (Android Auto, a Bluetooth head unit) sends, which
     * the session callback resolved every request to a browse track. One item
     * is a tapped track and plays its release from that track; two or more
     * play as those tracks, in the order sent, starting at the start index.
     * Anything else fails the request rather than reporting a play that
     * didn't happen.
     */
    override fun handleSetMediaItems(
        mediaItems: MutableList<MediaItem>,
        startIndex: Int,
        startPositionMs: Long,
    ): ListenableFuture<*> {
        // C.INDEX_UNSET is Media3 asking to start from the default item, the first.
        val index = if (startIndex == C.INDEX_UNSET) 0 else startIndex
        val tracks = mediaItems.map { item -> item.mediaId.let { BrowseId.parse(it) } as? BrowseId.Track }
        val start = tracks.getOrNull(index)
        if (start == null || tracks.any { it == null }) {
            logger.error("asked to play ${mediaItems.map { it.mediaId }} at $index, which names no tracks")
            return Futures.immediateFailedFuture<Unit>(IllegalArgumentException("no tracks to play at $index"))
        }
        val played = SettableFuture.create<Unit>()
        scope.launch(CoroutineName("play") + CoroutineAbout(start.trackId)) {
            try {
                val outcome =
                    if (tracks.size == 1) {
                        appHandle.playbackArea.playRelease(start.releaseId, start.trackId, false)
                    } else {
                        appHandle.playbackArea.playTracks(tracks.map { it!!.trackId }, index.toUInt())
                    }
                answer(played, outcome)
            } catch (e: BridgeException) {
                logger.error("playing ${start.trackId} failed", e)
                played.setException(e)
            }
        }
        return played
    }

    override fun handleAddMediaItems(
        index: Int,
        mediaItems: MutableList<MediaItem>,
    ): ListenableFuture<*> = editingTheQueueFails("add")

    override fun handleMoveMediaItems(
        fromIndex: Int,
        toIndex: Int,
        newIndex: Int,
    ): ListenableFuture<*> = editingTheQueueFails("move")

    override fun handleRemoveMediaItems(
        fromIndex: Int,
        toIndex: Int,
    ): ListenableFuture<*> = editingTheQueueFails("remove")

    /** A controller's play succeeds when something plays, and fails when nothing does. */
    private fun answer(
        played: SettableFuture<Unit>,
        outcome: BridgePlayOutcome,
    ) {
        when (outcome) {
            BridgePlayOutcome.Playing -> {
                played.set(Unit)
            }

            is BridgePlayOutcome.PlayingWithoutReleases -> {
                logger.warning("playing without ${outcome.count} releases that hold no tracks")
                played.set(Unit)
            }

            is BridgePlayOutcome.PlayingWithoutTracks -> {
                logger.warning("playing without ${outcome.count} tracks the library lacks")
                played.set(Unit)
            }

            BridgePlayOutcome.NothingToPlay, BridgePlayOutcome.StartMissing -> {
                logger.warning("a controller's play played nothing: $outcome")
                played.setException(IllegalStateException("nothing played: $outcome"))
            }
        }
    }

    override fun handleSetRepeatMode(repeatMode: Int): ListenableFuture<*> {
        val mode =
            when (repeatMode) {
                Player.REPEAT_MODE_ONE -> BridgeRepeatMode.TRACK
                Player.REPEAT_MODE_ALL -> BridgeRepeatMode.CONTEXT
                else -> BridgeRepeatMode.OFF
            }
        val set = SettableFuture.create<Unit>()
        scope.launch(CoroutineName("setRepeatMode") + CoroutineAbout(mode.name)) {
            try {
                appHandle.playbackArea.setRepeatMode(mode)
                set.set(Unit)
            } catch (e: BridgeException) {
                logger.error("setting the repeat mode to $mode failed", e)
                set.setException(e)
            }
        }
        return set
    }

    override fun handleRelease(): ListenableFuture<*> {
        systemHooks.detach()
        return Futures.immediateVoidFuture()
    }

    fun closeSession() {
        systemHooks.detach()
        upcoming.close()
    }
}

@androidx.annotation.OptIn(androidx.media3.common.util.UnstableApi::class)
internal fun availableCommands(
    hasNext: Boolean,
    hasPrevious: Boolean,
): Player.Commands {
    val builder =
        Player.Commands
            .Builder()
            .add(Player.COMMAND_PLAY_PAUSE)
            .add(Player.COMMAND_STOP)
            .add(Player.COMMAND_SEEK_IN_CURRENT_MEDIA_ITEM)
            .add(Player.COMMAND_SEEK_TO_MEDIA_ITEM)
            // Lets a controller (Android Auto / a head unit) play what it
            // sends: a tapped library item is a single-item setMediaItem, a
            // list of items is setMediaItems, and both route to
            // handleSetMediaItems. Media3 accepts setMediaItems only when
            // COMMAND_CHANGE_MEDIA_ITEMS is available, so it is available too; the
            // core-driven queue isn't editable through the raw media-item API,
            // so BaeCorePlayer fails adding, moving and removing items.
            .add(Player.COMMAND_SET_MEDIA_ITEM)
            .add(Player.COMMAND_CHANGE_MEDIA_ITEMS)
            .add(Player.COMMAND_SET_REPEAT_MODE)
            .add(Player.COMMAND_GET_CURRENT_MEDIA_ITEM)
            .add(Player.COMMAND_GET_TIMELINE)
            .add(Player.COMMAND_GET_METADATA)

    listOf(
        hasNext to listOf(Player.COMMAND_SEEK_TO_NEXT, Player.COMMAND_SEEK_TO_NEXT_MEDIA_ITEM),
        hasPrevious to listOf(Player.COMMAND_SEEK_TO_PREVIOUS, Player.COMMAND_SEEK_TO_PREVIOUS_MEDIA_ITEM),
    ).forEach { (enabled, commands) ->
        if (enabled) {
            commands.forEach { builder.add(it) }
        }
    }

    return builder.build()
}

/** The queue is core's, so a controller can't edit it item by item. */
private fun editingTheQueueFails(edit: String): ListenableFuture<*> {
    logger.warning("a controller asked to $edit queue items, which core's queue doesn't take")
    return Futures.immediateFailedFuture<Unit>(UnsupportedOperationException("$edit queue items"))
}
