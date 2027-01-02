package fm.bae.app.ui.playback

import android.content.Context
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.view.accessibility.AccessibilityNodeInfo
import android.widget.SeekBar
import fm.bae.app.ui.components.LayoutlessGroup
import fm.bae.app.ui.components.PillOutline
import fm.bae.app.ui.components.colorPart
import fm.bae.app.ui.components.setPartColor
import fm.bae.app.ui.work.countsViewLayout
import fm.bae.app.ui.work.countsViewMeasure
import fm.bae.fastvalues.FastValueArrival
import uniffi.bae_bridge_playback.BridgeTrackSpan
import kotlin.math.roundToInt

/** The least the played part of a bar's line shows, so a start still shows where it is. */
private const val BAR_PLAYED_MIN_DP = 5f

/** The clear space around the large thumb, where neither the played part nor the rest of the line runs. */
private const val LARGE_GAP_DP = 6f
private const val LARGE_GAP_RADIUS_DP = 2f
private const val LARGE_END_DOT_DP = 4f
private const val LARGE_END_DOT_INSET_DP = 6f

/** The alpha of a seek line that takes no seek, out of [OPAQUE]. */
private const val DISABLED_ALPHA = 97f
private const val OPAQUE = 255f

/** How far a key press or a screen reader's step moves the position: a share of the track. */
private const val KEY_STEP = 0.05
private const val ACCESSIBILITY_STEP = 0.2

private const val PERCENT = 100.0

/**
 * A seek line in one [look]: the track, the parts of it whose bytes are here ([showHeld]), what has played of
 * it up to [fraction] and the thumb. The person moves the thumb by touch, a key or a screen reader's action,
 * and reports each through the tracking callbacks.
 *
 * Every part is a view drawn once. The line clips full-width rounded parts to its own rounded ends, and a
 * new [fraction] only sets `translationX` on the parts it moves, so a position that changes on every frame
 * draws nothing again and lays nothing out. Only a change to the held parts lays them out.
 */
class SeekLineView(
    context: Context,
    val look: SeekLineLook,
) : ViewGroup(context) {
    private val density = resources.displayMetrics.density

    /** Everything that is the line, which a disabled line fades as a whole. */
    private val content = LayoutlessGroup(context)

    /** The rounded stretch of [content] that clips the track, the held and the played parts. */
    private val line = LayoutlessGroup(context)
    private val track = part()
    private val held = mutableListOf<HeldStretch>()
    private val played = part()

    /** What is left of the line after the thumb, which the large line draws apart from the played part. */
    private val rest = part()
    private val endDot = part(shape = GradientDrawable.OVAL)
    private val thumb = part()
    private var heldRanges: List<BridgeTrackSpan> = emptyList()
    private var trackingTouch = false

    /** Where the thumb stands, from 0 to 1 along the line. */
    var fraction: Double = 0.0
        set(value) {
            val next = value.coerceIn(0.0, 1.0)
            if (field == next) return
            field = next
            place()
        }

    /** The played part, the thumb and the end dot. */
    var accent: Int = 0
        set(value) {
            field = value
            for (view in listOf(played, thumb, endDot)) view.setPartColor(value)
        }

    /** The line the played part runs along. */
    var trackColor: Int = 0
        set(value) {
            field = value
            for (view in listOf(track, rest)) view.setPartColor(value)
        }

    /** The parts of the track whose bytes are here. */
    var heldColor: Int = 0
        set(value) {
            field = value
            for (stretch in held) stretch.setColor(value)
        }

    /** The person put a finger on the line, pressed a key or began a screen reader's step. */
    var onTrackingStarted: () -> Unit = {}

    /** The person moved the thumb to a new [fraction]. */
    var onTrackedTo: () -> Unit = {}

    /** The person lifted the finger, or the key or screen reader step is done. */
    var onTrackingStopped: () -> Unit = {}

    /** The touch ended without the person lifting the finger, as when the system takes it over. */
    var onTrackingCancelled: () -> Unit = { onTrackingStopped() }

    init {
        isFocusable = true
        clipChildren = false
        // The thumb reaches past either end of the line, into the padding.
        clipToPadding = false
        val thumbPadding = look.thumbHalfPx(density)
        setPaddingRelative(thumbPadding, 0, thumbPadding, 0)
        line.clipChildren = true
        line.clipToOutline = true
        line.outlineProvider = PillOutline
        when (look) {
            SeekLineLook.BAR -> {
                round(track)
                round(played)
                line.addView(track)
                line.addView(played)
                round(thumb, circle = true)
            }

            SeekLineLook.LARGE -> {
                val gap = dp(LARGE_GAP_RADIUS_DP)
                corners(played, startCorner = 0f, endCorner = gap)
                corners(rest, startCorner = gap, endCorner = 0f)
                line.addView(played)
                line.addView(rest)
                line.addView(endDot)
                corners(
                    thumb,
                    startCorner = dp(SeekLineLook.LARGE_THUMB_WIDTH_DP) / 2f,
                    endCorner =
                        dp(SeekLineLook.LARGE_THUMB_WIDTH_DP) / 2f,
                )
            }
        }
        content.addView(line)
        content.addView(thumb)
        addView(content)
    }

    /**
     * Shows [ranges] as the held parts of the track from now on. A range whose start is where it was only has
     * its end moved, gliding there when the ranges were [arrival] pushed and the end grew; the parts are laid
     * out again, at once, only when a start or the number of ranges changes.
     */
    fun showHeld(
        ranges: List<BridgeTrackSpan>,
        arrival: FastValueArrival = FastValueArrival.CURRENT,
    ) {
        if (ranges == heldRanges) return
        val sameStarts =
            ranges.size == heldRanges.size && ranges.indices.all { ranges[it].start == heldRanges[it].start }
        val grown = ranges.indices.map { sameStarts && ranges[it].end > heldRanges[it].end }
        heldRanges = ranges
        while (held.size > ranges.size) held.removeAt(held.size - 1).removeFrom(line)
        while (held.size < ranges.size) {
            val stretch = HeldStretch(context, dp(look.lineHeightDp).roundToInt())
            stretch.setColor(heldColor)
            // Under the played part, over the track.
            stretch.addTo(line, line.indexOfChild(played))
            held.add(stretch)
        }
        if (sameStarts) {
            reachHeld { index -> if (grown[index]) arrival else FastValueArrival.CURRENT }
        } else {
            placeHeld()
        }
    }

    override fun setEnabled(enabled: Boolean) {
        super.setEnabled(enabled)
        content.alpha = if (enabled) 1f else DISABLED_ALPHA / OPAQUE
    }

    override fun onMeasure(
        widthMeasureSpec: Int,
        heightMeasureSpec: Int,
    ) {
        countsViewMeasure(this)
        setMeasuredDimension(
            resolveSize(suggestedMinimumWidth, widthMeasureSpec),
            resolveSize(dp(look.touchHeightDp).roundToInt(), heightMeasureSpec),
        )
    }

    override fun onLayout(
        changed: Boolean,
        left: Int,
        top: Int,
        right: Int,
        bottom: Int,
    ) {
        countsViewLayout(this)
        val lineWidth = trackWidth()
        val height = bottom - top
        content.layout(paddingLeft, 0, paddingLeft + lineWidth, height)
        val lineHeight = dp(look.lineHeightDp).roundToInt()
        val lineTop = (height / 2f + dp(look.lineDropDp) - lineHeight / 2f).roundToInt()
        line.layout(0, lineTop, lineWidth, lineTop + lineHeight)
        track.layout(0, 0, lineWidth, lineHeight)
        played.layout(0, 0, lineWidth, lineHeight)
        rest.layout(0, 0, lineWidth, lineHeight)
        val dot = dp(LARGE_END_DOT_DP).roundToInt()
        val dotStart = lineWidth - dp(LARGE_END_DOT_INSET_DP + LARGE_END_DOT_DP).roundToInt()
        val dotTop = (lineHeight - dot) / 2
        endDot.layout(dotStart, dotTop, dotStart + dot, dotTop + dot)
        val thumbWidth = dp(look.thumbWidthDp).roundToInt()
        val thumbHeight = dp(look.thumbHeightDp).roundToInt()
        val thumbTop = (height - thumbHeight) / 2
        thumb.layout(-thumbWidth / 2, thumbTop, thumbWidth - thumbWidth / 2, thumbTop + thumbHeight)
        // A layout that keeps the line's size leaves the held parts, and any glide of their ends, as they are.
        if (changed) placeHeld()
        place()
    }

    /** How many pixels the thumb travels from one end of the line to the other. */
    val lineWidth: Int get() = trackWidth()

    private fun trackWidth(): Int = (width - paddingLeft - paddingRight).coerceAtLeast(0)

    /** Moves the parts that follow [fraction]. */
    private fun place() {
        val lineWidth = trackWidth().toFloat()
        val thumbX = (fraction * lineWidth).toFloat()
        thumb.translationX = thumbX
        when (look) {
            SeekLineLook.BAR -> {
                played.translationX = maxOf(thumbX, dp(BAR_PLAYED_MIN_DP)) - lineWidth
            }

            SeekLineLook.LARGE -> {
                val thumbHalf = dp(SeekLineLook.LARGE_THUMB_WIDTH_DP) / 2f
                val restStart = thumbX + thumbHalf + dp(LARGE_GAP_DP)
                played.translationX = thumbX - thumbHalf - dp(LARGE_GAP_DP) - lineWidth
                rest.translationX = restStart
                // The dot shows while the rest of the line still has room for it.
                val dotCentre = lineWidth - dp(LARGE_END_DOT_INSET_DP) - dp(LARGE_END_DOT_DP) / 2f
                endDot.alpha = if (restStart < dotCentre - dp(LARGE_END_DOT_DP) / 2f) 1f else 0f
            }
        }
    }

    /** Lays the held parts out along the line, from where each starts, as fractions of its length. */
    private fun placeHeld() {
        val lineWidth = trackWidth()
        held.forEachIndexed { index, stretch -> stretch.place(startPx(index, lineWidth), lineWidth) }
        reachHeld { FastValueArrival.CURRENT }
    }

    /** Moves each held part's end to where its range ends, as [arrival] says for the part at each index. */
    private fun reachHeld(arrival: (Int) -> FastValueArrival) {
        val lineWidth = trackWidth()
        held.forEachIndexed { index, stretch ->
            stretch.reach((heldRanges[index].end * lineWidth).toFloat(), startPx(index, lineWidth), arrival(index))
        }
    }

    private fun startPx(
        index: Int,
        lineWidth: Int,
    ): Int = (heldRanges[index].start * lineWidth).roundToInt()

    // ---- touch, keys and screen readers ----

    override fun onTouchEvent(event: MotionEvent): Boolean {
        // A drag already begun finishes even when the line is disabled meanwhile.
        if (!isEnabled && !trackingTouch) return false
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                parent?.requestDisallowInterceptTouchEvent(true)
                isPressed = true
                trackingTouch = true
                onTrackingStarted()
                moveTo(event.x)
            }

            MotionEvent.ACTION_MOVE -> {
                if (trackingTouch) moveTo(event.x)
            }

            MotionEvent.ACTION_UP -> {
                if (trackingTouch) moveTo(event.x)
                endTouch { onTrackingStopped() }
            }

            MotionEvent.ACTION_CANCEL -> {
                cancelTouch()
            }
        }
        return true
    }

    /** Ends a touch under way, which the line gets no more of. */
    fun cancelTouch() = endTouch { onTrackingCancelled() }

    private inline fun endTouch(tell: () -> Unit) {
        isPressed = false
        if (!trackingTouch) return
        trackingTouch = false
        tell()
    }

    /** Puts the thumb under the finger at [x]. */
    private fun moveTo(x: Float) {
        val lineWidth = trackWidth()
        if (lineWidth == 0) return
        fraction = ((x - paddingLeft) / lineWidth).toDouble()
        onTrackedTo()
    }

    /** A seek to [target] along the track, as one whole touch. */
    private fun seekTo(target: Double) {
        onTrackingStarted()
        fraction = target
        onTrackedTo()
        onTrackingStopped()
    }

    private fun step(by: Double) = seekTo(fraction + by)

    override fun onKeyDown(
        keyCode: Int,
        event: KeyEvent,
    ): Boolean {
        if (!isEnabled) return super.onKeyDown(keyCode, event)
        return when (keyCode) {
            KeyEvent.KEYCODE_DPAD_RIGHT -> true.also { step(KEY_STEP) }
            KeyEvent.KEYCODE_DPAD_LEFT -> true.also { step(-KEY_STEP) }
            else -> super.onKeyDown(keyCode, event)
        }
    }

    override fun getAccessibilityClassName(): CharSequence = SeekBar::class.java.name

    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        info.rangeInfo =
            AccessibilityNodeInfo.RangeInfo.obtain(
                AccessibilityNodeInfo.RangeInfo.RANGE_TYPE_PERCENT,
                0f,
                PERCENT.toFloat(),
                (fraction * PERCENT).toFloat(),
            )
        if (!isEnabled) return
        info.addAction(AccessibilityNodeInfo.AccessibilityAction.ACTION_SET_PROGRESS)
        info.addAction(AccessibilityNodeInfo.AccessibilityAction.ACTION_SCROLL_FORWARD)
        info.addAction(AccessibilityNodeInfo.AccessibilityAction.ACTION_SCROLL_BACKWARD)
    }

    override fun performAccessibilityAction(
        action: Int,
        arguments: Bundle?,
    ): Boolean = super.performAccessibilityAction(action, arguments) || (isEnabled && seekByAction(action, arguments))

    /** Seeks as a screen reader's [action] asks, and says whether it asks for a seek. */
    private fun seekByAction(
        action: Int,
        arguments: Bundle?,
    ): Boolean {
        val target =
            when (action) {
                AccessibilityNodeInfo.ACTION_SCROLL_FORWARD -> {
                    fraction + ACCESSIBILITY_STEP
                }

                AccessibilityNodeInfo.ACTION_SCROLL_BACKWARD -> {
                    fraction - ACCESSIBILITY_STEP
                }

                android.R.id.accessibilityActionSetProgress -> {
                    arguments
                        ?.takeIf { it.containsKey(AccessibilityNodeInfo.ACTION_ARGUMENT_PROGRESS_VALUE) }
                        ?.let { it.getFloat(AccessibilityNodeInfo.ACTION_ARGUMENT_PROGRESS_VALUE) / PERCENT }
                }

                else -> {
                    null
                }
            }
        target?.let(::seekTo)
        return target != null
    }

    // ---- building parts ----

    private fun part(shape: Int = GradientDrawable.RECTANGLE): View = colorPart(context, shape)

    /** Gives [view] a pill's ends, half its line's height, or a circle's. */
    private fun round(
        view: View,
        circle: Boolean = false,
    ) {
        val shape = view.background as GradientDrawable
        if (circle) {
            shape.shape = GradientDrawable.OVAL
        } else {
            shape.cornerRadius = dp(look.lineHeightDp) / 2f
        }
    }

    /** Gives [view] [startCorner] on its left corners and [endCorner] on its right ones. */
    private fun corners(
        view: View,
        startCorner: Float,
        endCorner: Float,
    ) {
        (view.background as GradientDrawable).cornerRadii =
            floatArrayOf(startCorner, startCorner, endCorner, endCorner, endCorner, endCorner, startCorner, startCorner)
    }

    private fun dp(value: Float): Float = value * density
}
