package fm.bae.app.ui.components

import android.content.Context
import android.view.View
import android.widget.LinearLayout
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.viewinterop.AndroidView
import fm.bae.app.ui.work.countsViewLayout
import fm.bae.app.ui.work.countsViewMeasure
import fm.bae.fastvalues.FastValueArrival
import fm.bae.fastvalues.LatestSource
import fm.bae.fastvalues.ValueFollowing

/**
 * A view of a long call's step, gone between steps: it follows the call's stream and hands each step it holds to
 * [draw].
 */
abstract class StepView<Step : Any>(
    context: Context,
) : LinearLayout(context) {
    private val following = ValueFollowing<Step>(::show)
    private lateinit var stepKey: (Step) -> String
    private lateinit var fraction: (Step) -> Double?

    /** The key of the step the view shows. */
    private var shownKey: String? = null

    /** Whether a step runs, as last shown and told to [onStepping]; null until the View shows what its stream holds. */
    private var shown: Boolean? = null

    var onStepping: (Boolean) -> Unit = {}

    init {
        visibility = View.GONE
    }

    /** How a step reads: which it is, and how much of it is done, null when it counts nothing; told before [follow]. */
    fun describe(
        stepKey: (Step) -> String,
        fraction: (Step) -> Double?,
    ) {
        this.stepKey = stepKey
        this.fraction = fraction
    }

    /** Follow [steps]; a new call starts from nothing shown, so its first show tells [onStepping]. */
    fun follow(steps: LatestSource<Step>) {
        if (!following.follows(steps)) shown = null
        following.follow(steps)
    }

    fun stopFollowing() = following.stop()

    /**
     * Shows the step of [key], [done] of the way through it or null when it counts nothing. [isNew] when the view
     * showed another step, or none, before it; a share arrives as [arrival] says.
     */
    protected abstract fun draw(
        key: String,
        done: Double?,
        arrival: FastValueArrival,
        isNew: Boolean,
    )

    private fun show(
        step: Step?,
        arrival: FastValueArrival,
    ) {
        if (step != null) {
            val key = stepKey(step)
            val isNew = key != shownKey
            shownKey = key
            // A new step's share shows where the step stands, at once.
            draw(key, fraction(step), if (isNew) FastValueArrival.CURRENT else arrival, isNew)
        }
        val started = step != null
        if (started == shown) return
        shown = started
        visibility = if (started) View.VISIBLE else View.GONE
        // ValueFollowing can show during a View update, which mustn't change
        // composition state itself.
        post { onStepping(started) }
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
    }
}

/**
 * [idle] until the call that [steps] follows runs a step, then the step's view in its place, which [factory] makes
 * and [update] styles and tells how to read a step. Only a step starting or ending recomposes, and tells
 * [onStepping]. With no call to follow, [idle] alone.
 */
@Composable
internal fun <Step : Any, V : StepView<Step>> FollowedStep(
    steps: LatestSource<Step>?,
    factory: (Context) -> V,
    update: (V) -> Unit,
    modifier: Modifier = Modifier,
    onStepping: (Boolean) -> Unit = {},
    idle: @Composable () -> Unit,
) {
    val stepping = remember(steps) { mutableStateOf(false) }
    IdleBetweenSteps(stepping, followsSteps = steps != null, idle)
    if (steps != null) {
        AndroidView(
            modifier = modifier,
            factory = factory,
            update = { view ->
                update(view)
                view.onStepping = { started ->
                    stepping.value = started
                    onStepping(started)
                }
                view.follow(steps)
            },
            onRelease = { view -> view.stopFollowing() },
        )
    }
}

/** The idle content, unless a step runs; it reads [stepping] here, so a step starting or ending runs only this. */
@Composable
private fun IdleBetweenSteps(
    stepping: State<Boolean>,
    followsSteps: Boolean,
    idle: @Composable () -> Unit,
) {
    if (!stepping.value || !followsSteps) idle()
}
