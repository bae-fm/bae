package fm.bae.app.ui.albumpage

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.ui.components.AndroidSheet
import fm.bae.app.ui.components.AndroidSheetHeading
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_albums.BridgeReleasePlayability
import uniffi.bae_bridge_albums.bridgeReleasePlayabilityLine
import uniffi.bae_bridge_shared.BridgeMessage

@Composable
internal fun AndroidAlbumOnAnotherDeviceSheet(
    playability: BridgeReleasePlayability.OnOtherDevice,
    onDismiss: () -> Unit,
) {
    val device =
        checkNotNull(bridgeReleasePlayabilityLine(playability)) {
            "core words every release on another device"
        }
    AndroidSheet(
        heading = unavailableReleaseHeading(device),
        onDismiss = onDismiss,
        modifier = Modifier.countsLayout("AndroidAlbumOnAnotherDeviceSheet"),
    ) {}
}

/** The heading that names the device holding a release this device can't play. */
@Composable
fun unavailableReleaseHeading(device: BridgeMessage): AndroidSheetHeading =
    AndroidSheetHeading(
        title = stringResource(R.string.release_not_on_this_device),
        note = LocalContext.current.coreString(device),
    )
