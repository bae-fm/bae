package fm.bae.app.ui.components

import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import fm.bae.fastvalues.FastValueArrival
import fm.bae.fastvalues.LatestSource
import fm.bae.fastvalues.ValueFollowing

/**
 * Follows a long call's steps from its stream: [draw] gets each step it holds, and [onStepping] hears when a step
 * starts or ends. [describe] says how a step reads, before [follow].
 */
internal class StepFollowing<Step : Any>(
    private val draw: (key: String, done: Double?, arrival: FastValueArrival, isNew: Boolean) -> Unit,
    private val onStepping: (Boolean) -> Unit,
) {
    private val following = ValueFollowing<Step>(::show)
    private lateinit var stepKey: (Step) -> String
    private lateinit var fraction: (Step) -> Double?

    /** The key of the step last drawn. */
    private var shownKey: String? = null

    /** Whether a step runs, as last told to [onStepping]; null until the stream's first show. */
    private var stepping: Boolean? = null

    /** How a step reads: which it is, and how much of it is done, null when it counts nothing. */
    fun describe(
        stepKey: (Step) -> String,
        fraction: (Step) -> Double?,
    ) {
        this.stepKey = stepKey
        this.fraction = fraction
    }

    /** Follow [steps]; a new call starts from nothing shown, so its first show tells [onStepping]. */
    fun follow(steps: LatestSource<Step>) {
        if (!following.follows(steps)) stepping = null
        following.follow(steps)
    }

    fun stop() = following.stop()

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
        if (started == stepping) return
        stepping = started
        onStepping(started)
    }
}

/**
 * [running] while a step runs, else [idle]; it reads [stepping] here, so a step starting or ending runs only this.
 */
@Composable
internal fun IdleBetweenSteps(
    stepping: State<Boolean>,
    idle: @Composable () -> Unit,
    running: @Composable () -> Unit = {},
) {
    if (stepping.value) running() else idle()
}
