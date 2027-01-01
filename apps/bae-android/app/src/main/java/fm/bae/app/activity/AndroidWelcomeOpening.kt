package fm.bae.app.activity

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.session.AppScreen
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidProgress
import fm.bae.app.ui.components.AndroidSpinner
import fm.bae.app.ui.components.STEP_LINE_MAX_WIDTH
import fm.bae.app.ui.welcome.ResettingScreen
import fm.bae.app.ui.work.countsLayout
import fm.bae.fastvalues.LatestSource
import uniffi.bae_bridge.BridgeClosingProgress
import uniffi.bae_bridge_shared.BridgeOpenProgress
import uniffi.bae_bridge_shared.BridgeSetupProgress
import uniffi.bae_bridge_shared.bridgeResetWords

/** The screen of a call in flight, showing how far it has come. */
@Composable
fun AndroidWelcomeOpening(
    screen: AppScreen.InProgress,
    modifier: Modifier = Modifier,
) {
    when (screen) {
        is AppScreen.Loading -> {
            LoadingScreen(
                steps = null,
                title = screen.work.title(),
                modifier = modifier.countsLayout("AndroidWelcomeOpening"),
            )
        }

        is AppScreen.Opening -> {
            LoadingScreen(
                steps = screen.steps,
                title = R.string.loading_opening_library,
                modifier = modifier.countsLayout("AndroidWelcomeOpening"),
            )
        }

        is AppScreen.Closing -> {
            ClosingScreen(
                steps = screen.steps,
                title = screen.work.title(),
                modifier = modifier.countsLayout("AndroidWelcomeOpening"),
            )
        }

        is AppScreen.FinishingRemovals -> {
            SetupStepScreen(
                steps = screen.steps,
                title = R.string.loading_removing_library,
                modifier = modifier.countsLayout("AndroidWelcomeOpening"),
            )
        }

        is AppScreen.Resetting -> {
            ResettingScreen(
                status = screen.status,
                steps = screen.steps,
                resetting = remember(screen.from) { bridgeResetWords(screen.from).running },
                modifier = modifier.countsLayout("AndroidWelcomeOpening"),
            )
        }
    }
}

/** The words that name what a loading screen waits on. */
@StringRes
private fun AppScreen.LoadingWork.title(): Int =
    when (this) {
        AppScreen.LoadingWork.FINDING_LIBRARIES -> R.string.loading_finding_libraries
        AppScreen.LoadingWork.OPENING -> R.string.loading_opening_library
        AppScreen.LoadingWork.CLOSING -> R.string.loading_closing_library
        AppScreen.LoadingWork.REMOVING -> R.string.loading_removing_library
    }

/**
 * What a loading screen waits on, named by [title] under a spinner, until a
 * library's open runs a step: then [steps]'s step over its bar, in its place.
 */
@Composable
private fun LoadingScreen(
    steps: LatestSource<BridgeOpenProgress>?,
    @StringRes title: Int,
    modifier: Modifier = Modifier,
) {
    Box(
        modifier = modifier.fillMaxSize().padding(ThemeSpace.page).countsLayout("LoadingScreen"),
        contentAlignment = Alignment.Center,
    ) {
        AndroidProgress(
            steps = steps,
            modifier = Modifier.widthIn(max = STEP_LINE_MAX_WIDTH),
        ) {
            AndroidSpinner(text = stringResource(title))
        }
    }
}

/**
 * The open library closing or being removed: the step it runs over a bar,
 * which fills to the share of the files deleted and moves without a count in
 * the other steps, drawn from each value of [steps], and, while it runs no
 * step, [title], what the screen waits on, under a spinner.
 */
@Composable
fun ClosingScreen(
    steps: LatestSource<BridgeClosingProgress>,
    @StringRes title: Int,
    modifier: Modifier = Modifier,
) {
    val context = LocalContext.current
    Box(
        modifier = modifier.fillMaxSize().padding(ThemeSpace.page).countsLayout("ClosingScreen"),
        contentAlignment = Alignment.Center,
    ) {
        AndroidProgress(
            steps = steps,
            stepKey = { it.key },
            title = { context.coreString(it) },
            fraction = { it.fraction },
            modifier = Modifier.widthIn(max = STEP_LINE_MAX_WIDTH),
        ) {
            AndroidSpinner(text = stringResource(title))
        }
    }
}

/**
 * A setup call running: the step it runs over a bar of how much of it is
 * done, counted where the step counts, drawn from each value of [steps],
 * and, while the call runs no step, [title], what the screen waits on, under
 * a spinner.
 */
@Composable
fun SetupStepScreen(
    steps: LatestSource<BridgeSetupProgress>,
    @StringRes title: Int,
    modifier: Modifier = Modifier,
) {
    val context = LocalContext.current
    Box(
        modifier = modifier.fillMaxSize().padding(ThemeSpace.page).countsLayout("SetupStepScreen"),
        contentAlignment = Alignment.Center,
    ) {
        AndroidProgress(
            steps = steps,
            stepKey = { it.key },
            title = { context.coreString(it) },
            fraction = { it.fraction },
            modifier = Modifier.widthIn(max = STEP_LINE_MAX_WIDTH),
        ) {
            AndroidSpinner(text = stringResource(title))
        }
    }
}
