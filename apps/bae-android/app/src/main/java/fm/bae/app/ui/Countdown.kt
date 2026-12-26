package fm.bae.app.ui

import androidx.compose.foundation.layout.Spacer
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.LongState
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.layout
import androidx.compose.ui.node.Ref
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.getTextLayoutResult
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.text
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.drawText
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.constrainHeight
import androidx.compose.ui.unit.constrainWidth
import fm.bae.app.coreString
import fm.bae.app.ui.appearance.withTabularDigits
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.delay
import uniffi.bae_bridge_shared.BridgeCountdown
import kotlin.math.roundToInt

private const val MILLIS_PER_SECOND = 1_000L
private const val MEASURED_PER_DIGIT_COUNT = 100
private const val DECIMAL_BASE = 10L

/**
 * Whole seconds from [nowMs] until [deadlineMs], rounded up so a countdown never
 * reads 0 before its deadline, and never below 0.
 */
fun countdownSecondsLeft(
    deadlineMs: Long,
    nowMs: Long,
): Long = (maxOf(0L, deadlineMs - nowMs) + MILLIS_PER_SECOND - 1) / MILLIS_PER_SECOND

/**
 * The seconds whose lines, in digits of one width, are as wide and as high as each line that a countdown with [left]
 * seconds has left to show: the first hundred numbers of each count of digits. A whole number's plural form depends on
 * its last two digits, apart from the smallest numbers and round millions, so those hundred take each form of their
 * count of digits. A provider's wait has no longest length, and this way a long one measures few lines.
 */
fun countdownSecondsToMeasure(left: Long): List<Long> {
    val measured = mutableListOf<Long>()
    var first = 0L
    var following = DECIMAL_BASE
    while (first <= left) {
        measured += first..minOf(left, following - 1, first + MEASURED_PER_DIGIT_COUNT - 1)
        first = following
        following *= DECIMAL_BASE
    }
    return measured
}

/**
 * The time to count down from, read from [nowMs] again as each whole second before [deadlineMs] passes, until the
 * deadline. A caller that reads it outside composition composes nothing as a second passes.
 */
@Composable
private fun rememberCountdownNow(
    deadlineMs: Long,
    nowMs: () -> Long,
): LongState {
    val now = remember(deadlineMs) { mutableLongStateOf(nowMs()) }
    LaunchedEffect(deadlineMs) {
        while (now.longValue < deadlineMs) {
            // Wake as the next whole second before the deadline passes.
            val untilNextSecond = (deadlineMs - now.longValue) % MILLIS_PER_SECOND
            delay(if (untilNextSecond == 0L) MILLIS_PER_SECOND else untilNextSecond)
            now.longValue = nowMs()
        }
    }
    return now
}

/**
 * Core's countdown line: its message with the whole seconds left until its moment as the `seconds` argument, in [style]
 * and [color] with digits of one width, and read out as it changes. The line's box fits the widest line that the
 * countdown has left to show, wrapped at the width offered, so a new second draws the line again and composes and lays
 * out nothing.
 */
@Composable
fun CountdownLine(
    countdown: BridgeCountdown,
    style: TextStyle,
    color: Color,
) {
    val context = LocalContext.current
    val locale = LocalConfiguration.current.locales[0]
    val nowMs = LocalNowMs.current
    val deadlineMs = countdown.until.toEpochMilli()
    val now = rememberCountdownNow(deadlineMs, nowMs)
    val measurer = rememberTextMeasurer()
    val drawnStyle = style.withTabularDigits().copy(color = color)

    fun line(secondsLeft: Long) = context.coreString(countdown.key, mapOf("seconds" to secondsLeft))
    val measuredLines =
        remember(countdown, context, locale) {
            countdownSecondsToMeasure(countdownSecondsLeft(deadlineMs, nowMs())).map(::line)
        }
    val boxWidth = remember { Ref<Int>() }

    fun presentLine() = line(countdownSecondsLeft(deadlineMs, now.longValue))

    // As wide as the box, so that the line starts at the box's start edge in either direction.
    fun presentLayout(width: Int) =
        measurer.measure(presentLine(), drawnStyle, constraints = Constraints.fixedWidth(width))
    Spacer(
        modifier =
            Modifier
                .semantics {
                    text = AnnotatedString(presentLine())
                    liveRegion = LiveRegionMode.Polite
                    // As a Text does, the line gives the layout that it is drawn with.
                    getTextLayoutResult { results -> boxWidth.value?.let { results.add(presentLayout(it)) } ?: false }
                }.layout { measurable, constraints ->
                    val offered = Constraints(maxWidth = constraints.maxWidth)
                    val sizes = measuredLines.map { measurer.measure(it, drawnStyle, constraints = offered).size }
                    val width = constraints.constrainWidth(sizes.maxOf { it.width })
                    val height = constraints.constrainHeight(sizes.maxOf { it.height })
                    boxWidth.value = width
                    // The drawing below belongs to what this modifier measures, so it is measured and placed.
                    val placeable = measurable.measure(Constraints.fixed(width, height))
                    layout(width, height) { placeable.place(0, 0) }
                }.drawBehind { drawText(presentLayout(size.width.roundToInt())) }
                .countsLayout("CountdownLine"),
    )
}
