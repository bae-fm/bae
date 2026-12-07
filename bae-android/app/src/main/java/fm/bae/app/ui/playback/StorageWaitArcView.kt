package fm.bae.app.ui.playback

import android.content.Context
import androidx.annotation.DrawableRes
import fm.bae.app.BugReports
import fm.bae.app.ui.components.LoopingVectorView

/**
 * An arc turning around the play/pause control, shown while the track's load waits on storage: [loop], the arc of
 * the control's [PlayPauseSize], a quarter of a circle from the top, turning anticlockwise once a second while it is
 * in a window, unless the system's animations are off. Android's render thread turns it.
 */
internal class StorageWaitArcView(
    context: Context,
    @DrawableRes loop: Int,
    bugs: BugReports,
) : LoopingVectorView(context, loop, bugs) {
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
