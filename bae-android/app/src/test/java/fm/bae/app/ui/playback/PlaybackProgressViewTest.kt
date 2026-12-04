package fm.bae.app.ui.playback

import android.app.Activity
import android.os.Looper
import android.os.SystemClock
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.fastvalues.LatestStream
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeDurationClock
import uniffi.bae_bridge.BridgeTrackBuffered
import uniffi.bae_bridge.BridgeTrackPosition
import uniffi.bae_bridge.BridgeTrackSpan
import java.time.Duration

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class PlaybackProgressViewTest {
    @Test
    fun setPositionUpdatesTheFractionAndLabels() {
        val view = PlaybackProgressView(RuntimeEnvironment.getApplication())

        view.setPosition(
            SeekBarState(
                progress = 0.25,
                leading = clock(60_000),
                trailing = clock(240_000),
                seekable = true,
            ),
        )

        assertEquals("1:00", view.leadingTextView.text.toString())
        assertEquals("4:00", view.trailingTextView.text.toString())
        assertEquals(0.25, view.seekLine.fraction, 0.0)
    }

    @Test
    fun setPositionDoesNotMoveThumbWhileDragging() {
        val view = laidOutView()
        view.setPosition(SeekBarState(0.20, clock(20_000), clock(240_000), seekable = true))

        touch(view, MotionEvent.ACTION_DOWN, 0.7)
        view.setPosition(SeekBarState(0.30, clock(30_000), clock(240_000), seekable = true))

        assertEquals(0.7, view.seekLine.fraction, 1e-6)
    }

    /** The time follows the dragged position, not the playing one, and keeps it from the drop until playback takes the seek. */
    @Test
    fun theTimeFollowsTheDragThenTheStreamsPosition() {
        val view = attachedView()
        val positions = LatestStream.written<BridgeTrackPosition>()
        positions.write(KEY, position(10_000))
        view.bind(positions.source(KEY), buffered = null, state = ::labels, onSeekRatio = {}, onToggleRemaining = {})

        touch(view, MotionEvent.ACTION_DOWN, 0.3)
        assertEquals("0:30", view.leadingTextView.text.toString())
        touch(view, MotionEvent.ACTION_MOVE, 0.75)
        assertEquals("1:15", view.leadingTextView.text.toString())

        positions.write(KEY, position(11_000))
        shadowOf(Looper.getMainLooper()).idleFor(FRAME)
        assertEquals("1:15", view.leadingTextView.text.toString())
        assertEquals(0.75, view.seekLine.fraction, 1e-6)

        touch(view, MotionEvent.ACTION_UP, 0.75)
        assertEquals("1:15", view.leadingTextView.text.toString())
        assertEquals(0.75, view.seekLine.fraction, 1e-6)

        positions.write(KEY, position(12_000))
        shadowOf(Looper.getMainLooper()).idleFor(FRAME)
        assertEquals("1:15", view.leadingTextView.text.toString())
        assertEquals(0.75, view.seekLine.fraction, 1e-6)

        positions.write(KEY, position(76_000, seeks = 1uL))
        shadowOf(Looper.getMainLooper()).idleFor(FRAME)
        assertEquals("1:16", view.leadingTextView.text.toString())
        assertEquals(0.76, view.seekLine.fraction, 1e-6)
    }

    @Test
    fun droppingTheThumbCallsTheSeekCallbackWithTheDroppedRatio() {
        val view = laidOutView()
        val ratios = mutableListOf<Double>()
        view.onSeekRatio = { ratio -> ratios += ratio }

        touch(view, MotionEvent.ACTION_DOWN, 0.5)
        touch(view, MotionEvent.ACTION_MOVE, 0.625)
        touch(view, MotionEvent.ACTION_UP, 0.625)

        assertEquals(1, ratios.size)
        assertEquals(0.625, ratios.single(), 1e-6)
    }

    /** A new position moves the line and asks for no layout: the labels keep their widths. */
    @Test
    fun aNewPositionLaysNothingOut() {
        val view = laidOutView()
        view.setPosition(SeekBarState(0.20, clock(20_000), clock(240_000), seekable = true))
        view.layout(0, 0, view.width, view.height)

        view.setPosition(SeekBarState(0.21, clock(21_000), clock(240_000), seekable = true))

        assertEquals("0:21", view.leadingTextView.text.toString())
        assertFalse(view.isLayoutRequested)
        assertFalse(view.leadingTextView.isLayoutRequested)
    }

    /** The labels fit the track's length, so the line never shifts as the position ticks or the time toggles. */
    @Test
    fun theLabelsKeepTheirWidthsWhileATrackPlays() {
        val view = laidOutView()
        view.setPosition(SeekBarState(0.0, clock(5_000), clock(299_000), seekable = true))
        layOut(view)
        val lineStart = view.seekLine.left

        view.setPosition(SeekBarState(0.5, clock(150_000), clock(299_000), seekable = true))
        layOut(view)
        assertEquals(lineStart, view.seekLine.left)

        view.setPosition(SeekBarState(0.5, BridgeDurationClock(true, null, 2u, 29u), clock(299_000), seekable = true))
        layOut(view)
        assertEquals(lineStart, view.seekLine.left)
    }

    /** A track with hours gets labels wide enough for them. */
    @Test
    fun aTrackWithHoursGetsWiderLabels() {
        val view = laidOutView()
        view.setPosition(SeekBarState(0.0, clock(5_000), clock(299_000), seekable = true))
        layOut(view)
        val short = view.leadingTextView.width

        val long = BridgeDurationClock(false, 1uL, 5u, 5u)
        view.setPosition(SeekBarState(0.0, long, long, seekable = true))
        layOut(view)

        assertTrue(view.leadingTextView.width > short)
        assertEquals("1:05:05", view.leadingTextView.text.toString())
    }

    @Test
    fun bindShowsTheStreamsPositionAndEachOneAfter() {
        val view = attachedView()
        val positions = LatestStream.written<BridgeTrackPosition>()
        positions.write(KEY, position(10_000))

        view.bind(positions.source(KEY), buffered = null, state = ::labels, onSeekRatio = {}, onToggleRemaining = {})

        assertEquals("0:10", view.leadingTextView.text.toString())
        assertEquals(0.1, view.seekLine.fraction, 1e-6)

        positions.write(KEY, position(40_000))
        shadowOf(Looper.getMainLooper()).idleFor(FRAME)

        assertEquals("0:40", view.leadingTextView.text.toString())
        assertEquals(0.4, view.seekLine.fraction, 1e-6)

        // The key going idle is told by a message posted to the main thread,
        // which runs once the frame the last value's layout asked for has.
        positions.write(KEY, null)
        shadowOf(Looper.getMainLooper()).idleFor(FRAME)

        assertEquals("", view.leadingTextView.text.toString())
        assertEquals(0.0, view.seekLine.fraction, 0.0)
    }

    @Test
    fun rebindStopsShowingThePreviousPositions() {
        val view = attachedView()
        val positions = LatestStream.written<BridgeTrackPosition>()
        positions.write("first", position(10_000))
        positions.write("second", position(50_000))

        view.bind(positions.source("first"), buffered = null, state = ::labels, onSeekRatio = {}, onToggleRemaining = {})
        view.bind(positions.source("second"), buffered = null, state = ::labels, onSeekRatio = {}, onToggleRemaining = {})
        positions.write("first", position(20_000))
        shadowOf(Looper.getMainLooper()).idleFor(FRAME)

        assertEquals("0:50", view.leadingTextView.text.toString())
        assertEquals(0.5, view.seekLine.fraction, 1e-6)
    }

    /** After a drop, the bar keeps the dropped position until the stream counts the seek playback took, and shows the stream's position from then on. */
    @Test
    fun aDropStaysUntilPlaybackTakesTheSeek() {
        val view = attachedView()
        val positions = LatestStream.written<BridgeTrackPosition>()
        positions.write(KEY, position(10_000))
        val ratios = mutableListOf<Double>()
        view.bind(positions.source(KEY), buffered = null, state = ::labels, onSeekRatio = { ratios += it }, onToggleRemaining = {})

        touch(view, MotionEvent.ACTION_DOWN, 0.75)
        touch(view, MotionEvent.ACTION_UP, 0.75)

        assertEquals(listOf(0.75), ratios.map { Math.round(it * 1000) / 1000.0 })
        assertEquals("1:15", view.leadingTextView.text.toString())
        assertEquals(0.75, view.seekLine.fraction, 1e-6)

        positions.write(KEY, position(11_000))
        shadowOf(Looper.getMainLooper()).idleFor(FRAME)
        assertEquals("1:15", view.leadingTextView.text.toString())

        positions.write(KEY, position(75_000, seeks = 1uL))
        shadowOf(Looper.getMainLooper()).idleFor(FRAME)
        assertEquals("1:15", view.leadingTextView.text.toString())

        positions.write(KEY, position(76_000, seeks = 1uL))
        shadowOf(Looper.getMainLooper()).idleFor(FRAME)
        assertEquals("1:16", view.leadingTextView.text.toString())
    }

    /** A seek that ends playback leaves no position, and the dropped one goes with it. */
    @Test
    fun aDropGoesWhenThePositionDoes() {
        val view = attachedView()
        val positions = LatestStream.written<BridgeTrackPosition>()
        positions.write(KEY, position(10_000))
        view.bind(positions.source(KEY), buffered = null, state = ::labels, onSeekRatio = {}, onToggleRemaining = {})

        touch(view, MotionEvent.ACTION_DOWN, 0.75)
        touch(view, MotionEvent.ACTION_UP, 0.75)
        positions.write(KEY, null)
        shadowOf(Looper.getMainLooper()).idleFor(FRAME)
        assertEquals("", view.leadingTextView.text.toString())

        positions.write(KEY, position(20_000))
        shadowOf(Looper.getMainLooper()).idleFor(FRAME)
        assertEquals("0:20", view.leadingTextView.text.toString())
    }

    /** The bar draws the parts of its track the buffered stream holds, and each change after. */
    @Test
    fun theBarDrawsTheHeldPartsOfItsTrack() {
        val view = attachedView()
        val positions = LatestStream.written<BridgeTrackPosition>()
        val buffered = LatestStream.written<BridgeTrackBuffered>()
        positions.write(KEY, position(10_000))
        buffered.write(KEY, BridgeTrackBuffered(listOf(BridgeTrackSpan(0.0, 0.25))))

        view.bind(positions.source(KEY), buffered.source(KEY), ::labels, onSeekRatio = {}, onToggleRemaining = {})

        assertEquals(listOf(0 to 0.25), held(view))

        val gapped = listOf(BridgeTrackSpan(0.0, 0.25), BridgeTrackSpan(0.5, 0.75))
        buffered.write(KEY, BridgeTrackBuffered(gapped))
        shadowOf(Looper.getMainLooper()).idleFor(FRAME)
        assertEquals(listOf(0 to 0.25, 500 to 0.75), held(view))

        // A range that grows from the same start moves its end only.
        val grown = listOf(BridgeTrackSpan(0.0, 0.30), BridgeTrackSpan(0.5, 0.75))
        buffered.write(KEY, BridgeTrackBuffered(grown))
        shadowOf(Looper.getMainLooper()).idleFor(FRAME)
        assertEquals(listOf(0 to 0.30, 500 to 0.75), held(view))

        view.bind(positions.source(KEY), buffered = null, state = ::labels, onSeekRatio = {}, onToggleRemaining = {})
        assertEquals(emptyList<Pair<Int, Double>>(), held(view))
    }

    /**
     * The held stretches of the bar's line: each one's start in per mille of the line, and its end as a share
     * of the line. The line holds the track, then a half disc and a pill clip for each stretch, then the played part.
     */
    private fun held(view: PlaybackProgressView): List<Pair<Int, Double>> {
        val line = ((view.seekLine.getChildAt(0) as ViewGroup).getChildAt(0)) as ViewGroup
        val lineWidth = (view.seekLine.width - view.seekLine.paddingLeft - view.seekLine.paddingRight).toDouble()
        return (1 until line.childCount - 1 step 2).map { index ->
            val cap = line.getChildAt(index)
            val bodyClip = line.getChildAt(index + 1) as ViewGroup
            val body = bodyClip.getChildAt(0)
            val end = bodyClip.left + body.width + body.translationX
            Math.round(cap.left * 100 / lineWidth).toInt() * 10 to Math.round(end / lineWidth * 100) / 100.0
        }
    }

    private fun attachedView(): PlaybackProgressView {
        val activity = Robolectric.buildActivity(Activity::class.java).setup().get()
        return PlaybackProgressView(activity).also {
            activity.setContentView(it)
            layOut(it)
        }
    }

    private fun laidOutView() = PlaybackProgressView(RuntimeEnvironment.getApplication()).also(::layOut)

    private fun layOut(view: PlaybackProgressView) {
        view.measure(
            View.MeasureSpec.makeMeasureSpec(WIDTH, View.MeasureSpec.EXACTLY),
            View.MeasureSpec.makeMeasureSpec(0, View.MeasureSpec.UNSPECIFIED),
        )
        view.layout(0, 0, view.measuredWidth, view.measuredHeight)
    }

    /** A touch of [action] on the seek line, [fraction] of the way along its track. */
    private fun touch(
        view: PlaybackProgressView,
        action: Int,
        fraction: Double,
    ) {
        val line = view.seekLine
        val x = line.paddingLeft + fraction * (line.width - line.paddingLeft - line.paddingRight)
        val now = SystemClock.uptimeMillis()
        val event = MotionEvent.obtain(now, now, action, x.toFloat(), line.height / 2f, 0)
        line.dispatchTouchEvent(event)
        event.recycle()
    }

    /** The clock of [ms]. */
    private fun clock(ms: Long) = BridgeDurationClock(false, null, (ms / 60_000).toUInt(), (ms / 1_000 % 60).toUInt())

    /** The bar's clocks for [position] without the bridge: its own time. */
    private fun labels(position: BridgeTrackPosition?): SeekBarState =
        position?.let {
            SeekBarState(it.progress, clock(it.positionMs), null, seekable = it.durationMs != null)
        } ?: SeekBarState(0.0, null, null, seekable = false)

    private fun position(
        positionMs: Long,
        seeks: ULong = 0uL,
    ) = BridgeTrackPosition(positionMs, DURATION_MS.toULong(), positionMs.toDouble() / DURATION_MS, seeks)

    private companion object {
        const val KEY = "track"
        const val WIDTH = 1_000
        const val DURATION_MS = 100_000L
        val FRAME: Duration = Duration.ofMillis(20)
    }
}
