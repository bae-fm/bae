package fm.bae.app.ui.welcome

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.data.LibraryHome
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidProgress
import fm.bae.app.ui.components.AndroidSpinner
import fm.bae.app.ui.components.STEP_LINE_MAX_WIDTH
import fm.bae.app.ui.settings.cloudProviderLabel
import fm.bae.app.ui.work.countsLayout
import fm.bae.fastvalues.LatestSource
import uniffi.bae_bridge_shared.BridgeBootstrapStatus
import uniffi.bae_bridge_shared.BridgeBootstrapStep

/**
 * The counted step a restore, join or reset runs, opening or loading, over a
 * bar of how much of it is done, drawn from each value of [steps]; [idle]
 * while it runs none. A step starting or ending tells [onStepping].
 */
@Composable
fun BootstrapStepLine(
    steps: LatestSource<BridgeBootstrapStep>?,
    modifier: Modifier = Modifier,
    onStepping: (Boolean) -> Unit = {},
    idle: @Composable () -> Unit,
) {
    val context = LocalContext.current
    AndroidProgress(
        steps = steps,
        stepKey = { step ->
            when (step) {
                is BridgeBootstrapStep.Opening -> step.progress.key
                is BridgeBootstrapStep.Loading -> step.progress.key
            }
        },
        title = { context.coreString(it) },
        fraction = { step ->
            when (step) {
                is BridgeBootstrapStep.Opening -> step.progress.fraction
                is BridgeBootstrapStep.Loading -> step.progress.fraction
            }
        },
        modifier = modifier.countsLayout("BootstrapStepLine"),
        onStepping = onStepping,
        idle = idle,
    )
}

/**
 * What a running restore, join or reset waits on now, a line each; none
 * while it runs a counted step, which its [BootstrapStepLine] draws, while it
 * waits for approval, or before it says where it stands, where the caller
 * names the call itself.
 */
@Composable
fun StatusLines(status: BridgeBootstrapStatus?) {
    val context = LocalContext.current
    val lines =
        when (status) {
            null, BridgeBootstrapStatus.Opening, BridgeBootstrapStatus.Loading -> {
                emptyList()
            }

            is BridgeBootstrapStatus.SigningIn -> {
                listOf(stringResource(R.string.onboarding_status_signing_in, cloudProviderLabel(status.provider)))
            }

            BridgeBootstrapStatus.Connecting -> {
                listOf(stringResource(R.string.onboarding_status_connecting))
            }

            BridgeBootstrapStatus.Registering -> {
                listOf(stringResource(R.string.onboarding_status_registering))
            }

            BridgeBootstrapStatus.Committing -> {
                listOf(stringResource(R.string.onboarding_status_finishing))
            }

            is BridgeBootstrapStatus.Pending -> {
                status.records.map { context.coreString(it.reason.key) }
            }

            is BridgeBootstrapStatus.WaitingForApproval -> {
                emptyList()
            }
        }
    lines.forEach { line ->
        Text(
            text = line,
            style = ThemeText.body.style,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            textAlign = TextAlign.Center,
        )
    }
}

/**
 * A device reset loading its library: the counted step it is on over its bar,
 * drawn from each value of [steps], or a spinner over what it waits on,
 * which before its first report is the reset itself.
 */
@Composable
fun ResettingScreen(
    status: State<BridgeBootstrapStatus?>,
    steps: LatestSource<BridgeBootstrapStep>?,
    from: LibraryHome?,
    modifier: Modifier = Modifier,
) {
    Box(
        modifier = modifier.fillMaxSize().padding(ThemeSpace.page).countsLayout("ResettingScreen"),
        contentAlignment = Alignment.Center,
    ) {
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            // A counted step's own bar stands in for the spinner.
            val counting = remember(steps) { mutableStateOf(false) }
            SpinnerUnlessCounting(counting)
            BootstrapStepLine(
                steps = steps,
                modifier = Modifier.widthIn(max = STEP_LINE_MAX_WIDTH),
                onStepping = { counting.value = it },
            ) {
                // Read here, so a new report runs only the line it changes.
                val reported = status.value
                if (reported == null) {
                    Text(
                        text = resettingFrom(from),
                        style = ThemeText.body.style,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        textAlign = TextAlign.Center,
                    )
                } else {
                    StatusLines(reported)
                }
            }
        }
    }
}

/** The reset by where it loads the library [from]. */
@Composable
private fun resettingFrom(from: LibraryHome?): String =
    when (from) {
        LibraryHome.Cloud, null -> stringResource(R.string.loading_resetting_device)
        is LibraryHome.Computer -> stringResource(R.string.loading_resetting_from_computer, from.name)
    }

/**
 * The spinner, unless a counted step shows its own bar; it reads [counting] here, so only this runs when that
 * changes.
 */
@Composable
internal fun SpinnerUnlessCounting(
    counting: State<Boolean>,
    gap: Dp = ThemeSpace.related,
) {
    if (counting.value) return
    AndroidSpinner()
    Spacer(modifier = Modifier.height(gap))
}
