package fm.bae.app.ui.welcome

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidRow
import fm.bae.app.ui.components.AndroidS3KeyFields
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.WIDE_DIALOG_WIDTH
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge.BridgeS3Credentials
import uniffi.bae_bridge_shared.BridgeCloudProvider

/**
 * What a restore says on its form and while it runs: a code entered on a new
 * device adds this device to the person's own library; a code saved on this
 * phone, and a restore over this device's copy, restore the library.
 */
class RestoreText(
    @StringRes val title: Int,
    @StringRes val action: Int,
    /** The heading while it runs; null when the step line above the bar says it. */
    @StringRes val running: Int?,
) {
    companion object {
        val ADD =
            RestoreText(
                title = R.string.onboarding_add_device,
                action = R.string.onboarding_add_action,
                running = null,
            )

        val RESTORE =
            RestoreText(
                title = R.string.onboarding_restore_title,
                action = R.string.onboarding_restore_action,
                running = R.string.onboarding_restoring_title,
            )

        /** What a code entered for [entry] says. */
        fun of(entry: CodeEntry): RestoreText =
            when (entry) {
                CodeEntry.NewDevice -> ADD
                is RestoreOver -> RESTORE
            }
    }
}

/**
 * The person's own restore code, read, that needs nothing typed in: the
 * account providers sign in as the restore runs, and an S3 code holds its key.
 * An S3 code without one asks in [AndroidWelcomeAddCodeS3Key].
 */
@Composable
fun RestoreForm(
    step: OnboardingStep.OwnCode,
    error: DisplayError?,
    onRestore: (BridgeS3Credentials?) -> Unit,
    modifier: Modifier = Modifier,
    onBack: () -> Unit,
) {
    val text = RestoreText.of(step.entry)
    OnboardingForm(
        title = stringResource(text.title),
        error = error,
        onBack = onBack,
        modifier = modifier.countsLayout("RestoreForm"),
    ) {
        if (step.metadata.provider == BridgeCloudProvider.S3 && step.metadata.carriesS3Key) {
            Text(
                text = stringResource(R.string.onboarding_s3_key_scanned),
                style = ThemeText.detail.style,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        RestoreAction(needsKey = false, action = text.action, onRestore = onRestore)
    }
}

/** The access key the person has typed so far into the S3 key dialog. */
class S3KeyInput(
    accessKeyId: String = "",
    secretAccessKey: String = "",
) {
    var accessKeyId by mutableStateOf(accessKeyId)
    var secretAccessKey by mutableStateOf(secretAccessKey)
}

/**
 * The S3 access key a restore code lacks, asked for in a dialog over the code
 * screen: Add restores with it, Cancel returns to the code screen. A failed
 * restore returns here, so the dialog shows the error.
 */
@Composable
fun AndroidWelcomeAddCodeS3Key(
    text: RestoreText,
    keys: S3KeyInput,
    error: DisplayError?,
    onRestore: (BridgeS3Credentials) -> Unit,
    onBack: () -> Unit,
) {
    AndroidDialog(
        onDismissRequest = onBack,
        parts = s3KeyDialogParts(text, keys, error, onRestore, onBack),
        modifier = Modifier.countsLayout("AndroidWelcomeAddCodeS3Key"),
    )
}

/** The parts of [AndroidWelcomeAddCodeS3Key]: the two key fields over [error], with Cancel and the code's action. */
@Composable
fun s3KeyDialogParts(
    text: RestoreText,
    keys: S3KeyInput,
    error: DisplayError?,
    onRestore: (BridgeS3Credentials) -> Unit,
    onBack: () -> Unit,
): DialogParts =
    DialogParts(
        width = WIDE_DIALOG_WIDTH,
        title = stringResource(R.string.s3_key_title),
        message = stringResource(R.string.onboarding_s3_key_prompt),
        content = {
            Column(verticalArrangement = Arrangement.spacedBy(ThemeSpace.group)) {
                AndroidS3KeyFields(
                    accessKeyId = keys.accessKeyId,
                    secretAccessKey = keys.secretAccessKey,
                    onAccessKeyIdChange = { keys.accessKeyId = it.trim() },
                    onSecretAccessKeyChange = { keys.secretAccessKey = it.trim() },
                    focusesNext = true,
                )
                error?.let { AndroidNotice(it, look = NoticeLook.QUIET) }
            }
        },
        action =
            DialogAction(
                stringResource(text.action),
                { onRestore(BridgeS3Credentials(keys.accessKeyId, keys.secretAccessKey)) },
                enabled = { keys.accessKeyId.isNotEmpty() && keys.secretAccessKey.isNotEmpty() },
            ),
        dismiss = DialogAction(stringResource(R.string.cancel), onBack),
    )

/**
 * A restore code saved on this phone, picked from the welcome's list: the
 * library's saved name, with the S3 key fields when no
 * key is saved beside the code. A failed restore returns here, to try again.
 */
@Composable
fun SavedRestoreForm(
    step: OnboardingStep.RestoreSaved,
    error: DisplayError?,
    onRestore: (BridgeS3Credentials?) -> Unit,
    modifier: Modifier = Modifier,
    onBack: () -> Unit,
) {
    val info = step.saved.info
    val text = RestoreText.RESTORE
    OnboardingForm(
        title = stringResource(text.title),
        error = error,
        onBack = onBack,
        modifier = modifier.countsLayout("SavedRestoreForm"),
    ) {
        AndroidRow(title = stringResource(R.string.onboarding_saved_library), value = info.name)
        RestoreAction(needsKey = step.saved.needsS3Key, action = text.action, onRestore = onRestore)
    }
}

/**
 * A restore form's action, under the S3 access key fields when the restore
 * needs the key typed in.
 */
@Composable
private fun RestoreAction(
    needsKey: Boolean,
    @StringRes action: Int,
    onRestore: (BridgeS3Credentials?) -> Unit,
) {
    var accessKeyId by remember { mutableStateOf("") }
    var secretAccessKey by remember { mutableStateOf("") }
    if (needsKey) {
        Text(
            text = stringResource(R.string.onboarding_s3_key_prompt),
            style = ThemeText.detail.style,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        AndroidS3KeyFields(
            accessKeyId = accessKeyId,
            secretAccessKey = secretAccessKey,
            onAccessKeyIdChange = { accessKeyId = it.trim() },
            onSecretAccessKeyChange = { secretAccessKey = it.trim() },
        )
    }
    AndroidButton(
        onClick = {
            onRestore(if (needsKey) BridgeS3Credentials(accessKeyId, secretAccessKey) else null)
        },
        enabled = !needsKey || (accessKeyId.isNotEmpty() && secretAccessKey.isNotEmpty()),
        modifier = Modifier.width(actionWidth),
    ) {
        Text(stringResource(action))
    }
}

@Composable
private fun OnboardingForm(
    title: String,
    error: DisplayError?,
    onBack: () -> Unit,
    modifier: Modifier = Modifier,
    content: @Composable ColumnScope.() -> Unit,
) {
    Column(
        modifier =
            modifier
                .fillMaxSize()
                .imePadding()
                .padding(ThemeSpace.page)
                .verticalScroll(rememberScrollState())
                .countsLayout("OnboardingForm"),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.group),
    ) {
        Text(text = title, style = ThemeText.title.style, textAlign = TextAlign.Center)
        content()
        error?.let { AndroidNotice(it) }
        AndroidButton(kind = ButtonKind.TEXT, onClick = onBack) { Text(stringResource(R.string.back)) }
    }
}
