package fm.bae.app.ui.components

import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import fm.bae.app.data.PageError
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.work.countsLayout

/** The quiet notice a list draws where its rows would be when a read of them failed, with Retry when it helps. */
@Composable
internal fun PageErrorNotice(
    failure: PageError,
    modifier: Modifier = Modifier,
) {
    AndroidNotice(
        error = failure.error,
        modifier = modifier.padding(horizontal = ThemeSpace.edge).countsLayout("PageErrorNotice"),
        action = failure.error.retryAction(onClick = failure.onRetry),
        look = NoticeLook.QUIET,
    )
}
