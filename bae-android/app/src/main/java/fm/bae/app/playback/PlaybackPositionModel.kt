package fm.bae.app.playback

/**
 * Pure seek and position math for the Media3 playback state. Owns the line from
 * core's timeline, the current track's duration, and the pending in-track
 * seek. Media3 shows the pending seek's position until core sends a line that
 * counts the seek.
 *
 * Holds no Media3 types: track ids are plain strings, positions and durations
 * are milliseconds, and an unknown duration is null. [BaeCorePlayer] holds one
 * instance, feeds it the lines, and reads its outputs for the Media3 state.
 */
internal class PlaybackPositionModel {
    /** The line of the track playing; null until core sends one. */
    private var line: TimelineLine? = null

    /** The current track's duration, or null when its length is unknown. */
    var durationMs: Long? = null
        private set

    private var pendingSeek: SeekDrop? = null

    /**
     * The position to render when the wall clock reads [nowMs]: the pending seek's target while it waits, else
     * where the line puts the track. Through a pregap it is the track's start.
     */
    fun positionAt(nowMs: Long): Long = (pendingSeek?.positionMs ?: line?.positionAt(nowMs) ?: 0L).coerceAtLeast(0L)

    /**
     * Whether Media3 moves the position on from [positionAt]: not while the line stands, as it does while no audio
     * reaches the output, nor through a pregap. True until a line says otherwise.
     */
    fun movesAt(nowMs: Long): Boolean = line?.let { it.moving && it.positionAt(nowMs) >= 0 } ?: true

    /**
     * Fold a line into the position state. The model holds a line for the pending in-track seek's track that does
     * not count the seek, since core sent it before playback applied the seek
     * ([PositionUpdate.HeldByPendingSeek]); a line that counts it confirms the seek. The model rejects a line for a
     * different track than the one playing ([PositionUpdate.StaleTrack]), and otherwise takes the line and its
     * duration ([PositionUpdate.Applied]).
     */
    fun onLine(
        currentTrackId: String?,
        line: TimelineLine,
    ): PositionUpdate =
        when {
            !targetsCurrentTrack(currentTrackId, line.trackId) -> {
                PositionUpdate.StaleTrack
            }

            pendingSeek?.holds(line) == true -> {
                PositionUpdate.HeldByPendingSeek
            }

            else -> {
                pendingSeek = null
                this.line = line
                durationMs = line.durationMs
                PositionUpdate.Applied
            }
        }

    /** A position update targets the current track when no track is playing yet or
     *  it names the one that is; a position for a different track is stale. */
    private fun targetsCurrentTrack(
        currentTrackId: String?,
        trackId: String,
    ): Boolean = currentTrackId == null || currentTrackId == trackId

    /**
     * Enter or refresh the active track. Clears the pending seek and the line
     * when the track changed (they no longer apply) and adopts the reported
     * duration ([durationMs] is null when the length is unknown).
     */
    fun setActiveTrack(
        trackChanged: Boolean,
        durationMs: Long?,
    ) {
        if (trackChanged) {
            pendingSeek = null
            line = null
        }
        this.durationMs = durationMs
    }

    /**
     * Begin an in-track seek to [requestedPositionMs], projecting the dropped
     * position (clamped into the track) until core confirms it. Returns
     * the [0,1] ratio to send core, or null when there is no known duration to seek
     * within — the caller logs and ignores the seek.
     */
    fun beginInTrackSeek(
        trackId: String,
        requestedPositionMs: Long,
    ): Double? {
        val total = durationMs ?: return null
        val targetPositionMs = requestedPositionMs.coerceIn(0L, total)
        pendingSeek = SeekDrop.after(trackId, targetPositionMs, line?.seeks ?: 0L, pendingSeek)
        return targetPositionMs.toDouble() / total.toDouble()
    }

    /** Drop the pending seek without confirming it — skipping to another queue
     *  entry abandons an in-track seek projected on the current one. */
    fun clearPendingSeek() {
        pendingSeek = null
    }

    /** Reset to the no-playback state. */
    fun reset() {
        pendingSeek = null
        line = null
        durationMs = null
    }
}

/** The outcome of folding a line into [PlaybackPositionModel]. */
internal enum class PositionUpdate {
    /** The position advanced; the player should republish its projection. */
    Applied,

    /** A pending in-track seek for the current track holds this line back until core sends a
     *  line that counts the seek. The projection stays, and nothing republishes. */
    HeldByPendingSeek,

    /** The position is for a track that is not the one playing. */
    StaleTrack,
}
