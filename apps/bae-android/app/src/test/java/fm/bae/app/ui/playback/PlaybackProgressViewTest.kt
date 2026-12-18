package fm.bae.app.ui.playback

import android.app.Activity
import android.os.Looper
import android.os.SystemClock
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.playback.TimelineLine
import fm.bae.fastvalues.GLIDE_MILLIS
import fm.bae.fastvalues.LatestSource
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
import uniffi.bae_bridge_playback.BridgeTrackBuffered
import uniffi.bae_bridge_playback.BridgeTrackSpan
import uniffi.bae_bridge_shared.BridgeDurationClock
import java.time.Duration

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class PlaybackProgressViewTest {
    /** The wall clock of the views in a window: the looper's, which a test moves. */
    private var now: () -> Long = SystemClock::uptimeMillis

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
    fun theTimeFollowsTheDragThenTheLine() {
        val view = attachedView()
        view.follow(line(10_000))

        touch(view, MotionEvent.ACTION_DOWN, 0.3)
        assertEquals("0:30", view.leadingTextView.text.toString())
        touch(view, MotionEvent.ACTION_MOVE, 0.75)
        assertEquals("1:15", view.leadingTextView.text.toString())

        view.follow(line(11_000, moving = true))
        idle(Duration.ofSeconds(2))
        assertEquals("1:15", view.leadingTextView.text.toString())
        assertEquals(0.75, view.seekLine.fraction, 1e-6)

        touch(view, MotionEvent.ACTION_UP, 0.75)
        assertEquals("1:15", view.leadingTextView.text.toString())
        assertEquals(0.75, view.seekLine.fraction, 1e-6)

        view.follow(line(76_000, seeks = 1))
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
        layOut(view)

        view.setPosition(SeekBarState(0.21, clock(21_000), clock(240_000), seekable = true))

        assertEquals("0:21", view.leadingTextView.text.toString())
        assertFalse(view.isLayoutRequested)
        assertFalse(view.leadingTextView.isLayoutRequested)
    }

    /** The labels fit the track's length, so the line never shifts as the position ticks. */
    @Test
    fun theLabelsKeepTheirWidthsWhileATrackPlays() {
        val view = laidOutView()
        view.setPosition(SeekBarState(0.0, clock(5_000), clock(299_000), seekable = true))
        layOut(view)
        val lineStart = view.seekLine.left

        view.setPosition(SeekBarState(0.5, clock(150_000), clock(299_000), seekable = true))
        layOut(view)
        assertEquals(lineStart, view.seekLine.left)

        view.setPosition(SeekBarState(0.5, remaining(2u, 29u), clock(299_000), seekable = true))
        layOut(view)
        val remainingStart = view.seekLine.left

        view.setPosition(SeekBarState(0.9, remaining(0u, 5u), clock(299_000), seekable = true))
        layOut(view)
        assertEquals(remainingStart, view.seekLine.left)
    }

    /** Only a label that shows a remaining time makes room for a minus sign. */
    @Test
    fun onlyARemainingTimeGetsRoomForAMinusSign() {
        val view = laidOutView()
        view.setPosition(SeekBarState(0.0, clock(5_000), clock(299_000), seekable = true))
        layOut(view)
        assertEquals(view.trailingTextView.width, view.leadingTextView.width)

        view.setPosition(SeekBarState(0.0, remaining(4u, 54u), clock(299_000), seekable = true))
        layOut(view)
        assertTrue(view.leadingTextView.width > view.trailingTextView.width)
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
    fun bindShowsTheLineAndEachOneAfter() {
        val view = attachedView()

        view.follow(line(10_000))
        assertEquals("0:10", view.leadingTextView.text.toString())
        assertEquals(0.1, view.seekLine.fraction, 1e-6)

        view.follow(line(40_000))
        assertEquals("0:40", view.leadingTextView.text.toString())
        assertEquals(0.4, view.seekLine.fraction, 1e-6)

        view.follow(null)
        assertEquals("", view.leadingTextView.text.toString())
        assertEquals(0.0, view.seekLine.fraction, 0.0)
    }

    /**
     * On a line 100 s long drawn across fewer pixels than that, the playhead stays where it is until it reaches
     * its next pixel, and then moves there: the bar posts for no frame before.
     */
    @Test
    fun theSeekBarPostsAFrameOnlyForItsNextPixel() {
        val view = attachedView(width = NARROW_WIDTH)
        val pixels = view.seekLine.lineWidth
        val msPerPixel = (DURATION_MS + pixels - 1) / pixels
        assertTrue("a pixel takes several frames, $msPerPixel ms", msPerPixel > 10 * FRAME.toMillis())
        var reads = 0
        now = {
            reads += 1
            SystemClock.uptimeMillis()
        }
        view.follow(
            line(0, moving = true),
            // The labels never change here, so only the playhead's frames read the clock.
            words = SeekBarWords({ _, _ -> SeekBarState(0.0, null, null, seekable = true) }, { _, _ -> null }),
        )
        // The labels the binding set lay the row out, which places the playhead once more.
        idle(FRAME)
        val read = reads
        val placed = view.seekLine.fraction

        idle(Duration.ofMillis(msPerPixel / 2))
        assertEquals("no frame ran", read, reads)
        assertEquals(placed, view.seekLine.fraction, 0.0)

        idle(Duration.ofMillis(msPerPixel / 2) + FRAME)
        assertTrue("the playhead reached a pixel: ${view.seekLine.fraction}", view.seekLine.fraction * pixels >= 1.0)
        assertEquals("one frame read the clock", read + 1, reads)
    }

    /** A moving line's clock changes at each second, and a standing line posts nothing. */
    @Test
    fun theClockTicksOnceASecondWhileTheLineMoves() {
        val view = attachedView()
        view.follow(line(10_400, moving = true))
        assertEquals("0:10", view.leadingTextView.text.toString())

        idle(Duration.ofMillis(580))
        assertEquals("0:10", view.leadingTextView.text.toString())
        idle(Duration.ofMillis(40))
        assertEquals("0:11", view.leadingTextView.text.toString())
        idle(Duration.ofSeconds(1))
        assertEquals("0:12", view.leadingTextView.text.toString())
        assertEquals(0.12, view.seekLine.fraction, 0.002)

        view.follow(line(12_100))
        idle(Duration.ofSeconds(3))
        assertEquals("0:12", view.leadingTextView.text.toString())
        assertEquals(0.121, view.seekLine.fraction, 1e-6)
    }

    /** After a drop, the bar keeps the dropped position until a line counts the seek playback took. */
    @Test
    fun aDropStaysUntilPlaybackTakesTheSeek() {
        val view = attachedView()
        val ratios = mutableListOf<Double>()
        view.follow(line(10_000, moving = true), onSeekRatio = { ratios += it })

        touch(view, MotionEvent.ACTION_DOWN, 0.75)
        touch(view, MotionEvent.ACTION_UP, 0.75)

        assertEquals(listOf(0.75), ratios.map { Math.round(it * 1000) / 1000.0 })
        assertEquals("1:15", view.leadingTextView.text.toString())
        assertEquals(0.75, view.seekLine.fraction, 1e-6)
        idle(Duration.ofSeconds(2))
        assertEquals("1:15", view.leadingTextView.text.toString())

        view.follow(line(12_000, moving = true))
        assertEquals("1:15", view.leadingTextView.text.toString())

        view.follow(line(76_000, moving = true, seeks = 1))
        assertEquals("1:16", view.leadingTextView.text.toString())
        idle(Duration.ofSeconds(1))
        assertEquals("1:17", view.leadingTextView.text.toString())
    }

    /** A second drop made before playback takes the first waits past the first seek's line. */
    @Test
    fun aSecondDropOutlastsTheFirstSeeksLine() {
        val view = attachedView()
        view.follow(line(10_000))
        touch(view, MotionEvent.ACTION_DOWN, 0.5)
        touch(view, MotionEvent.ACTION_UP, 0.5)
        touch(view, MotionEvent.ACTION_DOWN, 0.75)
        touch(view, MotionEvent.ACTION_UP, 0.75)

        view.follow(line(50_000, seeks = 1))
        assertEquals("1:15", view.leadingTextView.text.toString())

        view.follow(line(76_000, seeks = 2))
        assertEquals("1:16", view.leadingTextView.text.toString())
    }

    /** A seek that ends playback leaves no line, and the drop goes with it. */
    @Test
    fun aDropGoesWhenTheLineDoes() {
        val view = attachedView()
        view.follow(line(10_000))

        touch(view, MotionEvent.ACTION_DOWN, 0.75)
        touch(view, MotionEvent.ACTION_UP, 0.75)
        view.follow(null)
        assertEquals("", view.leadingTextView.text.toString())

        view.follow(line(20_000))
        assertEquals("0:20", view.leadingTextView.text.toString())
    }

    /** The bar draws the parts of its track the buffered stream holds, and each change after. */
    @Test
    fun theBarDrawsTheHeldPartsOfItsTrack() {
        val view = attachedView()
        val buffered = LatestStream.written<BridgeTrackBuffered>()
        buffered.write(KEY, BridgeTrackBuffered(listOf(BridgeTrackSpan(0.0, 0.25))))

        view.follow(line(10_000), buffered.source(KEY))
        // The labels the binding set narrow the line at the next layout, and a line that changes width shows its
        // stretches at once, so that layout runs before the pushes below.
        idle(FRAME)

        assertEquals(listOf(0 to 0.25), held(view))

        val gapped = listOf(BridgeTrackSpan(0.0, 0.25), BridgeTrackSpan(0.5, 0.75))
        // A stretch that appears shows at once.
        buffered.write(KEY, BridgeTrackBuffered(gapped))
        assertEquals(listOf(0 to 0.25, 500 to 0.75), held(view))

        // A stretch that grows from the same start glides its end there over a quarter second.
        val grown = listOf(BridgeTrackSpan(0.0, 0.30), BridgeTrackSpan(0.5, 0.75))
        buffered.write(KEY, BridgeTrackBuffered(grown))
        assertEquals(listOf(0 to 0.25, 500 to 0.75), held(view))
        shadowOf(Looper.getMainLooper()).idleFor(Duration.ofMillis(GLIDE_MILLIS / 2))
        val partway = held(view).first().second
        assertTrue("partway along: $partway", partway > 0.25 && partway < 0.30)
        shadowOf(Looper.getMainLooper()).idleFor(Duration.ofMillis(GLIDE_MILLIS / 2) + FRAME)
        assertEquals(listOf(0 to 0.30, 500 to 0.75), held(view))

        view.follow(line(10_000))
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

    /** A view in a window on screen, [width] pixels wide, whose wall clock is [now]. */
    private fun attachedView(width: Int = WIDTH): PlaybackProgressView {
        val activity = Robolectric.buildActivity(Activity::class.java).setup().get()
        return PlaybackProgressView(activity, wallNow = { now() }).also {
            activity.setContentView(it, ViewGroup.LayoutParams(width, ViewGroup.LayoutParams.WRAP_CONTENT))
            idle(FRAME)
            // Robolectric reports its window as gone, so the test makes the call a visible window makes.
            it.onVisibilityAggregated(true)
        }
    }

    private fun idle(duration: Duration) = shadowOf(Looper.getMainLooper()).idleFor(duration)

    /** Binds the view to [line], with the test's words for its labels. */
    private fun PlaybackProgressView.follow(
        line: TimelineLine?,
        buffered: LatestSource<BridgeTrackBuffered>? = null,
        words: SeekBarWords = SeekBarWords(::labels, ::nextSecond),
        onSeekRatio: (Double) -> Unit = {},
    ) = bind(line, buffered, words, onSeekRatio, onToggleRemaining = {})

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

    private fun remaining(
        minutes: UInt,
        seconds: UInt,
    ) = BridgeDurationClock(true, null, minutes, seconds)

    /** The bar's clocks for a position without the bridge: its own time. */
    private fun labels(
        line: TimelineLine?,
        positionMs: Long,
    ): SeekBarState =
        line?.let {
            SeekBarState(it.share(positionMs), clock(positionMs), null, seekable = it.durationMs != null)
        } ?: SeekBarState(0.0, null, null, seekable = false)

    /** The whole second after [positionMs], where the labels' elapsed clock changes. */
    private fun nextSecond(
        line: TimelineLine,
        positionMs: Long,
    ): Long = (positionMs / 1_000 + 1) * 1_000

    /** A line of the track at [positionMs] now. */
    private fun line(
        positionMs: Long,
        moving: Boolean = false,
        seeks: Long = 0,
    ) = TimelineLine(KEY, positionMs, DURATION_MS, moving, atMs = SystemClock.uptimeMillis(), seeks = seeks)

    private companion object {
        const val KEY = "track"
        const val WIDTH = 1_000

        /** A row narrow enough that its line has far fewer pixels than the track has seconds. */
        const val NARROW_WIDTH = 220
        const val DURATION_MS = 100_000L
        val FRAME: Duration = Duration.ofMillis(20)
    }
}
