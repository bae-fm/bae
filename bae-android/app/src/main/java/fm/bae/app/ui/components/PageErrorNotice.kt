package fm.bae.app.ui.components

import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import fm.bae.app.data.PageError
import fm.bae.app.ui.appearance.ThemeSpace

/** The quiet notice a list draws where its rows would be when a read of them failed, with Retry when it helps. */
@Composable
internal fun PageErrorNotice(failure: PageError) {
    AndroidNotice(
        error = failure.error,
        modifier = Modifier.padding(horizontal = ThemeSpace.edge),
        action = failure.error.retryAction(onClick = failure.onRetry),
        look = NoticeLook.QUIET,
    )
}
