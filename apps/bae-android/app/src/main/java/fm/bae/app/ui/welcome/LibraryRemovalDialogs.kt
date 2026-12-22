package fm.bae.app.ui.welcome

import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import fm.bae.app.ui.components.AndroidWelcomeRemove

/** The details sheet, the removal's confirmation and its failure, each while [removals] has one to show. */
@Composable
fun LibraryRemovalDialogs(removals: LibraryRemovals) {
    FailedRemovalHost(removals)
    DetailsSheetHost(removals)
    PendingRemovalHost(removals)
}

/** The failure's dialog; it reads [LibraryRemovals.failed] here, so only this runs when it changes. */
@Composable
private fun FailedRemovalHost(removals: LibraryRemovals) {
    removals.failed?.let { failure ->
        RemovalFailedDialog(
            library = failure.library,
            error = failure.error,
            onRetry = { removals.retry(failure) },
            onCancel = removals::dismissFailure,
        )
    }
}

/**
 * The details sheet. It follows which library shows, and the sheet reads how the library stands where it draws that,
 * so the answer to the read runs only the rows.
 */
@Composable
private fun DetailsSheetHost(removals: LibraryRemovals) {
    val library by remember(removals) { derivedStateOf { removals.details?.library } }
    library?.let { shown ->
        AndroidWelcomeLibraryDetails(
            library = shown,
            standing = {
                checkNotNull(
                    removals.details,
                ) { "The details sheet shows only while a library has details" }.standing
            },
            onDismiss = removals::closeDetails,
        )
    }
}

/** The removal's confirmation; it reads [LibraryRemovals.pending] here, so only this runs when it changes. */
@Composable
private fun PendingRemovalHost(removals: LibraryRemovals) {
    removals.pending?.let { pending ->
        AndroidWelcomeRemove(
            library = pending.library,
            loss = pending.loss,
            onConfirm = { removals.remove(pending) },
            onDismiss = removals::dismiss,
        )
    }
}
