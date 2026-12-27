package fm.bae.app.ui.library

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.displayError
import fm.bae.app.session.BaeApp
import fm.bae.app.session.LibraryListing
import fm.bae.app.title
import fm.bae.app.ui.SessionActions
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidCard
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.AndroidRow
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.settings.ReadFailure
import fm.bae.app.ui.settings.libraryDetail
import fm.bae.app.ui.welcome.LibraryRemovalDialogs
import fm.bae.app.ui.welcome.LibraryRemovals
import fm.bae.app.ui.welcome.LibraryRemovalsCore
import fm.bae.app.ui.welcome.LibraryRowEnd
import fm.bae.app.ui.welcome.RunningLibraryRow
import fm.bae.app.ui.welcome.RunningRemoval
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.flow.StateFlow
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeUnfinishedRemoval

/**
 * The Libraries screen, from the library screen's ⋮ menu: each library on
 * this device with its provider and account. A tap on another opens it in
 * place of the open one. Each row's ⋮ menu shows the library's details in a
 * sheet, and removes it, asking first, as the welcome's rows do; removing the
 * open library closes it, and the welcome asks.
 */
@Composable
fun AndroidLibraryLibraries(
    libraries: StateFlow<LibraryListing>,
    onBack: () -> Unit,
    backLabel: String,
    actions: SessionActions,
    modifier: Modifier = Modifier,
) {
    val listing by libraries.collectAsState()
    val context = LocalContext.current
    val scope = rememberScreenScope()
    var filesRemain by remember { mutableStateOf<BridgeUnfinishedRemoval?>(null) }
    val removals =
        remember {
            val app = context.applicationContext as BaeApp
            LibraryRemovals(
                scope,
                LibraryRemovalsCore.live(app.libraries, scope, app.bugs, app.coreWaits),
                errorDisplay = { context.displayError(it) },
                onRemoved = { actions.reloadLibraries() },
                onFilesRemain = { removal ->
                    filesRemain = removal
                    actions.reloadLibraries()
                },
            )
        }
    AndroidScreen(
        title = stringResource(R.string.libraries_title),
        onBack = onBack,
        backLabel = backLabel,
        modifier = modifier.fillMaxSize().countsLayout("AndroidLibraryLibraries"),
    ) {
        Column(modifier = Modifier.fillMaxSize().verticalScroll(rememberScrollState())) {
            LibrariesList(
                listing = listing,
                running = { removals.running },
                rows =
                    LibrariesRowActions(
                        onSwitch = actions.switchLibrary,
                        onDetails = removals::showDetails,
                        onRemove = { library ->
                            if (library.isActive) actions.leaveLibrary(library) else removals.askToRemove(library)
                        },
                    ),
                onReloadLibraries = actions.reloadLibraries,
            )
        }
    }
    LibraryRemovalDialogs(removals)
    filesRemain?.let { removal ->
        // A cancellation has nothing to show.
        context.displayError(removal.error)?.let { error ->
            FilesRemainDialog(
                error,
                canRetry = removal.canRetry,
                onRetry = {
                    filesRemain = null
                    removals.finishRemovals()
                },
                onDismiss = { filesRemain = null },
            )
        }
    }
}

/** What a row of the Libraries screen offers: opening it, its details, and removing it. */
class LibrariesRowActions(
    val onSwitch: (BridgeLibrary) -> Unit,
    val onDetails: (BridgeLibrary) -> Unit,
    val onRemove: (BridgeLibrary) -> Unit,
)

/**
 * The libraries under the top bar, or why they could not be listed, with
 * Retry when it can help; nothing until the first listing ends. While a
 * library is counted or removed, its row shows the step, and the other rows
 * stay, dimmed and disabled.
 */
@Composable
fun LibrariesList(
    listing: LibraryListing,
    running: () -> RunningRemoval?,
    rows: LibrariesRowActions,
    onReloadLibraries: () -> Unit,
) {
    val area = Modifier.fillMaxWidth().padding(ThemeSpace.edge)
    when (listing) {
        LibraryListing.Unlisted -> {
            Unit
        }

        is LibraryListing.Listed -> {
            AndroidCard(modifier = area.countsLayout("LibrariesList")) {
                listing.listing.libraries.forEach { library ->
                    LibraryRow(
                        library = library,
                        running = running,
                        rows = rows,
                    )
                }
            }
        }

        is LibraryListing.Failed -> {
            Column(modifier = area.countsLayout("LibrariesList")) {
                ReadFailure(
                    error =
                        DisplayError(
                            stringResource(R.string.settings_libraries_load_failed),
                            listing.error.detail,
                            listing.error.offersRetry,
                        ),
                    onRetry = onReloadLibraries,
                )
            }
        }
    }
}

/**
 * One library: its name over its provider and account, or why it doesn't
 * open, with its ⋮ menu. The open library offers nothing on a tap, and
 * neither does a library whose settings or name can't be read.
 */
@Composable
private fun LibraryRow(
    library: BridgeLibrary,
    running: () -> RunningRemoval?,
    rows: LibrariesRowActions,
) {
    val removal = running()
    val busy = removal != null
    val runningHere = removal?.takeIf { it.libraryId == library.id }
    if (runningHere != null) {
        RunningLibraryRow(library, runningHere, modifier = Modifier.countsLayout("LibraryRow"))
        return
    }
    val detail = libraryDetail(library)
    AndroidRow(
        title = library.title(),
        subtitle = detail.text,
        tone = detail.tone,
        enabled = !busy,
        onClick =
            if (!library.isActive && library.offersOpen) {
                { rows.onSwitch(library) }
            } else {
                null
            },
        modifier = Modifier.countsLayout("LibraryRow"),
    ) {
        LibraryRowEnd(library, busy, onDetails = rows.onDetails, onRemove = rows.onRemove)
    }
}

/**
 * A removal left the library's store but not this device's files for it:
 * why, with *Retry*, which finishes deleting them, and *Cancel*; *OK* alone
 * when core says retrying can't get past it ([canRetry]).
 */
@Composable
private fun FilesRemainDialog(
    error: DisplayError,
    canRetry: Boolean,
    onRetry: () -> Unit,
    onDismiss: () -> Unit,
) {
    val context = LocalContext.current
    val title = context.coreString("ui.load_error.removal.title")
    if (canRetry) {
        AndroidDialog(
            modifier = Modifier.countsLayout("FilesRemainDialog"),
            onDismissRequest = onDismiss,
            title = title,
            message = error.line,
            action = DialogAction(stringResource(R.string.retry), onRetry),
            dismiss = DialogAction(stringResource(R.string.cancel), onDismiss),
        )
    } else {
        AndroidDialog(
            modifier = Modifier.countsLayout("FilesRemainDialog"),
            onDismissRequest = onDismiss,
            title = title,
            message = error.line,
            action = DialogAction(stringResource(android.R.string.ok), onDismiss),
        )
    }
}
