package fm.bae.app.activity

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import fm.bae.app.FailedStep
import fm.bae.app.ScreenFailure
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.ScreenFailureNotice
import fm.bae.app.ui.components.retryAction
import fm.bae.app.ui.work.countsLayout

/**
 * What stopped the app getting further: bae could not start or open its secure storage, could not list this device's
 * libraries, or a library did not open. A listing or an open offers Retry, which [onRetry] runs for the step, when
 * making the same call again can get past the failure.
 */
@Composable
internal fun FailedScreen(
    failure: ScreenFailure,
    modifier: Modifier = Modifier,
    onRetry: (FailedStep) -> Unit,
) {
    val retry =
        when (failure.step) {
            FailedStep.LibraryList, is FailedStep.LibraryOpen -> {
                failure.error.retryAction { onRetry(failure.step) }
            }

            FailedStep.Startup, FailedStep.SecureStorage, FailedStep.DeviceReset, FailedStep.Removal -> {
                null
            }
        }
    Box(
        modifier = modifier.fillMaxSize().padding(ThemeSpace.page).countsLayout("FailedScreen"),
        contentAlignment = Alignment.Center,
    ) {
        ScreenFailureNotice(failure, action = retry, look = NoticeLook.CENTERED)
    }
}
