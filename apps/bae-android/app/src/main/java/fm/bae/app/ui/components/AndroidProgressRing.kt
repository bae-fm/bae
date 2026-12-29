package fm.bae.app.ui.components

import androidx.compose.foundation.layout.Box
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import fm.bae.app.R
import fm.bae.app.ui.appearance.LocalAppearanceStore
import fm.bae.app.ui.appearance.appearanceColorScheme
import fm.bae.app.ui.work.countsLayout
import fm.bae.fastvalues.LatestSource

/**
 * The progress ring, as far across as the spinner beside small text is: it shows [content] in the accent over a
 * hairline. A followed share reaches the ring from its stream, so arriving bytes recompose nothing while the ring
 * fills; a change between turning and filling recomposes the arc alone. [onStage] draws the ring in the dark colours,
 * on the gallery's stage, which stays dark in both appearances.
 */
@Composable
fun AndroidProgressRing(
    content: RingShare,
    modifier: Modifier = Modifier,
    onStage: Boolean = false,
) {
    val colors = if (onStage) stageColors() else MaterialTheme.colorScheme
    val state = remember { RingState(content) }
    SideEffect { state.show(content) }
    ProgressRingLayers(state, colors.primary, colors.outlineVariant, modifier.countsLayout("AndroidProgressRing"))
}

/** The colour roles of the chosen appearance in its dark mode. */
@Composable
private fun stageColors(): ColorScheme {
    val preferences by LocalAppearanceStore.current.preferences.collectAsState()
    return remember(preferences) { appearanceColorScheme(preferences, dark = true) }
}

/**
 * The ring of a long call's steps: [idle] until the call runs a step, then a ring in its place that fills to the
 * step's [fraction] done and turns for a step that counts nothing (null). The ring shows each value [steps] hands it,
 * gliding within a step, which [stepKey] names. A step starting or ending recomposes, a change between turning and
 * filling recomposes the arc alone, and a new share recomposes nothing. With no call to follow, [idle] alone.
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
        val state = remember(steps) { RingState() }
        val stepping = remember(steps) { mutableStateOf(false) }
        val following =
            remember(steps) {
                StepFollowing<Step>(
                    draw = { _, done, arrival, _ -> state.showStep(done, arrival) },
                    onStepping = { stepping.value = it },
                )
            }
        SideEffect {
            following.describe(stepKey, fraction)
            steps?.let(following::follow)
        }
        DisposableEffect(following) { onDispose { following.stop() } }
        IdleBetweenSteps(stepping, idle) {
            ProgressRingLayers(state, MaterialTheme.colorScheme.primary, MaterialTheme.colorScheme.outlineVariant)
        }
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
