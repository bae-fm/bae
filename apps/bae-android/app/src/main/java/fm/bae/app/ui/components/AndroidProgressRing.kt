package fm.bae.app.ui.components

import android.content.Context
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.viewinterop.AndroidView
import fm.bae.app.BugReports
import fm.bae.app.LocalBugReports
import fm.bae.app.R
import fm.bae.app.ui.appearance.LocalAppearanceStore
import fm.bae.app.ui.appearance.ThemeIcon
import fm.bae.app.ui.appearance.appearanceColorScheme
import fm.bae.app.ui.work.countsLayout
import fm.bae.fastvalues.FastValueArrival
import fm.bae.fastvalues.LatestSource

/**
 * The progress ring, as far across as the spinner beside small text is: it shows [content] in the accent over a
 * hairline. A followed share reaches the view from its stream, so arriving bytes recompose nothing. [onStage] draws it
 * in the dark colours, on the gallery's stage, which stays dark in both appearances.
 */
@Composable
fun AndroidProgressRing(
    content: RingShare,
    modifier: Modifier = Modifier,
    onStage: Boolean = false,
) {
    val colors = if (onStage) stageColors() else MaterialTheme.colorScheme
    val accent = colors.primary
    val hairline = colors.outlineVariant
    val bugs = LocalBugReports.current
    AndroidView(
        modifier = modifier.size(ThemeIcon.small).countsLayout("AndroidProgressRing"),
        factory = { context -> AndroidProgressRingView(context, bugs) },
        update = { view ->
            view.applyColors(accent, hairline)
            view.show(content)
        },
        onRelease = { view -> view.stopFollowing() },
    )
}

/** The colour roles of the chosen appearance in its dark mode. */
@Composable
private fun stageColors(): ColorScheme {
    val preferences by LocalAppearanceStore.current.preferences.collectAsState()
    return remember(preferences) { appearanceColorScheme(preferences, dark = true) }
}

/**
 * The ring of a long call's steps: [idle] until the call runs a step, then a ring in its place that fills to the
 * step's [fraction] done and turns for a step that counts nothing (null). A View shows each value [steps] hands it,
 * the ring gliding within a step, which [stepKey] names; only a step starting or ending recomposes. With no call to
 * follow, [idle] alone.
 */
@Composable
fun <Step : Any> AndroidStepRing(
    steps: LatestSource<Step>?,
    stepKey: (Step) -> String,
    fraction: (Step) -> Double?,
    modifier: Modifier = Modifier,
    idle: @Composable () -> Unit,
) {
    Box(modifier = modifier.countsLayout("AndroidStepRing"), contentAlignment = Alignment.Center) {
        val accent = MaterialTheme.colorScheme.primary
        val hairline = MaterialTheme.colorScheme.outlineVariant
        val bugs = LocalBugReports.current
        FollowedStep(
            steps = steps,
            factory = { context -> StepRingView<Step>(context, bugs) },
            update = { view ->
                view.applyColors(accent, hairline)
                view.describe(stepKey, fraction)
            },
            modifier = Modifier.size(ThemeIcon.small),
            idle = idle,
        )
    }
}

/** Screen readers hear the ring that [content] draws, which is decoration, as the wait it shows. */
@Composable
fun LoadingRing(
    modifier: Modifier = Modifier,
    content: @Composable () -> Unit,
) {
    val loading = stringResource(R.string.progress_loading)
    Box(
        modifier =
            modifier
                .semantics {
                    contentDescription = loading
                    progressBarRangeInfo = ProgressBarRangeInfo.Indeterminate
                }.countsLayout("LoadingRing"),
        contentAlignment = Alignment.Center,
    ) {
        content()
    }
}

/** A call's step as a ring. */
private class StepRingView<Step : Any>(
    context: Context,
    bugs: BugReports,
) : StepView<Step>(context) {
    private val ring = AndroidProgressRingView(context, bugs)

    init {
        addView(ring, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT))
    }

    fun applyColors(
        accent: Color,
        hairline: Color,
    ) = ring.applyColors(accent, hairline)

    override fun draw(
        key: String,
        done: Double?,
        arrival: FastValueArrival,
        isNew: Boolean,
    ) = ring.showStep(done, arrival)
}
