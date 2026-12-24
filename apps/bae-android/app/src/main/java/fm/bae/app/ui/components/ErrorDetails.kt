package fm.bae.app.ui.components

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.DisplayError
import fm.bae.app.ui.work.countsLayout

/**
 * What a notice's Details button opens: a [title], an optional [message], the
 * [causes] one a line, and [copyText], the whole diagnostic to copy.
 */
data class ErrorDetails(
    val title: String,
    val message: String?,
    val causes: String,
    val copyText: String,
) {
    companion object {
        /**
         * A notice showing the error's own line: that line is the title and the diagnostic the
         * causes; none without a diagnostic.
         */
        fun of(error: DisplayError): ErrorDetails? {
            val detail = error.detail ?: return null
            return ErrorDetails(error.line, null, error.detailExcerpt.orEmpty(), detail)
        }

        /**
         * A notice titled in the app's own words, with [advice] as the message: the error's line leads the causes
         * and the copy, unless the advice is that line. None without the line and without a diagnostic.
         */
        fun titled(
            title: String,
            advice: String?,
            error: DisplayError,
        ): ErrorDetails? {
            val line = error.line.takeIf { it != advice }
            if (line == null && error.detail == null) return null
            return ErrorDetails(
                title = title,
                message = advice,
                causes = listOfNotNull(line, error.detailExcerpt).joinToString("\n"),
                copyText = listOfNotNull(line, error.detail).joinToString("\n"),
            )
        }
    }
}

/** [details] in a dialog: the title, the message, the causes panel with its copy button, and the system's OK. */
@Composable
fun ErrorDetailsDialog(
    details: ErrorDetails,
    onDismiss: () -> Unit,
) {
    AndroidDialog(
        onDismissRequest = onDismiss,
        title = details.title,
        message = details.message,
        content = { AndroidErrorDetails(text = details.causes, copyText = details.copyText) },
        action = DialogAction(stringResource(android.R.string.ok), onDismiss),
        modifier = Modifier.countsLayout("ErrorDetailsDialog"),
    )
}
