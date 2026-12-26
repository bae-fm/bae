package fm.bae.app.ui.playback

import android.content.Context
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.util.TypedValue
import android.view.Choreographer
import android.view.Gravity
import android.view.ViewGroup
import android.widget.LinearLayout
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.core.view.ViewCompat
import fm.bae.app.R
import fm.bae.app.playback.BaeCorePlayer
import fm.bae.app.playback.SeekDrop
import fm.bae.app.playback.TimelineLine
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.ThemeOpacity
import fm.bae.app.ui.work.countsLayout
import fm.bae.app.ui.work.countsViewLayout
import fm.bae.app.ui.work.countsViewMeasure
import fm.bae.fastvalues.LatestSource
import fm.bae.fastvalues.ValueFollowing
import uniffi.bae_bridge_playback.BridgeClockFaces
import uniffi.bae_bridge_playback.BridgeTrackBuffered
import uniffi.bae_bridge_playback.bridgeNextClockChange
import uniffi.bae_bridge_playback.bridgeSeekBar
import uniffi.bae_bridge_shared.BridgeDurationClock

/** The space between a time label and the bar. */
private const val TIME_LABEL_GAP_DP = 8

/** The space above the row, which both looks keep, in dp. */
private const val ROW_TOP_DP = 4

/**
 * What the seek bar shows: the [0,1] slider fraction and the two clocks core picks, and whether it takes
 * a seek — not while the track's length is unknown, when no fill points at a position.
 */
data class SeekBarState(
    val progress: Double,
    val leading: BridgeDurationClock?,
    val trailing: BridgeDurationClock?,
    val seekable: Boolean,
)

/** What the bar's labels read of a position, and when they next read something else. */
class SeekBarWords(
    private val read: (line: TimelineLine?, positionMs: Long) -> SeekBarState,
    /** The first position of the line after the given one at which the labels change; null once they change no more. */
    val nextChange: (line: TimelineLine, positionMs: Long) -> Long?,
) {
    /** The bar's state at [positionMs] of [line], which is null when nothing is playing. */
    operator fun invoke(
        line: TimelineLine?,
        positionMs: Long,
    ): SeekBarState = read(line, positionMs)
}

/** The words of the seek row, whose leading clock counts down the time left when [showRemaining]. */
private fun seekBarWords(showRemaining: Boolean): SeekBarWords {
    val faces = if (showRemaining) BridgeClockFaces.REMAINING else BridgeClockFaces.ELAPSED
    return SeekBarWords(
        { line, positionMs -> seekBarState(line, positionMs, showRemaining) },
        { line, positionMs -> bridgeNextClockChange(positionMs, line.durationMs?.toULong(), faces) },
    )
}

/** The bar's state for [positionMs] of [line], with no clocks when nothing is playing. */
internal fun seekBarState(
    line: TimelineLine?,
    positionMs: Long,
    showRemaining: Boolean,
): SeekBarState {
    line ?: return SeekBarState(0.0, null, null, seekable = false)
    val clocks = bridgeSeekBar(positionMs, line.durationMs?.toULong(), showRemaining)
    return SeekBarState(
        progress = line.share(positionMs),
        leading = clocks.leading,
        trailing = clocks.trailing,
        seekable = line.durationMs != null,
    )
}

@Composable
@androidx.annotation.OptIn(androidx.media3.common.util.UnstableApi::class)
fun AndroidSeekBarContainer(
    session: OpenLibrary,
    player: BaeCorePlayer,
    modifier: Modifier = Modifier,
    /**
     * Runs the person's toggle of the time label and shows its failure: a
     * snackbar by default, or inline where a sheet would cover one.
     */
    perform: (operation: String, action: suspend () -> Unit) -> Unit = { operation, action ->
        session.messages.perform(operation, action = action)
    },
    look: SeekLineLook = SeekLineLook.BAR,
) {
    val config by session.configStore.config.collectAsState()
    val showRemaining = config.showRemainingTime
    val nowPlaying by player.nowPlaying.collectAsState()
    val line by player.line.collectAsState()
    AndroidSeekBar(
        line = line,
        buffered = nowPlaying?.let { player.trackBuffered.source(it.trackId) },
        words = seekBarWords(showRemaining),
        // Core seeks, and starts a line at the seek's target once it accepts it.
        onSeekRatio = { ratio -> session.appHandle.playbackArea.seekByRatio(ratio) },
        // The config subscription re-renders the bar.
        onToggleRemaining = {
            perform("update show-remaining-time setting") {
                session.appHandle.settingsArea.setShowRemainingTime(!showRemaining)
            }
        },
        modifier = modifier.countsLayout("AndroidSeekBarContainer"),
        look = look,
    )
}

/**
 * The seek row: the time labels [words] words, and the bar, which moves along
 * [line] over the parts of its track [buffered] holds, in the [look] given.
 */
@Composable
fun AndroidSeekBar(
    line: TimelineLine?,
    buffered: LatestSource<BridgeTrackBuffered>?,
    words: SeekBarWords,
    onSeekRatio: (Double) -> Unit,
    onToggleRemaining: () -> Unit,
    modifier: Modifier = Modifier,
    look: SeekLineLook = SeekLineLook.BAR,
) {
    val colors = MaterialTheme.colorScheme
    val hairline = BaeTheme.colors.hairline
    val tintStrong = colors.primary.copy(alpha = ThemeOpacity.tintStrong)
    // The times and the line follow the track's time, not the text.
    CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Ltr) {
        AndroidView(
            modifier = modifier.fillMaxWidth().seekRowLayout(look).countsLayout("AndroidSeekBar"),
            factory = { viewContext -> PlaybackProgressView(viewContext, look) },
            update = { view ->
                view.applyColors(
                    accent = colors.primary.toArgb(),
                    held = tintStrong.toArgb(),
                    track = (if (look == SeekLineLook.LARGE) tintStrong else hairline).toArgb(),
                    text = colors.onSurfaceVariant.toArgb(),
                )
                view.bind(
                    line = line,
                    buffered = buffered,
                    words = words,
                    onSeekRatio = onSeekRatio,
                    onToggleRemaining = onToggleRemaining,
                )
            },
        )
    }
}

/**
 * The row takes the space the design draws, [ROW_TOP_DP] above a line [SeekLineLook.rowHeightDp]
 * tall, while its view is [SeekLineLook.touchHeightDp] tall and centred on the line, so a touch
 * a little off the line still lands on the bar.
 */
private fun Modifier.seekRowLayout(look: SeekLineLook): Modifier =
    layout { measurable, constraints ->
        val viewHeight = look.touchHeightDp.dp.roundToPx()
        val placeable = measurable.measure(constraints.copy(minHeight = viewHeight, maxHeight = viewHeight))
        val rowHeight = (ROW_TOP_DP + look.rowHeightDp).dp.roundToPx()
        layout(placeable.width, rowHeight) {
            placeable.place(0, ROW_TOP_DP.dp.roundToPx() + (look.rowHeightDp.dp.roundToPx() - viewHeight) / 2)
        }
    }

/**
 * The seek row's views, which move along a playback line: one frame callback posted for the frame at which the
 * playhead reaches its next pixel, and one message for the moment the leading clock reads another second. A line
 * that stands posts neither, and nor does a bar that is not on screen.
 */
class PlaybackProgressView(
    context: Context,
    private val look: SeekLineLook = SeekLineLook.BAR,
    /** The wall clock, which each of core's lines names its moment on. */
    private val wallNow: () -> Long = System::currentTimeMillis,
) : LinearLayout(context) {
    val leadingTextView = ClockLabel(context, Gravity.END or Gravity.CENTER_VERTICAL)
    val trailingTextView = ClockLabel(context, Gravity.START or Gravity.CENTER_VERTICAL)
    val seekLine: SeekLineView =
        SeekLineView(context, look).apply {
            contentDescription = context.getString(R.string.seek_position)
            onTrackingStarted = { beginTracking() }
            onTrackedTo = { if (isDragging) showLine() }
            onTrackingStopped = { finishTracking() }
        }

    var onSeekRatio: (Double) -> Unit = {}
    var onToggleRemaining: () -> Unit = {}

    private var isDragging = false
    private var onScreen = false
    private val bufferedFollowing =
        ValueFollowing<BridgeTrackBuffered> { held, arrival -> seekLine.showHeld(held?.ranges.orEmpty(), arrival) }

    /** What the labels read of a position. [bind] sets it. */
    private var words = SeekBarWords({ _, _ -> SeekBarState(0.0, null, null, seekable = false) }, { _, _ -> null })

    /** The line the bar moves along; null while nothing plays. */
    private var line: TimelineLine? = null

    /**
     * The seek a drop made, from the drop until playback takes it, which a line says by counting it: the time and
     * the fill stay there meanwhile. Screen state only. Null when no drop waits.
     */
    private var dropped: SeekDrop? = null

    private val handler = Handler(Looper.getMainLooper())
    private val nextPixel = Choreographer.FrameCallback { movePlayhead() }
    private val nextSecond =
        Runnable {
            showClocks()
            awaitNextSecond()
        }

    init {
        orientation = HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        layoutParams =
            LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            )
        // Tapping the leading label switches it between elapsed and remaining.
        leadingTextView.setOnClickListener { onToggleRemaining() }
        addView(leadingTextView)
        // The line runs to the labels, a gap from them: only the thumb's half, which it draws
        // past either end of the line, pads the bar, and the gap is what that leaves.
        val thumbHalf = look.thumbHalfPx(resources.displayMetrics.density)
        addView(
            seekLine,
            LayoutParams(0, dp(look.touchHeightDp.toInt()), 1f).apply {
                marginStart = dp(TIME_LABEL_GAP_DP) - thumbHalf
                marginEnd = dp(TIME_LABEL_GAP_DP) - thumbHalf
            },
        )
        addView(trailingTextView)
    }

    fun applyColors(
        accent: Int,
        held: Int,
        track: Int,
        text: Int,
    ) {
        seekLine.accent = accent
        seekLine.heldColor = held
        seekLine.trackColor = track
        leadingTextView.setTextColor(text)
        trailingTextView.setTextColor(text)
    }

    /** Shows [state]: each label renders only when its clock changes, and the line moves. */
    fun setPosition(state: SeekBarState) {
        // Both labels fit the digits of the widest clock either shows, which grow at a digit boundary and not as it
        // ticks.
        val trailing = state.trailing
        val leading = state.leading
        val shape = maxOf(leading?.let(::clockShape) ?: NO_CLOCK, trailing?.let(::clockShape) ?: NO_CLOCK)
        val leadingChanged = leadingTextView.show(leading, if (leading == null) NO_CLOCK else shape)
        val trailingChanged = trailingTextView.show(trailing, if (trailing == null) NO_CLOCK else shape)
        if (leadingChanged || trailingChanged) {
            // The bar's value for a screen reader: the clocks it shows beside it.
            val clocks = listOf(leadingTextView.text, trailingTextView.text)
            val words = clocks.filter { it.isNotEmpty() }.joinToString(", ")
            ViewCompat.setStateDescription(seekLine, words)
        }
        seekLine.isEnabled = state.seekable
        if (!isDragging) seekLine.fraction = state.progress
    }

    /**
     * Move along [line] over the parts of its track [buffered] holds from now
     * on, or show nothing, through [words].
     */
    fun bind(
        line: TimelineLine?,
        buffered: LatestSource<BridgeTrackBuffered>?,
        words: SeekBarWords,
        onSeekRatio: (Double) -> Unit,
        onToggleRemaining: () -> Unit,
    ) {
        this.onSeekRatio = onSeekRatio
        this.onToggleRemaining = onToggleRemaining
        this.words = words
        this.line = line
        // A drop never outlives its track, and goes once playback takes its seek.
        if (line == null || dropped?.holds(line) == false) dropped = null
        showLine()
        // The large line shows no held parts, so it follows none.
        if (buffered == null || look == SeekLineLook.LARGE) {
            bufferedFollowing.stop()
            seekLine.showHeld(emptyList())
        } else {
            bufferedFollowing.follow(buffered)
        }
    }

    /** Sets the labels and the fill from the finger, the drop or the line, and what moves them next. */
    private fun showLine() {
        showClocks()
        movePlayhead()
        awaitNextSecond()
    }

    /**
     * What the labels and fill show: the dragged position while the person drags, the dropped one until playback
     * takes the seek, else where the line is.
     */
    private fun showClocks() {
        val line = line
        val positionMs =
            when {
                line == null -> 0L
                isDragging -> positionAt(line, seekLine.fraction) ?: line.positionAt(wallNow())
                else -> dropped?.positionMs ?: line.positionAt(wallNow())
            }
        setPosition(words(line, positionMs))
    }

    /** The line the bar moves by itself: none while a finger or a drop holds it, or it is not on screen. */
    private fun movingLine(): TimelineLine? = line?.takeIf { it.moving && onScreen && !isDragging && dropped == null }

    /** Puts the playhead where the line is, and posts for the frame at which it reaches its next pixel. */
    private fun movePlayhead() {
        val choreographer = Choreographer.getInstance()
        choreographer.removeFrameCallback(nextPixel)
        val line = movingLine() ?: return
        val positionMs = line.positionAt(wallNow())
        seekLine.fraction = line.share(positionMs)
        line.msToNextPixel(positionMs, seekLine.lineWidth)?.let {
            choreographer.postFrameCallbackDelayed(nextPixel, it)
        }
    }

    private fun awaitNextSecond() {
        handler.removeCallbacks(nextSecond)
        val line = movingLine() ?: return
        val now = wallNow()
        val change = words.nextChange(line, line.positionAt(now)) ?: return
        val wait = (line.momentOf(change) - now).coerceAtLeast(0L)
        handler.postAtTime(nextSecond, SystemClock.uptimeMillis() + wait)
    }

    override fun onVisibilityAggregated(isVisible: Boolean) {
        super.onVisibilityAggregated(isVisible)
        onScreen = isVisible
        showLine()
    }

    override fun onDetachedFromWindow() {
        super.onDetachedFromWindow()
        onScreen = false
        showLine()
    }

    override fun onMeasure(
        widthMeasureSpec: Int,
        heightMeasureSpec: Int,
    ) {
        countsViewMeasure(this)
        super.onMeasure(widthMeasureSpec, heightMeasureSpec)
    }

    override fun onLayout(
        changed: Boolean,
        left: Int,
        top: Int,
        right: Int,
        bottom: Int,
    ) {
        countsViewLayout(this)
        super.onLayout(changed, left, top, right, bottom)
        // The playhead's next pixel depends on the line's width.
        movePlayhead()
    }

    /** The position at [ratio] of [line]'s track; null while the length is unknown. */
    private fun positionAt(
        line: TimelineLine,
        ratio: Double,
    ): Long? = line.durationMs?.let { (ratio * it).toLong() }

    internal fun beginTracking() {
        isDragging = true
        movePlayhead()
        awaitNextSecond()
    }

    internal fun finishTracking() {
        val ratio = seekLine.fraction
        val line = line
        val target = line?.let { positionAt(it, ratio) }
        if (line != null && target != null) {
            dropped = SeekDrop.after(line.trackId, target, line.seeks, dropped)
        }
        isDragging = false
        showLine()
        onSeekRatio(ratio)
    }

    private fun dp(value: Int): Int =
        TypedValue
            .applyDimension(
                TypedValue.COMPLEX_UNIT_DIP,
                value.toFloat(),
                resources.displayMetrics,
            ).toInt()
}
