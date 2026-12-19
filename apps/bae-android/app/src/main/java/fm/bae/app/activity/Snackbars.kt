package fm.bae.app.activity

import android.content.Context
import androidx.compose.material3.SnackbarDuration
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.SnackbarResult
import fm.bae.app.coreString
import fm.bae.app.data.SessionMessage

/** A reported bug as a snackbar: "Something went wrong", which the person can only dismiss. */
suspend fun showBugSnackbar(
    host: SnackbarHostState,
    context: Context,
) {
    host.showSnackbar(
        message = context.coreString("core.error.category.internal"),
        withDismissAction = true,
        duration = SnackbarDuration.Long,
    )
}

/** [message] as a snackbar: its Retry runs the failed action again; otherwise it only dismisses. */
suspend fun showSessionMessageSnackbar(
    host: SnackbarHostState,
    message: SessionMessage,
    retryLabel: String,
) {
    val result =
        host.showSnackbar(
            message = message.error.line,
            actionLabel = message.retry?.let { retryLabel },
            withDismissAction = true,
            duration = SnackbarDuration.Long,
        )
    if (result == SnackbarResult.ActionPerformed) {
        message.retry?.invoke()
    }
}
