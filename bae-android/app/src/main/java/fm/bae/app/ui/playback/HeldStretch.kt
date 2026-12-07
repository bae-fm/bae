package fm.bae.app.ui.playback

import android.content.Context
import android.graphics.drawable.GradientDrawable
import android.view.View
import android.view.ViewGroup
import android.view.ViewOutlineProvider
import fm.bae.app.ui.components.LayoutlessGroup
import fm.bae.app.ui.components.colorPart
import fm.bae.app.ui.components.setPartColor
import fm.bae.fastvalues.FastValueArrival
import fm.bae.fastvalues.PixelGlide

/**
 * One stretch of a seek line's track whose bytes are here, drawn as views so that its growing end moves
 * with `translationX`: a half disc that rounds its start, and a pill with a square start that is clipped
 * at its start and moves under its end. Where the stretch starts changes rarely, and only [place] lays
 * it out then; [reach] moves the end.
 */
internal class HeldStretch(
    context: Context,
    private val lineHeight: Int,
) {
    private val capClip = clipped(context)
    private val cap = colorPart(context, GradientDrawable.OVAL)
    private val bodyClip = clipped(context)
    private val body =
        colorPart(context).also { (it.background as GradientDrawable).cornerRadii = endRounded(lineHeight / 2f) }
    private var bodyStart = 0
    private var lineWidth = 0

    /** The stretch's end, in pixels along the line, which moves the pill. */
    private val end = PixelGlide(::moveEnd)
    private var start = 0

    init {
        capClip.addView(cap)
        bodyClip.addView(body)
    }

    fun addTo(
        line: ViewGroup,
        index: Int,
    ) {
        line.addView(capClip, index)
        line.addView(bodyClip, index + 1)
    }

    fun removeFrom(line: ViewGroup) {
        line.removeView(capClip)
        line.removeView(bodyClip)
    }

    fun setColor(color: Int) {
        cap.setPartColor(color)
        body.setPartColor(color)
    }

    /** Lays the stretch out for a line [width] px wide, from [start] px along it. */
    fun place(
        start: Int,
        width: Int,
    ) {
        val half = lineHeight / 2
        lineWidth = width
        bodyStart = start + half
        capClip.layout(start, 0, bodyStart, lineHeight)
        cap.layout(0, 0, lineHeight, lineHeight)
        bodyClip.layout(bodyStart, 0, maxOf(width, bodyStart), lineHeight)
        body.layout(0, 0, maxOf(width - bodyStart, 0), lineHeight)
    }

    /** Puts the stretch's end [end] px along the line, by moving the pill: a pushed end glides there. */
    fun reach(
        end: Float,
        start: Int,
        arrival: FastValueArrival,
    ) {
        this.start = start
        this.end.moveTo(end, arrival)
    }

    private fun moveEnd(end: Float) {
        body.translationX = end - lineWidth
        cap.visibility = if (end > start) View.VISIBLE else View.INVISIBLE
    }

    /** Corner radii that round a part's right end only: the line's own clip rounds a start that reaches it. */
    private fun endRounded(radius: Float) = floatArrayOf(0f, 0f, radius, radius, radius, radius, 0f, 0f)

    private fun clipped(context: Context) =
        LayoutlessGroup(context).apply {
            clipToOutline = true
            outlineProvider = ViewOutlineProvider.BOUNDS
        }
}
