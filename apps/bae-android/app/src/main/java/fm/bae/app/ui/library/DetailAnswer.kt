package fm.bae.app.ui.library

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.data.LiveQueryState
import fm.bae.app.displayError
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidContentUnavailable
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.retryAction

/**
 * A page as its read answers: the centred notice when the read failed, nothing until it answers, the centred
 * [notFound] line once no such item exists, else its [content].
 */
@Composable
internal fun <Detail : Any> DetailAnswer(
    query: State<LiveQueryState<Detail?>>,
    @StringRes loadFailed: Int,
    @StringRes notFound: Int,
    onRetry: () -> Unit,
    content: @Composable (Detail) -> Unit,
) {
    // Reads the answer here, so that a screen that only shows it runs no more than once.
    DetailAnswer(query.value, loadFailed, notFound, onRetry, content)
}

/** [DetailAnswer] of an answer already read. */
@Composable
internal fun <Detail : Any> DetailAnswer(
    query: LiveQueryState<Detail?>,
    @StringRes loadFailed: Int,
    @StringRes notFound: Int,
    onRetry: () -> Unit,
    content: @Composable (Detail) -> Unit,
) {
    when (query) {
        is LiveQueryState.Failed -> {
            val shown = LocalContext.current.displayError(query.error)
            AndroidNotice(
                title = stringResource(loadFailed),
                advice = null,
                error = shown,
                look = NoticeLook.CENTERED,
                action = shown.retryAction(onClick = onRetry),
            )
        }

        // The detail is a local read; nothing shows until it lands.
        LiveQueryState.Waiting -> {}

        is LiveQueryState.Answered -> {
            val detail = query.value
            if (detail == null) {
                Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                    AndroidContentUnavailable(
                        message = stringResource(notFound),
                        modifier = Modifier.padding(ThemeSpace.page),
                    )
                }
            } else {
                content(detail)
            }
        }
    }
}
