package fm.bae.app.ui.albumpage

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.StatusTone
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_albums.BridgeReleaseStorageBand
import uniffi.bae_bridge_shared.BridgeUploadProgress
import uniffi.bae_bridge_shared.BridgeUploadStep
import uniffi.bae_bridge_shared.bridgeUploadActivityKey

/** The release's upload line over its download control. */
@Composable
internal fun ReleaseTransferLines(
    session: OpenLibrary,
    releaseId: String,
    storage: BridgeReleaseStorageBand,
) {
    Column(modifier = Modifier.countsLayout("ReleaseTransferLines")) {
        storage.upload?.let { AndroidUploadLineContainer(it.progress, it.step) }
        AndroidDownloadControlContainer(session = session, releaseId = releaseId, status = storage.downloadStatus)
    }
}

/**
 * What of the release waits in this device's upload queue: the phase core
 * words ("Queued to upload") and, while none of its files is being sent, a
 * quiet warning naming the file whose missing original its move waits for.
 */
@Composable
internal fun AndroidUploadLineContainer(
    progress: BridgeUploadProgress,
    step: BridgeUploadStep,
) {
    AndroidUploadLine(
        LocalContext.current.coreString(bridgeUploadActivityKey(progress.activity)),
        (step as? BridgeUploadStep.WaitingForFile)?.fileName,
        modifier = Modifier.countsLayout("AndroidUploadLineContainer"),
    )
}

/** The upload line from its [phase] words, so a shot draws it without a call into the bridge. */
@Composable
fun AndroidUploadLine(
    phase: String,
    missing: String?,
    modifier: Modifier = Modifier,
) {
    Column(
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.compact),
        modifier = modifier.countsLayout("AndroidUploadLine"),
    ) {
        Text(
            text = phase,
            style = ThemeText.detail.style,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        if (missing != null) {
            AndroidNotice(
                title = stringResource(R.string.upload_missing_title, missing),
                advice = stringResource(R.string.upload_missing_advice),
                error = null,
                tone = StatusTone.WARNING,
                look = NoticeLook.QUIET,
            )
        }
    }
}
