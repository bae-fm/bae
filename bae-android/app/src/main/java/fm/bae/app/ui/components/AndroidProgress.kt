package fm.bae.app.ui.components

import android.content.Context
import android.text.TextUtils
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.TextView
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import fm.bae.app.BugReports
import fm.bae.app.LocalBugReports
import fm.bae.app.coreString
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.work.countsLayout
import fm.bae.app.ui.work.countsViewLayout
import fm.bae.app.ui.work.countsViewMeasure
import fm.bae.fastvalues.FastValueArrival
import fm.bae.fastvalues.LatestSource
import fm.bae.fastvalues.ValueFollowing
import uniffi.bae_bridge_shared.BridgeOpenProgress

/** The maximum width of a standalone progress step on a page. */
val STEP_LINE_MAX_WIDTH = 340.dp

/**
 * What shows while a long call runs: [idle] until the call runs a step, then
 * the step's [title], looked up from its [stepKey] when that changes, over a bar of its [fraction]
 * done, or a moving bar for a step that counts nothing (null), in its place, which a View shows from
 * each value [steps] hands it, the bar gliding within a step. Only a step starting or ending
 * recomposes, and tells [onStepping]. With no call to follow, [idle] alone.
 * With [bar] false the step shows as its title alone, for a place where a
 * spinner beside it already says it runs. The step's words take [textColor].
 */
@Composable
fun <Step : Any> AndroidProgress(
    steps: LatestSource<Step>?,
    stepKey: (Step) -> String,
    title: (String) -> String,
    fraction: (Step) -> Double?,
    modifier: Modifier = Modifier,
    bar: Boolean = true,
    textColor: Color = MaterialTheme.colorScheme.onSurface,
    onStepping: (Boolean) -> Unit = {},
    idle: @Composable () -> Unit,
) {
    val stepping = remember(steps) { mutableStateOf(false) }
    Column(modifier = modifier.countsLayout("AndroidProgress"), horizontalAlignment = Alignment.CenterHorizontally) {
        IdleBetweenSteps(stepping, followsSteps = steps != null, idle)
        if (steps != null) {
            val accent = MaterialTheme.colorScheme.primary
            val text = textColor.toArgb()
            val style = ThemeText.body.style
            val bugs = LocalBugReports.current
            AndroidView(
                modifier = Modifier.fillMaxWidth(),
                factory = { context -> StepProgressView<Step>(context, bugs) },
                update = { view ->
                    view.applyStyle(
                        accent = accent,
                        text = text,
                        textSizeSp = style.fontSize.value,
                        lineHeightSp = style.lineHeight.value,
                    )
                    view.describe(stepKey, title, fraction)
                    view.showsBar = bar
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

/** A library open's [steps], each named as core words its key, over a bar of its share done; the rest as above. */
@Composable
fun AndroidProgress(
    steps: LatestSource<BridgeOpenProgress>?,
    modifier: Modifier = Modifier,
    bar: Boolean = true,
    textColor: Color = MaterialTheme.colorScheme.onSurface,
    onStepping: (Boolean) -> Unit = {},
    idle: @Composable () -> Unit,
) {
    val context = LocalContext.current
    AndroidProgress(
        steps = steps,
        stepKey = { it.key },
        title = { context.coreString(it) },
        fraction = { it.fraction },
        modifier = modifier,
        bar = bar,
        textColor = textColor,
        onStepping = onStepping,
        idle = idle,
    )
}

/**
 * What shows while a call runs that has no steps to follow: [title], the words for what it does, over a moving bar
 * that screen readers name by [title], as a step that counts nothing shows.
 */
@Composable
fun AndroidProgress(
    title: String,
    modifier: Modifier = Modifier,
) {
    Column(
        modifier = modifier.countsLayout("AndroidProgress"),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
    ) {
        Text(title, style = ThemeText.body.style, color = MaterialTheme.colorScheme.onSurface)
        MovingBar(description = title)
    }
}

/**
 * A bar that moves with no share to show, as the line for syncing has none: the accent over a
 * track of the accent's tint, drawn as [AndroidProgressBarView] draws a step that counts nothing. Screen
 * readers name it [description], the line's words.
 */
@Composable
fun MovingBar(
    description: String,
    modifier: Modifier = Modifier,
) {
    val accent = MaterialTheme.colorScheme.primary
    val bugs = LocalBugReports.current
    AndroidView(
        modifier = modifier.fillMaxWidth().countsLayout("MovingBar"),
        factory = { context -> AndroidProgressBarView(context, bugs).apply { showMoving() } },
        update = { view ->
            view.contentDescription = description
            view.applyAccent(accent)
        },
    )
}

/** A call's step over its bar, gone between steps. */
class StepProgressView<Step : Any>(
    context: Context,
    bugs: BugReports,
) : LinearLayout(context) {
    private val label = TextView(context).apply { includeFontPadding = false }
    private val line = FrameLayout(context)
    private val bar = AndroidProgressBarView(context, bugs)
    private val following = ValueFollowing<Step>(::show)
    private lateinit var stepKey: (Step) -> String
    private lateinit var title: (String) -> String
    private lateinit var fraction: (Step) -> Double?

    /** The key of the step the label shows, which the title is looked up from only when it changes. */
    private var shownKey: String? = null

    /** Whether a step runs, as last shown and told to [onStepping]; null until the View shows what its stream holds. */
    private var shown: Boolean? = null

    var onStepping: (Boolean) -> Unit = {}

    /** Whether the bar shows under the step's title. */
    var showsBar: Boolean = true
        set(value) {
            field = value
            bar.visibility = if (value) View.VISIBLE else View.GONE
        }

    init {
        orientation = VERTICAL
        layoutParams = LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT)
        // The label spans the line and is one line tall, so new words draw it again and lay nothing out.
        label.isSingleLine = true
        label.ellipsize = TextUtils.TruncateAt.END
        line.addView(
            label,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
                Gravity.CENTER_VERTICAL,
            ),
        )
        addView(line, LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        val gap =
            TypedValue.applyDimension(
                TypedValue.COMPLEX_UNIT_DIP,
                ThemeSpace.related.value,
                resources.displayMetrics,
            )
        addView(
            bar,
            LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply {
                topMargin = gap.toInt()
            },
        )
        visibility = View.GONE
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

    fun applyStyle(
        accent: Color,
        text: Int,
        textSizeSp: Float,
        lineHeightSp: Float,
    ) {
        bar.applyAccent(accent)
        label.setTextColor(text)
        label.setTextSize(TypedValue.COMPLEX_UNIT_SP, textSizeSp)
        // The words sit centred in a line box of the style's line height, as Text draws them, and the box is what
        // spaces the bar below.
        line.minimumHeight =
            TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_SP, lineHeightSp, resources.displayMetrics).toInt()
    }

    /** How a step reads: its name, and how much of it is done, null when it counts nothing; told before [follow]. */
    fun describe(
        stepKey: (Step) -> String,
        title: (String) -> String,
        fraction: (Step) -> Double?,
    ) {
        this.stepKey = stepKey
        this.title = title
        this.fraction = fraction
    }

    /** Follow [steps]; a new call starts from nothing shown, so its first show tells [onStepping]. */
    fun follow(steps: LatestSource<Step>) {
        if (!following.follows(steps)) shown = null
        following.follow(steps)
    }

    fun stopFollowing() = following.stop()

    private fun show(
        step: Step?,
        arrival: FastValueArrival,
    ) {
        if (step != null) {
            val key = stepKey(step)
            // A new step's bar starts where the step stands, at once.
            val sameStep = key == shownKey
            if (!sameStep) {
                shownKey = key
                val words = title(key)
                label.text = words
                bar.contentDescription = words
            }
            val done = fraction(step)
            if (done != null) {
                bar.showFraction(done.toFloat(), if (sameStep) arrival else FastValueArrival.CURRENT)
            } else {
                bar.showMoving()
            }
        }
        val started = step != null
        if (started == shown) return
        shown = started
        visibility = if (started) View.VISIBLE else View.GONE
        // ValueFollowing can show during a View update, which mustn't change
        // composition state itself.
        post { onStepping(started) }
    }
}
