package fm.bae.app.playback

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PlaybackPositionModelTest {
    @Test
    fun inTrackSeekProjectsDroppedPositionUntilALineCountsTheSeek() {
        val model = playingModel(durationMs = 100_000)
        assertEquals(PositionUpdate.Applied, model.progress(positionMs = 10_000))
        assertPosition(model, positionMs = 10_000, durationMs = 100_000)

        val ratio = model.beginInTrackSeek(TRACK, requestedPositionMs = 75_000)
        assertEquals(0.75, ratio!!, 0.0)
        assertEquals(75_000, model.positionAt(0))
        assertPosition(model, positionMs = 75_000, durationMs = 100_000)

        // The projection holds each line core sent before playback applied the seek, one at the
        // target among them.
        assertEquals(PositionUpdate.HeldByPendingSeek, model.progress(positionMs = 20_000))
        assertEquals(PositionUpdate.HeldByPendingSeek, model.progress(positionMs = 80_000))
        assertEquals(PositionUpdate.HeldByPendingSeek, model.progress(positionMs = 75_000))
        assertPosition(model, positionMs = 75_000, durationMs = 100_000)

        // Playback counts the seek it applied, in a line at the target give or take rounding.
        assertEquals(PositionUpdate.Applied, model.seekLine(positionMs = 74_999))
        assertPosition(model, positionMs = 74_999, durationMs = 100_000)

        // Once playback has applied the seek, each line moves the position again.
        assertEquals(PositionUpdate.Applied, model.progress(positionMs = 80_000))
        assertPosition(model, positionMs = 80_000, durationMs = 100_000)
    }

    @Test
    fun backwardSeekHoldsStaleForwardProgress() {
        val model = playingModel(durationMs = 100_000)
        model.progress(positionMs = 80_000)

        assertEquals(0.25, model.beginInTrackSeek(TRACK, requestedPositionMs = 25_000)!!, 0.0)
        assertPosition(model, positionMs = 25_000, durationMs = 100_000)

        assertEquals(PositionUpdate.HeldByPendingSeek, model.progress(positionMs = 82_000))
        assertPosition(model, positionMs = 25_000, durationMs = 100_000)
    }

    @Test
    fun sameTrackActivationKeepsProjection() {
        val model = playingModel(durationMs = 100_000)
        model.beginInTrackSeek(TRACK, requestedPositionMs = 75_000)

        model.setActiveTrack(trackChanged = false, durationMs = 100_000)

        assertEquals(PositionUpdate.HeldByPendingSeek, model.progress(positionMs = 20_000))
        assertEquals(75_000, model.positionAt(0))
    }

    @Test
    fun trackChangeDropsProjection() {
        val model = playingModel(durationMs = 100_000)
        model.beginInTrackSeek(TRACK, requestedPositionMs = 75_000)

        model.setActiveTrack(trackChanged = true, durationMs = 100_000)

        // The seek projection is gone, so live progress applies immediately.
        assertEquals(PositionUpdate.Applied, model.progress(positionMs = 20_000))
        assertEquals(20_000, model.positionAt(0))
    }

    @Test
    fun seekWithoutDurationIsIgnored() {
        val model = playingModel(durationMs = null)
        model.progress(positionMs = 10_000, durationMs = null)

        assertNull(model.beginInTrackSeek(TRACK, requestedPositionMs = 75_000))
        // No projection formed, so the anchor stays where the last progress left it.
        assertEquals(10_000, model.positionAt(0))
    }

    @Test
    fun seekClampsRequestedPositionIntoTrack() {
        val model = playingModel(durationMs = 100_000)

        assertEquals(1.0, model.beginInTrackSeek(TRACK, requestedPositionMs = 150_000)!!, 0.0)
        assertEquals(100_000, model.positionAt(0))

        assertEquals(0.0, model.beginInTrackSeek(TRACK, requestedPositionMs = -5_000)!!, 0.0)
        assertEquals(0, model.positionAt(0))
    }

    @Test
    fun progressForDifferentTrackIsStale() {
        val model = playingModel(durationMs = 100_000)

        assertEquals(PositionUpdate.StaleTrack, model.onLine(currentTrackId = TRACK, line("other", positionMs = 30_000)))
        // A stale update never moved the anchor.
        assertEquals(0, model.positionAt(0))
    }

    @Test
    fun noCurrentTrackAcceptsAnyProgress() {
        val model = PlaybackPositionModel()

        assertEquals(
            PositionUpdate.Applied,
            model.onLine(currentTrackId = null, line(TRACK, positionMs = 30_000)),
        )
        assertEquals(30_000, model.positionAt(0))
    }

    @Test
    fun resetClearsPositionState() {
        val model = playingModel(durationMs = 100_000)
        model.progress(positionMs = 25_000)

        model.reset()

        assertEquals(0, model.positionAt(0))
        assertNull(model.durationMs)
    }

    @Test
    fun theLineMovesThePositionFromItsMoment() {
        val model = playingModel(durationMs = 100_000)
        model.progress(positionMs = 99_000)

        assertEquals(99_500, model.positionAt(500))
        assertEquals(100_000, model.positionAt(5_000))
        assertTrue(model.movesAt(500))

        model.onLine(currentTrackId = TRACK, line(TRACK, positionMs = 40_000, moving = false))
        assertEquals(40_000, model.positionAt(5_000))
        assertFalse(model.movesAt(5_000))
    }

    @Test
    fun aPregapStandsAtTheStartUntilItIsPlayed() {
        val model = playingModel(durationMs = 100_000)
        model.progress(positionMs = -2_000)

        assertEquals(0, model.positionAt(500))
        assertFalse(model.movesAt(500))
        assertTrue(model.movesAt(2_500))
    }

    @Test
    fun aSecondSeekOutlastsTheFirstSeeksLine() {
        val model = playingModel(durationMs = 100_000)
        model.progress(positionMs = 10_000)
        model.beginInTrackSeek(TRACK, requestedPositionMs = 75_000)
        model.beginInTrackSeek(TRACK, requestedPositionMs = 25_000)

        assertEquals(PositionUpdate.HeldByPendingSeek, model.seekLine(positionMs = 75_000))
        assertEquals(PositionUpdate.Applied, model.onLine(TRACK, line(TRACK, positionMs = 25_000, seeks = 2)))
    }

    private fun playingModel(durationMs: Long?): PlaybackPositionModel =
        PlaybackPositionModel().apply { setActiveTrack(trackChanged = true, durationMs = durationMs) }

    private fun PlaybackPositionModel.progress(
        positionMs: Long,
        durationMs: Long? = 100_000,
    ): PositionUpdate = onLine(currentTrackId = TRACK, line(TRACK, positionMs, durationMs))

    private fun PlaybackPositionModel.seekLine(positionMs: Long): PositionUpdate =
        onLine(currentTrackId = TRACK, line(TRACK, positionMs, seeks = 1))

    /** A moving line of [trackId] at [positionMs] at the wall clock's zero. */
    private fun line(
        trackId: String,
        positionMs: Long,
        durationMs: Long? = 100_000,
        seeks: Long = 0,
        moving: Boolean = true,
    ) = TimelineLine(trackId, positionMs, durationMs, moving = moving, atMs = 0, seeks = seeks)

    /** Where the model puts Media3's position, and the length it holds. */
    private fun assertPosition(
        model: PlaybackPositionModel,
        positionMs: Long,
        durationMs: Long?,
    ) {
        assertEquals(positionMs, model.positionAt(0))
        assertEquals(durationMs, model.durationMs)
    }

    private companion object {
        const val TRACK = "track-1"
    }
}
