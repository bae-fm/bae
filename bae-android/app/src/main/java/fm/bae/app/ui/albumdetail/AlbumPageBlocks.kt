package fm.bae.app.ui.albumdetail

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.data.LiveQueryState
import fm.bae.app.ui.components.AndroidButton
import uniffi.bae_bridge.BridgeAlbumRating
import uniffi.bae_bridge.BridgeImageRef
import uniffi.bae_bridge.BridgeReleaseStorageBand

/**
 * The blocks above the track list: the header, then the transfer lines when the release's storage says it has any,
 * or why its read failed.
 */
@Composable
internal fun albumLeadingBlocks(
    detail: AlbumPage,
    cover: BridgeImageRef?,
    callbacks: AlbumDetailCallbacks,
    storage: StorageRead,
    releaseDownloadControl: @Composable (BridgeReleaseStorageBand) -> Unit,
    shownRating: () -> BridgeAlbumRating,
    onShowGallery: () -> Unit,
    onShowWhere: () -> Unit,
): List<@Composable () -> Unit> {
    val shown = detail.shownRelease
    val stored = storage.state.value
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
        if (stored is LiveQueryState.Answered && stored.value.showsTransferLines) {
            add { releaseDownloadControl(stored.value) }
        }
        if (stored is LiveQueryState.Failed) add { ReadFailure(stored.error, storage.retry) }
    }
}
