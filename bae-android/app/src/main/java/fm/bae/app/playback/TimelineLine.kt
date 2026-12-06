package fm.bae.app.playback

import uniffi.bae_bridge.BridgeTimelinePoint

private const val SECOND_MS = 1_000L

/**
 * One line of core's timeline: where [trackId] was at [atMs] of the wall clock, and whether it moves on from there
 * at the play rate. A view works out the rest itself, and core sends another line only when playback leaves this one.
 * [positionMs] is negative while the pregap plays, [durationMs] is null when the length is unknown, and [seeks]
 * counts the seeks by the seek bar playback has taken of the track.
 */
internal data class TimelineLine(
    val trackId: String,
    val positionMs: Long,
    val durationMs: Long?,
    val moving: Boolean,
    val atMs: Long,
    val seeks: Long,
) {
    constructor(point: BridgeTimelinePoint) : this(
        trackId = point.trackId,
        positionMs = point.positionMs,
        durationMs = point.durationMs?.toLong(),
        moving = point.moving,
        atMs = point.atMs,
        seeks = point.seeks.toLong(),
    )

    /** Where the line puts the track when the wall clock reads [nowMs], held at its length. */
    fun positionAt(nowMs: Long): Long {
        if (!moving) return positionMs
        val reached = positionMs + (nowMs - atMs).coerceAtLeast(0L)
        return durationMs?.let { reached.coerceAtMost(it) } ?: reached
    }

    /** What the wall clock reads when the moving line reaches [position]. */
    fun momentOf(position: Long): Long = atMs + (position - positionMs)

    /** The share of a bar [position] fills: none through the pregap or while the length is unknown. */
    fun share(position: Long): Double {
        val length = durationMs ?: return 0.0
        return if (length > 0) (position.toDouble() / length).coerceIn(0.0, 1.0) else 0.0
    }

    /**
     * How long after [position] a playhead on a line [widthPx] wide reaches its next pixel; null once it stops
     * moving. Through the pregap the playhead waits for the track's start.
     */
    fun msToNextPixel(
        position: Long,
        widthPx: Int,
    ): Long? {
        val length = durationMs
        return when {
            !moving || length == null || widthPx <= 0 || position >= length -> {
                null
            }

            position < 0 -> {
                -position
            }

            else -> {
                val nextPixel = position * widthPx / length + 1
                (nextPixel * length + widthPx - 1) / widthPx - position
            }
        }
    }

    /**
     * The position at which the clock after [position] reads another second, counting down the time left when
     * [countsDown]; null once it changes no more.
     */
    fun nextClockChange(
        position: Long,
        countsDown: Boolean,
    ): Long? {
        val nextSecond = (Math.floorDiv(position, SECOND_MS) + 1) * SECOND_MS
        val length = durationMs
        return when {
            // Through the pregap either clock counts up to the start.
            position < 0 -> {
                nextSecond
            }

            // The time left floors, so it changes just past each whole second of what is left.
            countsDown && length != null -> {
                val left = (length - position) / SECOND_MS
                if (left > 0) length - left * SECOND_MS + 1 else null
            }

            else -> {
                nextSecond.takeIf { length == null || it <= length }
            }
        }
    }
}

/**
 * A seek to [positionMs] of [trackId] that waits for playback to take it, which a line says by counting
 * [takenAtSeeks] seeks.
 */
internal data class SeekDrop(
    val trackId: String,
    val positionMs: Long,
    private val takenAtSeeks: Long,
) {
    /** Whether the seek still waits over [line]: it is of the same track and playback has not taken it. */
    fun holds(line: TimelineLine): Boolean = line.trackId == trackId && line.seeks < takenAtSeeks

    companion object {
        /**
         * A seek to [positionMs] made over the line that counted [seeks] seeks of [trackId], after [earlier], a seek
         * of the track still waiting, which playback takes first.
         */
        fun after(
            trackId: String,
            positionMs: Long,
            seeks: Long,
            earlier: SeekDrop?,
        ): SeekDrop {
            val ahead = earlier?.takeIf { it.trackId == trackId }?.takenAtSeeks ?: seeks
            return SeekDrop(trackId, positionMs, maxOf(ahead, seeks) + 1)
        }
    }
}
