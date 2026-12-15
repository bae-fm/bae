package fm.bae.app.ui.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.BaeLogger
import fm.bae.app.DisplayError
import fm.bae.app.ErrorDisplays
import fm.bae.app.R
import fm.bae.app.performBridgeAction
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidTextField
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.focusOnShow
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.launch

private val logger = BaeLogger("bae.RenameDialog")

/** What a rename dialog says and how it lays out, for the thing it renames. */
enum class RenameTarget(
    val operation: String,
    val titleRes: Int,
    val fieldLabelRes: Int,
    val saveRes: Int,
    /** The notice's title when a save fails; null shows the error's own line. */
    val failureTitleRes: Int?,
    /** Whether the field and the notice have the standard gap between them. */
    val spaced: Boolean,
) {
    LIBRARY(
        operation = "rename the library",
        titleRes = R.string.settings_rename_library_title,
        fieldLabelRes = R.string.settings_library_new_name,
        saveRes = R.string.settings_rename_library,
        failureTitleRes = null,
        spaced = false,
    ),
    PROFILE(
        operation = "rename the profile",
        titleRes = R.string.onboarding_person_name,
        fieldLabelRes = R.string.invite_name,
        saveRes = R.string.save,
        failureTitleRes = R.string.name_save_failed,
        spaced = true,
    ),
}

/**
 * Renames a library or a profile, which everyone in the library sees: [rename] gets the trimmed draft, and a
 * failure stays in the dialog.
 */
@Composable
internal fun RenameDialog(
    target: RenameTarget,
    current: String,
    errors: ErrorDisplays,
    rename: suspend (String) -> Unit,
    onDismiss: () -> Unit,
) {
    val scope = rememberScreenScope()
    var draft by remember { mutableStateOf(current) }
    var error by remember { mutableStateOf<DisplayError?>(null) }
    var saving by remember { mutableStateOf(false) }
    RenameDialogContent(
        target = target,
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
                    operation = target.operation,
                    errors = errors,
                    showError = { error = it },
                ) {
                    rename(draft.trim())
                    renamed = true
                }
                saving = false
                if (renamed) onDismiss()
            }
        },
        onDismiss = onDismiss,
        modifier = Modifier.countsLayout("RenameDialog"),
    )
}

@Composable
internal fun RenameDialogContent(
    target: RenameTarget,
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
        parts = renameParts(target, draft, error, saving, onDraftChange, onSave, onDismiss),
        modifier = modifier.countsLayout("RenameDialogContent"),
    )
}

@Composable
fun renameParts(
    target: RenameTarget,
    draft: () -> String,
    error: DisplayError?,
    saving: () -> Boolean,
    onDraftChange: (String) -> Unit,
    onSave: () -> Unit,
    onDismiss: () -> Unit,
): DialogParts {
    val failureTitle = target.failureTitleRes?.let { stringResource(it) }
    return DialogParts(
        title = stringResource(target.titleRes),
        content = {
            Column(
                verticalArrangement = if (target.spaced) Arrangement.spacedBy(ThemeSpace.edge) else Arrangement.Top,
            ) {
                AndroidTextField(
                    value = draft(),
                    onValueChange = onDraftChange,
                    label = stringResource(target.fieldLabelRes),
                    helper = stringResource(R.string.name_shown_to_everyone),
                    modifier = Modifier.focusOnShow(),
                )
                error?.let {
                    if (failureTitle == null) {
                        AndroidNotice(it, look = NoticeLook.QUIET)
                    } else {
                        AndroidNotice(title = failureTitle, advice = null, error = it, look = NoticeLook.QUIET)
                    }
                }
            }
        },
        action = DialogAction(stringResource(target.saveRes), onSave, enabled = { draft().isNotBlank() && !saving() }),
        dismiss = DialogAction(stringResource(R.string.cancel), onDismiss),
    )
}
