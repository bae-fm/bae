package fm.bae.app.ui.settings

import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.BaeLogger
import fm.bae.app.DisplayError
import fm.bae.app.LocalBugReports
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.data.LibraryWithoutStorage
import fm.bae.app.localizedLine
import fm.bae.app.performBridgeAction
import fm.bae.app.session.OpenLibrary
import fm.bae.app.title
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidTextField
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.StatusTone
import fm.bae.app.ui.components.focusOnShow
import fm.bae.app.ui.components.retryAction
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.launch
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryState

private val logger = BaeLogger("bae.SettingsLibrarySection")

/** A failed read where its rows would be, with Retry when it can help. */
@Composable
fun ReadFailure(
    error: DisplayError,
    onRetry: () -> Unit,
    modifier: Modifier = Modifier,
    look: NoticeLook = NoticeLook.FILLED,
) {
    AndroidNotice(
        error,
        look = look,
        action = error.retryAction(onClick = onRetry),
        modifier = modifier.countsLayout("ReadFailure"),
    )
}

@Composable
internal fun RenameLibraryDialog(
    session: OpenLibrary,
    current: String,
    onDismiss: () -> Unit,
) {
    val scope = rememberScreenScope()
    var draft by remember { mutableStateOf(current) }
    var error by remember { mutableStateOf<DisplayError?>(null) }
    var saving by remember { mutableStateOf(false) }
    RenameLibraryDialogContent(
        draft = { draft },
        error = error,
        saving = { saving },
        onDraftChange = { draft = it },
        onSave = {
            saving = true
            error = null
            scope.launch {
                var renamed = false
                performBridgeAction(
                    logger = logger,
                    operation = "rename the library",
                    errors = session.errors,
                    showError = { error = it },
                ) {
                    session.appHandle.settingsArea.renameLibrary(draft.trim())
                    renamed = true
                }
                saving = false
                if (renamed) onDismiss()
            }
        },
        onDismiss = onDismiss,
        modifier = Modifier.countsLayout("RenameLibraryDialog"),
    )
}

@Composable
internal fun RenameLibraryDialogContent(
    draft: () -> String,
    error: DisplayError?,
    saving: () -> Boolean,
    onDraftChange: (String) -> Unit,
    onSave: () -> Unit,
    modifier: Modifier = Modifier,
    onDismiss: () -> Unit,
) {
    AndroidDialog(
        onDismissRequest = onDismiss,
        parts =
            renameLibraryParts(
                draft = draft,
                error = error,
                saving = saving,
                onDraftChange = onDraftChange,
                onSave = onSave,
                onDismiss = onDismiss,
            ),
        modifier = modifier.countsLayout("RenameLibraryDialogContent"),
    )
}

@Composable
fun renameLibraryParts(
    draft: () -> String,
    error: DisplayError?,
    saving: () -> Boolean,
    onDraftChange: (String) -> Unit,
    onSave: () -> Unit,
    onDismiss: () -> Unit,
): DialogParts =
    DialogParts(
        title = stringResource(R.string.settings_rename_library_title),
        content = {
            Column {
                AndroidTextField(
                    value = draft(),
                    onValueChange = onDraftChange,
                    label = stringResource(R.string.settings_library_new_name),
                    helper = stringResource(R.string.name_shown_to_everyone),
                    modifier = Modifier.focusOnShow(),
                )
                error?.let { AndroidNotice(it, look = NoticeLook.QUIET) }
            }
        },
        action =
            DialogAction(
                stringResource(R.string.settings_rename_library),
                onSave,
                enabled = { draft().isNotBlank() && !saving() },
            ),
        dismiss = DialogAction(stringResource(R.string.cancel), onDismiss),
    )

/**
 * The line under a library's name: its provider and account, or why it doesn't
 * open: its settings can't be read, a reset or restore of this device's copy
 * stopped partway, or removing it from this device stopped partway. A library
 * with no storage, which a phone never has, is a reported bug, said in place.
 */
@Composable
fun libraryDetail(library: BridgeLibrary): LibraryDetail {
    val context = LocalContext.current
    return when (val state = library.state) {
        is BridgeLibraryState.Openable -> {
            val storage = state.storage
            if (storage == null) {
                val bugs = LocalBugReports.current
                LaunchedEffect(state) { bugs.reportShownInPlace("show a library's storage", LibraryWithoutStorage()) }
                LibraryDetail(context.coreString("core.error.category.internal"), StatusTone.DANGER)
            } else {
                LibraryDetail(storageLocationLabel(storage), tone = null)
            }
        }

        is BridgeLibraryState.Unreadable -> {
            val line =
                checkNotNull(context.localizedLine(state.error)) {
                    "unreadable settings are a diagnostic, never a cancellation"
                }
            LibraryDetail(line, StatusTone.DANGER)
        }

        is BridgeLibraryState.NameUnreadable -> {
            LibraryDetail(library.id, tone = null)
        }

        is BridgeLibraryState.ReplacementUnfinished -> {
            LibraryDetail(
                context.coreString(state.lineKey),
                StatusTone.DANGER,
            )
        }

        is BridgeLibraryState.DeletionUnfinished -> {
            LibraryDetail(
                context.coreString(state.lineKey),
                StatusTone.DANGER,
            )
        }
    }
}

/** The line a library row shows under its name, and the tone it is in. */
data class LibraryDetail(
    val text: String,
    val tone: StatusTone?,
)
