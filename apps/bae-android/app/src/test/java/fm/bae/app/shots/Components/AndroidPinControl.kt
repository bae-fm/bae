package fm.bae.app.shots

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.albumpage.AndroidPinControl
import fm.bae.app.ui.appearance.ThemeSpace
import org.junit.Test
import uniffi.bae_bridge_albums.BridgeReleaseDownloadStatus

/** The component shots of `AndroidPinControl`, one for each row of its preview. */
class AndroidPinControlShots : BaeBoardShot() {
    @Test
    fun androidComponentPinControlQueued() =
        component("android.component.pin-control.queued") { Control(BridgeReleaseDownloadStatus.Queued) }

    @Test
    fun androidComponentPinControlPinning() =
        component("android.component.pin-control.pinning") {
            Control(BridgeReleaseDownloadStatus.Downloading)
        }

    @Test
    fun androidComponentPinControlWaitingOriginalMissing() =
        component("android.component.pin-control.waiting-original-missing") {
            Control(BridgeReleaseDownloadStatus.Waiting(KeptLibrary.missingOriginal))
        }

    @Test
    fun androidComponentPinControlFailed() =
        component("android.component.pin-control.failed") {
            Control(BridgeReleaseDownloadStatus.Failed(networkUnreachable))
        }
}

@Composable
private fun Control(status: BridgeReleaseDownloadStatus) =
    Column(verticalArrangement = Arrangement.spacedBy(ThemeSpace.compact)) {
        AndroidPinControl(
            status = status,
            progress = PreviewData.downloadStore(downloadingReleaseId = "rel-1").latestProgress("rel-1"),
            onCancel = {},
            onRetry = {},
        )
    }
