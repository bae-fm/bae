package fm.bae.app.ui.welcome

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.factSeparator
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidCard
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.AndroidMenuEntry
import fm.bae.app.ui.components.AndroidMoreMenu
import fm.bae.app.ui.components.AndroidNote
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidRow
import fm.bae.app.ui.components.AndroidSection
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.settings.cloudProviderLabel
import fm.bae.app.ui.settings.storageLocationLabel
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge.BridgeCodeS3Key
import uniffi.bae_bridge.BridgeSavedRestoreCode
import uniffi.bae_bridge.BridgeSavedRestoreCodeInfo
import uniffi.bae_bridge.BridgeUnreadableSavedCode
import uniffi.bae_bridge.NoHandle
import uniffi.bae_bridge_shared.BridgeCloudProvider
import uniffi.bae_bridge_shared.BridgeDropboxAccess
import uniffi.bae_bridge_shared.BridgeDropboxLocation
import uniffi.bae_bridge_shared.BridgeOAuthAccess
import uniffi.bae_bridge_shared.BridgeStorageLocation

/** The widest the saved-code list grows, on a tablet or a phone held sideways. */
private val savedCodesWidth = 400.dp

/** What the saved-code list asks of the screen showing it. */
internal data class SavedCodesCallbacks(
    val onOpen: (SavedRestoreCode) -> Unit,
    val onDelete: (SavedRestoreEntry) -> Unit,
)

/**
 * The welcome's list of restore codes saved on this phone, read from coven
 * each time the welcome shows. Tapping a library restores it; a row's ⋮ menu
 * holds Delete…, which asks first, then removes the code from this phone only.
 * Nothing shows while the list loads or when nothing is saved.
 */
@Composable
internal fun SavedCodesSection(
    codes: SavedRestoreCodes,
    onOpen: (SavedRestoreCode) -> Unit,
) {
    LaunchedEffect(codes) { codes.load() }
    ReadSavedCodes(codes, onOpen, modifier = Modifier.countsLayout("SavedCodesSection"))
    PendingDeleteHost(codes)
}

/**
 * The saved codes, from the first read of them on: it reads the list here, so the section above runs no more when it
 * or a delete changes, and shows nothing until there is a list or a code to list, so the content's first run has
 * something to show.
 */
@Composable
private fun ReadSavedCodes(
    codes: SavedRestoreCodes,
    onOpen: (SavedRestoreCode) -> Unit,
    modifier: Modifier,
) {
    val list = codes.list
    if (list.showsNothing()) return
    SavedCodesContent(
        list = list,
        deletingLibraryId = codes.deletingLibraryId,
        deleteError = codes.deleteError,
        callbacks = SavedCodesCallbacks(onOpen = onOpen, onDelete = codes::askToDelete),
        modifier = modifier.countsLayout("ReadSavedCodes"),
    )
}

/** The delete's confirmation; it reads [SavedRestoreCodes.pendingDelete] here, so only this runs when it changes. */
@Composable
private fun PendingDeleteHost(codes: SavedRestoreCodes) {
    codes.pendingDelete?.let { pending ->
        AndroidWelcomeSavedCode(
            entry = pending,
            onConfirm = { codes.delete(pending) },
            onDismiss = codes::dismissDelete,
        )
    }
}

/**
 * The saved codes under their heading, with a failed delete above them and a
 * note under; or why they couldn't be read. While a delete runs no row can be
 * tapped or opened.
 */
@Composable
internal fun SavedCodesContent(
    list: SavedCodesList,
    deletingLibraryId: String?,
    deleteError: DisplayError?,
    callbacks: SavedCodesCallbacks,
    modifier: Modifier = Modifier,
) {
    // The heading's own top padding counts on a gap above it.
    val column =
        modifier
            .widthIn(max = savedCodesWidth)
            .fillMaxWidth()
            .padding(top = ThemeSpace.related)
            .countsLayout("SavedCodesContent")
    when (list) {
        SavedCodesList.Loading -> {}

        is SavedCodesList.Failed -> {
            Column(modifier = column, verticalArrangement = Arrangement.spacedBy(ThemeSpace.inline)) {
                Text(text = stringResource(R.string.onboarding_saved_codes_failed), style = ThemeText.heading.style)
                AndroidNotice(list.error)
            }
        }

        is SavedCodesList.Loaded -> {
            Column(modifier = column, verticalArrangement = Arrangement.spacedBy(ThemeSpace.related)) {
                AndroidSection(stringResource(R.string.onboarding_saved_codes_title))
                deleteError?.let { error ->
                    Text(
                        text = stringResource(R.string.onboarding_saved_code_delete_failed),
                        style = ThemeText.heading.style,
                    )
                    AndroidNotice(error)
                }
                AndroidCard {
                    list.entries.forEach { entry ->
                        SavedCodeRow(
                            entry = entry,
                            enabled = deletingLibraryId == null,
                            callbacks = callbacks,
                        )
                    }
                }
                AndroidNote(stringResource(R.string.onboarding_saved_codes_explanation))
            }
        }
    }
}

/**
 * One saved entry. A readable code shows the library's saved name over where
 * it is stored, which tells apart two libraries with one name, and the row
 * restores it; one bae can't read says why, with its library id, and only
 * deletes. Both end in a ⋮ menu of Delete…, disabled while any delete runs: a
 * local keystore call that ends at once.
 */
@Composable
private fun SavedCodeRow(
    entry: SavedRestoreEntry,
    enabled: Boolean,
    callbacks: SavedCodesCallbacks,
) {
    val separator = LocalContext.current.factSeparator()
    val title: String
    val subtitle: String
    var onClick: (() -> Unit)? = null
    when (entry) {
        is SavedRestoreEntry.Readable -> {
            title = entry.saved.info.name
            // A code that doesn't name the computer that keeps its library says
            // that a computer keeps it.
            subtitle = entry.saved.info.location
                ?.let { storageLocationLabel(it) }
                ?: cloudProviderLabel(BridgeCloudProvider.OWN_COMPUTER)
            if (enabled) onClick = { callbacks.onOpen(entry.saved) }
        }

        is SavedRestoreEntry.Unreadable -> {
            title = stringResource(R.string.onboarding_saved_code_unusable)
            subtitle = "${stringResource(entry.reason.labelRes())}$separator${entry.libraryId}"
        }
    }
    AndroidRow(
        modifier = Modifier.countsLayout("SavedCodeRow"),
        title = title,
        subtitle = subtitle,
        onClick = onClick,
        onClickLabel = stringResource(R.string.onboarding_restore_action),
    ) {
        AndroidMoreMenu(enabled = enabled) { close ->
            AndroidMenuEntry(
                text = { Text(stringResource(R.string.onboarding_saved_code_delete_menu)) },
                onClick = {
                    close()
                    callbacks.onDelete(entry)
                },
            )
        }
    }
}

/**
 * Asks before deleting [entry]'s code, saying it goes from this phone only
 * and that the library and its storage stay.
 */
@Composable
private fun AndroidWelcomeSavedCode(
    entry: SavedRestoreEntry,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
) {
    AndroidDialog(
        onDismissRequest = onDismiss,
        parts = deleteSavedCodeParts(entry, onConfirm, onDismiss),
        modifier = Modifier.countsLayout("AndroidWelcomeSavedCode"),
    )
}

/** The confirmation's words and its buttons, Cancel and the destructive Delete, apart from the window they show in. */
@Composable
fun deleteSavedCodeParts(
    entry: SavedRestoreEntry,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
): DialogParts =
    DialogParts(
        title = stringResource(R.string.onboarding_saved_code_delete_title),
        message = deleteSavedCodeMessage(entry),
        action = DialogAction(stringResource(R.string.onboarding_saved_code_delete), onConfirm, destructive = true),
        dismiss = DialogAction(stringResource(R.string.cancel), onDismiss),
    )

/** The confirmation's message: it names the library a readable code is for. */
@Composable
private fun deleteSavedCodeMessage(entry: SavedRestoreEntry): String =
    when (entry) {
        is SavedRestoreEntry.Readable -> {
            val info = entry.saved.info
            stringResource(info.deleteBodyRes(), info.name)
        }

        is SavedRestoreEntry.Unreadable -> {
            stringResource(R.string.onboarding_saved_code_delete_body_unusable)
        }
    }

/**
 * What deleting a readable code leaves alone: the cloud, or the computer that keeps the library, which a code can
 * leave unnamed.
 */
@StringRes
private fun BridgeSavedRestoreCodeInfo.deleteBodyRes(): Int =
    when (location) {
        is BridgeStorageLocation.OwnComputer, null -> {
            R.string.onboarding_saved_code_delete_body_on_computer
        }

        is BridgeStorageLocation.S3, is BridgeStorageLocation.Dropbox, is BridgeStorageLocation.OneDrive,
        is BridgeStorageLocation.CloudKit,
        -> {
            R.string.onboarding_saved_code_delete_body
        }
    }

/** Why a saved code can't be used, as its row says it. */
@StringRes
private fun BridgeUnreadableSavedCode.labelRes(): Int =
    when (this) {
        BridgeUnreadableSavedCode.FORMAT -> R.string.onboarding_saved_code_reason_format
        BridgeUnreadableSavedCode.OTHER_LIBRARY -> R.string.onboarding_saved_code_reason_other_library
        BridgeUnreadableSavedCode.AMBIGUOUS -> R.string.onboarding_saved_code_reason_ambiguous
    }

/** The entries the saved-codes boards draw: a Dropbox library's code, and one saved for another library. */
val sceneSavedEntries =
    listOf(
        SavedRestoreEntry.Readable(
            SavedRestoreCode(
                BridgeSavedRestoreCode(NoHandle),
                BridgeSavedRestoreCodeInfo(
                    name = "Garden",
                    libraryId = "saved-garden",
                    location =
                        BridgeStorageLocation.Dropbox(
                            location = BridgeDropboxLocation.AppFolder,
                            accountLabel = "ana@example.com",
                            folderLabel = null,
                        ),
                    oauthAccess = BridgeOAuthAccess.Dropbox(BridgeDropboxAccess.APP_FOLDER),
                    s3Key = BridgeCodeS3Key.UNUSED,
                ),
            ),
        ),
        SavedRestoreEntry.Unreadable("7f3c9a1e", BridgeUnreadableSavedCode.OTHER_LIBRARY),
    )

/**
 * The welcome on a phone that holds libraries and has restore codes saved for
 * others, for the `welcome-libraries-saved-codes` screenshot scene.
 */
@Composable
fun WelcomeSavedCodesScene() {
    AndroidWelcomeHome(
        libraries = WelcomeLibrariesView(listed = { true }) { onAdd -> WelcomeLibrariesSceneContent(onAdd) },
        savedCodes = {
            SavedCodesContent(
                list = SavedCodesList.Loaded(sceneSavedEntries, hasEntries = true),
                deletingLibraryId = null,
                deleteError = null,
                callbacks = SavedCodesCallbacks(onOpen = {}, onDelete = {}),
            )
        },
        modifier = Modifier.countsLayout("WelcomeSavedCodesScene"),
    )
}
