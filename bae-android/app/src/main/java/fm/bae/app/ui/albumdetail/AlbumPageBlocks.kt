package fm.bae.app.ui.albumdetail

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.ui.components.AndroidButton
import uniffi.bae_bridge.BridgeAlbumDetail
import uniffi.bae_bridge.BridgeAlbumRating
import uniffi.bae_bridge.BridgeImageRef
import uniffi.bae_bridge.BridgeRelease

/** The blocks above the track list: the header and the transfer lines, each when it applies. */
@Composable
internal fun albumLeadingBlocks(
    detail: BridgeAlbumDetail,
    cover: BridgeImageRef?,
    callbacks: AlbumDetailCallbacks,
    releaseDownloadControl: @Composable (BridgeRelease) -> Unit,
    shownRating: () -> BridgeAlbumRating,
    onShowGallery: () -> Unit,
    onShowWhere: () -> Unit,
): List<@Composable () -> Unit> {
    val shown = detail.shownRelease
    return buildList {
        add {
            AndroidAlbumHeader(
                detail = detail,
                cover = cover,
                galleryItemCount = shown.galleryItemCount,
                onShowGallery = onShowGallery,
                onShowWhere = onShowWhere,
                onSelectRelease = callbacks.onSelectRelease,
                shownRating = shownRating,
                actions = {
                    AndroidButton(
                        onClick = callbacks.onPlayRelease,
                        modifier = Modifier.fillMaxWidth(),
                    ) { Text(stringResource(R.string.play)) }
                },
            )
        }
        if (shown.showsTransferLines) add { releaseDownloadControl(shown) }
    }
}
