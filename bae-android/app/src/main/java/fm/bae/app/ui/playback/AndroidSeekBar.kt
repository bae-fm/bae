package fm.bae.app.ui.playback

import android.content.Context
import android.util.TypedValue
import android.view.Gravity
import android.view.ViewGroup
import android.widget.LinearLayout
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.layout.layout
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.core.view.ViewCompat
import fm.bae.app.OpenLibrary
import fm.bae.app.R
import fm.bae.app.playback.BaeCorePlayer
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.ThemeOpacity
import fm.bae.fastvalues.FrameFollowing
import fm.bae.fastvalues.LatestSource
import uniffi.bae_bridge.BridgeDurationClock
import uniffi.bae_bridge.BridgeTrackBuffered
import uniffi.bae_bridge.BridgeTrackPosition
import uniffi.bae_bridge.bridgeSeekBar

/** The space between a time label and the bar. */
private const val TIME_LABEL_GAP_DP = 8

/** The space above the row, which both looks keep, in dp. */
private const val ROW_TOP_DP = 4

/**
 * What the seek bar shows: the [0,1] slider fraction and the two clocks core picks, and whether it takes
 * a seek — not while the track's length is unknown, when no fill points at a position.
 */
internal data class SeekBarState(
    val progress: Double,
    val leading: BridgeDurationClock?,
    val trailing: BridgeDurationClock?,
    val seekable: Boolean,
)

/** The bar's state for [position], with no clocks when nothing is playing. */
internal fun seekBarState(
    position: BridgeTrackPosition?,
    showRemaining: Boolean,
): SeekBarState {
    position ?: return SeekBarState(0.0, null, null, seekable = false)
    val clocks = bridgeSeekBar(position.positionMs, position.durationMs, showRemaining)
    return SeekBarState(
        progress = position.progress,
        leading = clocks.leading,
        trailing = clocks.trailing,
        seekable = position.durationMs != null,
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
    perform: (operation: String, action: suspend () -> Unit) -> Unit = session.messages::perform,
    look: SeekLineLook = SeekLineLook.BAR,
) {
    val config by session.configStore.config.collectAsState()
    val showRemaining = config.showRemainingTime
    val nowPlaying by player.nowPlaying.collectAsState()
    AndroidSeekBar(
        position = nowPlaying?.let { player.trackPositions.source(it.trackId) },
        // The large line shows no held parts, so it follows none.
        buffered = if (look == SeekLineLook.BAR) nowPlaying?.let { player.trackBuffered.source(it.trackId) } else null,
        state = { seekBarState(it, showRemaining) },
        // Core seeks, and sends the seek's target as the track's position once it accepts it.
        onSeekRatio = { ratio -> session.appHandle.seekByRatio(ratio) },
        // The config subscription re-renders the bar.
        onToggleRemaining = {
            perform("update show-remaining-time setting") {
                session.appHandle.setShowRemainingTime(!showRemaining)
            }
        },
        modifier = modifier,
        look = look,
    )
}

/**
 * The seek row: the time labels [state] words, and the bar, which draws
 * [position] over the parts of its track [buffered] holds, in the [look]
 * given. The View reads both streams each display frame.
 */
@Composable
internal fun AndroidSeekBar(
    position: LatestSource<BridgeTrackPosition>?,
    buffered: LatestSource<BridgeTrackBuffered>?,
    state: (BridgeTrackPosition?) -> SeekBarState,
    onSeekRatio: (Double) -> Unit,
    onToggleRemaining: () -> Unit,
    modifier: Modifier = Modifier,
    look: SeekLineLook = SeekLineLook.BAR,
) {
    val colors = MaterialTheme.colorScheme
    val hairline = BaeTheme.colors.hairline
    val tintStrong = colors.primary.copy(alpha = ThemeOpacity.tintStrong)
    AndroidView(
        modifier = modifier.fillMaxWidth().seekRowLayout(look),
        factory = { viewContext -> PlaybackProgressView(viewContext, look) },
        update = { view ->
            view.applyColors(
                accent = colors.primary.toArgb(),
                held = tintStrong.toArgb(),
                track = (if (look == SeekLineLook.LARGE) tintStrong else hairline).toArgb(),
                text = colors.onSurfaceVariant.toArgb(),
            )
            view.bind(
                position = position,
                buffered = buffered,
                state = state,
                onSeekRatio = onSeekRatio,
                onToggleRemaining = onToggleRemaining,
            )
        },
    )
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

/** The widest clock a leading label shows: ten hours or more, with the minus sign of the remaining time. */
private val WIDEST_LEADING = BridgeDurationClock(negative = true, hours = 10uL, minutes = 0u, seconds = 0u)

/** The widest clock the trailing label shows, the track's length. */
private val WIDEST_TRAILING = BridgeDurationClock(negative = false, hours = 10uL, minutes = 0u, seconds = 0u)

internal class PlaybackProgressView(
    context: Context,
    look: SeekLineLook = SeekLineLook.BAR,
) : LinearLayout(context) {
    internal val leadingTextView = ClockLabel(context, WIDEST_LEADING, Gravity.END or Gravity.CENTER_VERTICAL)
    internal val trailingTextView = ClockLabel(context, WIDEST_TRAILING, Gravity.START or Gravity.CENTER_VERTICAL)
    internal val seekLine: SeekLineView =
        SeekLineView(context, look).apply {
            contentDescription = context.getString(R.string.seek_position)
            onTrackingStarted = { beginTracking() }
            onTrackedTo = { if (isDragging) showShown() }
            onTrackingStopped = { finishTracking() }
        }

    var onSeekRatio: (Double) -> Unit = {}
    var onToggleRemaining: () -> Unit = {}

    private var isDragging = false
    private val following = FrameFollowing<BridgeTrackPosition>(this) { show(it) }
    private val bufferedFollowing =
        FrameFollowing<BridgeTrackBuffered>(this) { seekLine.showHeld(it?.ranges.orEmpty()) }

    /** What the bar shows of a position. [bind] sets it. */
    private var state: (BridgeTrackPosition?) -> SeekBarState = { SeekBarState(0.0, null, null, seekable = false) }

    /** What the stream last said; null while it holds nothing. */
    private var position: BridgeTrackPosition? = null

    /**
     * The position a drop named, from the drop until playback takes the seek, which the stream
     * says by counting it: the time and the fill stay there while the stream still sends the
     * playing position. Screen state only. Null when no drop waits.
     */
    private var dropped: BridgeTrackPosition? = null

    /** The track the bar follows, so a drop never outlives its track. */
    private var followedTrack: LatestSource<BridgeTrackPosition>? = null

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
        val leadingChanged = leadingTextView.show(state.leading)
        val trailingChanged = trailingTextView.show(state.trailing)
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
     * Show [position] and the parts of its track [buffered] holds from now
     * on, or nothing, through [state]. The same streams already followed
     * change nothing.
     */
    fun bind(
        position: LatestSource<BridgeTrackPosition>?,
        buffered: LatestSource<BridgeTrackBuffered>?,
        state: (BridgeTrackPosition?) -> SeekBarState,
        onSeekRatio: (Double) -> Unit,
        onToggleRemaining: () -> Unit,
    ) {
        this.onSeekRatio = onSeekRatio
        this.onToggleRemaining = onToggleRemaining
        this.state = state
        if (position != followedTrack) dropped = null
        followedTrack = position
        if (position == null) {
            following.stop()
            show(null)
        } else {
            following.follow(position)
            showShown()
        }
        if (buffered == null) {
            bufferedFollowing.stop()
            seekLine.showHeld(emptyList())
        } else {
            bufferedFollowing.follow(buffered)
        }
    }

    /** A position the stream holds; core names a seek's target as the position when it accepts the seek. */
    private fun show(position: BridgeTrackPosition?) {
        this.position = position
        val held = dropped
        if (position == null || (held != null && position.seeks > held.seeks)) dropped = null
        showShown()
    }

    /**
     * What the labels and fill show: the dragged position while the person drags, the dropped one
     * until playback takes the seek, else the stream's position.
     */
    private fun showShown() {
        val shown = if (isDragging) positionAt(seekLine.fraction) ?: position else dropped ?: position
        setPosition(state(shown))
    }

    /** The stream's position moved to [ratio] of its track; null while the length is unknown. */
    private fun positionAt(ratio: Double): BridgeTrackPosition? {
        val position = position
        val durationMs = position?.durationMs ?: return null
        return position.copy(positionMs = (ratio * durationMs.toDouble()).toLong(), progress = ratio)
    }

    internal fun beginTracking() {
        isDragging = true
    }

    internal fun finishTracking() {
        val ratio = seekLine.fraction
        dropped = positionAt(ratio)
        isDragging = false
        showShown()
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
