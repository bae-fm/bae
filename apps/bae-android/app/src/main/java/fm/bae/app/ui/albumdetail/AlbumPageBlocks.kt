package fm.bae.app.ui.albumdetail

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.data.LiveQueryState
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_albums.BridgeAlbumRating
import uniffi.bae_bridge_albums.BridgeReleaseStorageBand
import uniffi.bae_bridge_shared.BridgeImageRef

/** How many list items stand above the track list: the header and the transfer lines' place. */
internal const val LEADING_ITEMS = 2

/** The page's head with Play, the first block above the track list. */
@Composable
internal fun AlbumHeaderBlock(
    detail: AlbumPage,
    cover: BridgeImageRef?,
    callbacks: AlbumDetailCallbacks,
    shownRating: () -> BridgeAlbumRating,
    onShowGallery: () -> Unit,
    onShowWhere: () -> Unit,
) {
    AndroidAlbumHeader(
        detail = detail,
        cover = cover,
        galleryItemCount = detail.shownRelease.galleryItemCount,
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
        modifier = Modifier.countsLayout("AlbumHeaderBlock"),
    )
}

/**
 * The transfer lines when the release's storage says it has any, or why its read failed. The block reads the
 * storage itself, so a new answer redraws it and not the page.
 */
@Composable
internal fun TransferLinesBlock(
    storage: StorageRead,
    releaseDownloadControl: @Composable (BridgeReleaseStorageBand) -> Unit,
) {
    when (val stored = storage.state.value) {
        is LiveQueryState.Answered -> {
            if (stored.value.showsTransferLines) {
                PageBlock(modifier = Modifier.countsLayout("TransferLinesBlock")) {
                    releaseDownloadControl(stored.value)
                }
            }
        }

        is LiveQueryState.Failed -> {
            ReadFailure(stored.error, storage.retry, modifier = Modifier.countsLayout("TransferLinesBlock"))
        }

        LiveQueryState.Waiting -> {}
    }
}
