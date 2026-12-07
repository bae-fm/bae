package fm.bae.app.ui.playback

import android.content.Context
import androidx.annotation.DrawableRes
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.ui.components.LoopingVectorView

/**
 * The arc's two sizes: the box around the bar's play glyph and around the full player's. The arc's stroke is 2.5dp
 * at both, so each size has its own drawing, whose viewport is the box in dp.
 */
internal enum class StorageWaitArcSize(
    val box: Dp,
    @param:DrawableRes val loop: Int,
) {
    BAR(40.dp, R.drawable.storage_wait_arc_bar),
    FULL(64.dp, R.drawable.storage_wait_arc_full),
}

/**
 * An arc turning around the play/pause control, shown while the track's load waits on storage: a quarter of a
 * circle from the top, turning anticlockwise once a second while it is in a window, unless the system's animations
 * are off. Android's render thread turns it.
 */
internal class StorageWaitArcView(
    context: Context,
    size: StorageWaitArcSize,
) : LoopingVectorView(context, size.loop) {
    private var color: Int? = null

    init {
        importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_YES
        accessibilityLiveRegion = ACCESSIBILITY_LIVE_REGION_POLITE
    }

    /** Whether the arc is out to turn: from when the view is attached to a window until it is detached. */
    internal val isTurning: Boolean
        get() = isAttachedToWindow

    /** Draw in [color], read out as [label]. */
    fun style(
        color: Int,
        label: String,
    ) {
        contentDescription = label
        if (this.color == color) return
        this.color = color
        setLayers(listOf(Layer(tint = color)))
    }
}
