package fm.bae.app.ui.components

import android.content.Context
import android.graphics.Outline
import android.graphics.drawable.GradientDrawable
import android.view.View
import android.view.ViewGroup
import android.view.ViewOutlineProvider
import fm.bae.app.ui.work.countsViewLayout
import fm.bae.app.ui.work.countsViewMeasure

/**
 * The pieces of a line drawn as views, which a fast value moves with `translationX` so that no frame draws
 * or lays anything out: a group that lays out nothing, the pill outline a line clips its parts to, and a
 * colored part.
 */
internal class LayoutlessGroup(
    context: Context,
) : ViewGroup(context) {
    init {
        clipChildren = false
    }

    override fun onMeasure(
        widthMeasureSpec: Int,
        heightMeasureSpec: Int,
    ) {
        countsViewMeasure(this)
        super.onMeasure(widthMeasureSpec, heightMeasureSpec)
    }

    /** The owner of the group lays out every child itself, some outside the group's own edges. */
    override fun onLayout(
        changed: Boolean,
        l: Int,
        t: Int,
        r: Int,
        b: Int,
    ) = countsViewLayout(this)
}

/** Clips a view to a rounded rectangle whose ends are half its height. */
internal object PillOutline : ViewOutlineProvider() {
    override fun getOutline(
        view: View,
        outline: Outline,
    ) = outline.setRoundRect(0, 0, view.width, view.height, view.height / 2f)
}

/** A view that draws one [shape] in one color, drawn once and then only moved. */
internal fun colorPart(
    context: Context,
    shape: Int = GradientDrawable.RECTANGLE,
): View =
    View(context).apply {
        importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        background = GradientDrawable().apply { this.shape = shape }
    }

/** Sets the color of a part made by [colorPart]. */
internal fun View.setPartColor(color: Int) = (background as GradientDrawable).setColor(color)
