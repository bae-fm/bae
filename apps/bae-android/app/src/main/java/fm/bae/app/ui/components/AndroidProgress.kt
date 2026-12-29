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
import uniffi.bae_bridge_shared.BridgeOpenProgress

/** The maximum width of a standalone progress step on a page. */
val STEP_LINE_MAX_WIDTH = 340.dp

/** What a step shows under [AndroidProgress]. */
enum class StepLook {
    /** The step's title over its bar. */
    BAR,

    /** The title alone, for a place where a ring beside it already shows how far the step is. */
    WORDS,
}

/**
 * What shows while a long call runs: [idle] until the call runs a step, then
 * the step's [title], looked up from its [stepKey] when that changes, over a bar of its [fraction]
 * done, or a moving bar for a step that counts nothing (null), in its place, which a View shows from
 * each value [steps] hands it, the bar gliding within a step. Only a step starting or ending
 * recomposes, and tells [onStepping]. With no call to follow, [idle] alone.
 * With [look] [StepLook.WORDS] the step shows as its title alone. The step's words take [textColor].
 */
@Composable
fun <Step : Any> AndroidProgress(
    steps: LatestSource<Step>?,
    stepKey: (Step) -> String,
    title: (String) -> String,
    fraction: (Step) -> Double?,
    modifier: Modifier = Modifier,
    look: StepLook = StepLook.BAR,
    textColor: Color = MaterialTheme.colorScheme.onSurface,
    onStepping: (Boolean) -> Unit = {},
    idle: @Composable () -> Unit,
) {
    Column(modifier = modifier.countsLayout("AndroidProgress"), horizontalAlignment = Alignment.CenterHorizontally) {
        val accent = MaterialTheme.colorScheme.primary
        val text = textColor.toArgb()
        val style = ThemeText.body.style
        val bugs = LocalBugReports.current
        val stepping = remember(steps) { mutableStateOf(false) }
        IdleBetweenSteps(stepping, idle)
        if (steps != null) {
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
                    view.describe(stepKey, fraction)
                    view.title = title
                    view.look = look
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

/** A library open's [steps], each named as core words its key, over a bar of its share done; the rest as above. */
@Composable
fun AndroidProgress(
    steps: LatestSource<BridgeOpenProgress>?,
    modifier: Modifier = Modifier,
    look: StepLook = StepLook.BAR,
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
        look = look,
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

/** A call's step: its title, over its bar in the [StepLook.BAR] look. The view is gone between steps. */
class StepProgressView<Step : Any>(
    context: Context,
    bugs: BugReports,
) : LinearLayout(context) {
    private val following = StepFollowing<Step>(::draw, ::showStepping)
    private val label = TextView(context).apply { includeFontPadding = false }
    private val line = FrameLayout(context)
    private val bar = AndroidProgressBarView(context, bugs)

    /** The words for a step's key. */
    lateinit var title: (String) -> String

    var look: StepLook = StepLook.BAR
        set(value) {
            field = value
            bar.visibility = if (value == StepLook.BAR) View.VISIBLE else View.GONE
        }

    var onStepping: (Boolean) -> Unit = {}

    init {
        visibility = View.GONE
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

    /** How a step reads, as [StepFollowing.describe] takes it; told before [follow]. */
    fun describe(
        stepKey: (Step) -> String,
        fraction: (Step) -> Double?,
    ) = following.describe(stepKey, fraction)

    fun follow(steps: LatestSource<Step>) = following.follow(steps)

    fun stopFollowing() = following.stop()

    private fun showStepping(started: Boolean) {
        visibility = if (started) View.VISIBLE else View.GONE
        // ValueFollowing can show during a View update, which mustn't change composition state itself.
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

    private fun draw(
        key: String,
        done: Double?,
        arrival: FastValueArrival,
        isNew: Boolean,
    ) {
        if (isNew) {
            val words = title(key)
            label.text = words
            bar.contentDescription = words
        }
        if (done != null) {
            bar.showFraction(done.toFloat(), arrival)
        } else {
            bar.showMoving()
        }
    }
}
