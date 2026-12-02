package fm.bae.app.ui.albumdetail

import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.res.stringResource
import fm.bae.app.DisplayError
import fm.bae.app.OpenLibrary
import fm.bae.app.R
import fm.bae.app.ui.components.AndroidButton
import uniffi.bae_bridge.BridgeAlbumDetail
import uniffi.bae_bridge.BridgeAlbumRating
import uniffi.bae_bridge.BridgeImageRef
import uniffi.bae_bridge.BridgeRelease

/** Tells the person when the track the page opened at is not on the release it shows, once for each track. */
@Composable
internal fun ReportMissingTrack(
    session: OpenLibrary,
    requestedTrackId: String?,
    detail: BridgeAlbumDetail?,
) {
    val missing = requestedTrackId != null && detail != null && detail.revealedTrack == null
    val line = stringResource(R.string.album_track_not_on_release)
    LaunchedEffect(requestedTrackId, missing) {
        if (missing) session.messages.show(DisplayError(line))
    }
}

/** The blocks above the track list: the header, the release picker and the transfer lines, each when it applies. */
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
                onShowDetails = callbacks.onShowDetails,
                shownRating = shownRating,
                actions = {
                    AndroidButton(onClick = callbacks.onPlayRelease) { Text(stringResource(R.string.play)) }
                },
            )
        }
        if (detail.showsReleaseChoices) add { AndroidReleasePicker(detail, onSelect = callbacks.onSelectRelease) }
        if (shown.showsTransferLines) add { releaseDownloadControl(shown) }
    }
}
