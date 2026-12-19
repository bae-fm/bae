package fm.bae.app.ui.settings

import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.BaeLogger
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidCard
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidRow
import fm.bae.app.ui.components.AndroidSection
import fm.bae.app.ui.components.StatusTone
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_settings.BridgeMemberAccess
import uniffi.bae_bridge_shared.BridgeFolderLabel
import uniffi.bae_bridge_shared.BridgeStorageLocation

private val logger = BaeLogger("bae.SyncStorageRows")

/**
 * The library's storage: its provider, then for S3 the endpoint, region and bucket it names, and for Dropbox and
 * OneDrive the signed-in account and the folder coven recorded, then Open in browser, which opens the folder's page
 * at the provider. A row shows a name or isn't there. On S3 the card ends with the id of the access key the library
 * records for the person, [access], and Replace key, which calls [onReplaceKey]; under the card, the line that
 * [keyLine] reads after a key call, which [onDismissKeyLine] dismisses. The section reads the line itself, so a new
 * line redraws only the section.
 */
@Composable
fun StorageSection(
    location: BridgeStorageLocation,
    access: BridgeMemberAccess?,
    keyLine: () -> S3KeyReplacement.Line?,
    onReplaceKey: () -> Unit,
    onDismissKeyLine: () -> Unit,
) {
    Column(
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
        modifier = Modifier.countsLayout("StorageSection"),
    ) {
        AndroidSection(text = stringResource(R.string.sync_cloud_home))
        AndroidCard {
            AndroidCloudHome(location) { OpenFolderRow(it) }
            if (location is BridgeStorageLocation.S3 && access is BridgeMemberAccess.S3AccessKey) {
                AndroidRow(title = stringResource(R.string.s3_access_key_id), subtitle = access.accessKeyId)
                AndroidRow(title = stringResource(R.string.s3_replace_key), onClick = onReplaceKey)
            }
        }
        keyLine()?.let { S3KeyLineNotice(it, onDismiss = onDismissKeyLine) }
    }
}

/**
 * The page's line after an S3 key call, until the person dismisses it: a saved key, with the old key to delete in the
 * provider's console when the library recorded one, or why using the key failed after its dialog closed.
 */
@Composable
private fun S3KeyLineNotice(
    line: S3KeyReplacement.Line,
    onDismiss: () -> Unit,
) {
    when (line) {
        is S3KeyReplacement.Line.Saved -> {
            AndroidNotice(
                title = stringResource(R.string.s3_key_saved),
                advice = line.oldKey?.let { stringResource(R.string.s3_key_delete_old, it) },
                error = null,
                tone = StatusTone.INFO,
                onDismiss = onDismiss,
                modifier = Modifier.countsLayout("S3KeyLineNotice"),
            )
        }

        is S3KeyReplacement.Line.Failed -> {
            AndroidNotice(
                title = stringResource(R.string.s3_key_refused_title),
                advice = line.error.line,
                error = line.error,
                onDismiss = onDismiss,
                modifier = Modifier.countsLayout("S3KeyLineNotice"),
            )
        }
    }
}

/** The provider's storage rows. [folderActions] adds controls below the folder when it has a label. */
@Composable
fun AndroidCloudHome(
    location: BridgeStorageLocation,
    folderActions: @Composable (BridgeFolderLabel) -> Unit = {},
) {
    AndroidRow(
        title = stringResource(R.string.settings_provider),
        subtitle = cloudProviderLabel(storageProvider(location)),
    )
    when (location) {
        is BridgeStorageLocation.S3 -> {
            location.endpoint?.let { AndroidRow(title = stringResource(R.string.settings_endpoint), subtitle = it) }
            AndroidRow(title = stringResource(R.string.settings_region), subtitle = location.region)
            AndroidRow(title = stringResource(R.string.settings_bucket), subtitle = location.bucket)
        }

        is BridgeStorageLocation.Dropbox -> {
            CloudFolderRows(location.accountLabel, location.folderLabel, folderActions)
        }

        is BridgeStorageLocation.OneDrive -> {
            CloudFolderRows(location.accountLabel, location.folderLabel, folderActions)
        }

        is BridgeStorageLocation.CloudKit -> {
            Unit
        }
    }
}

@Composable
private fun CloudFolderRows(
    account: String?,
    folder: BridgeFolderLabel?,
    folderActions: @Composable (BridgeFolderLabel) -> Unit,
) {
    account?.let { AndroidRow(title = stringResource(R.string.settings_account), subtitle = it) }
    folder?.let {
        FolderRow(it)
        folderActions(it)
    }
}

@Composable
private fun FolderRow(folder: BridgeFolderLabel) {
    AndroidRow(
        title = stringResource(R.string.settings_folder),
        subtitle = folder.name,
        modifier = Modifier.countsLayout("FolderRow"),
    )
}

/** The row that opens a Dropbox shared folder's or a OneDrive folder's page at the provider. */
@Composable
private fun OpenFolderRow(folder: BridgeFolderLabel) {
    val context = LocalContext.current
    var openFailure by remember { mutableStateOf<DisplayError?>(null) }
    AndroidRow(
        title = stringResource(R.string.settings_open_in_browser),
        action = true,
        onClick = { openFailure = openInBrowser(context, folder.webUrl) },
    )
    openFailure?.let { AndroidNotice(it) }
}

/** Open `webUrl` in the browser; the error to show when no app on this device opens it. */
internal fun openInBrowser(
    context: Context,
    webUrl: String,
): DisplayError? =
    try {
        context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(webUrl)).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        null
    } catch (e: ActivityNotFoundException) {
        logger.warning("no app opened the folder's web address $webUrl", e)
        DisplayError(context.getString(R.string.settings_folder_no_app))
    }
