package fm.bae.app.ui.albumdetail

import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.remember
import fm.bae.app.data.LibraryQueryStores
import fm.bae.app.data.LiveQueryState
import fm.bae.app.data.Shown
import fm.bae.app.data.collectShownFor
import uniffi.bae_bridge_albums.BridgeAlbumDetailRequest
import uniffi.bae_bridge_albums.BridgeAlbumHead
import uniffi.bae_bridge_albums.BridgeAlbumRating
import uniffi.bae_bridge_albums.BridgeAlbumReleaseChoices
import uniffi.bae_bridge_albums.BridgeAlbumTrackList
import uniffi.bae_bridge_albums.BridgeRelease
import uniffi.bae_bridge_albums.BridgeReleaseChoice
import uniffi.bae_bridge_albums.BridgeTrackGroup
import uniffi.bae_bridge_shared.BridgeAlbum

/**
 * What the album page's four reads last answered together: the album's head, the choices among its
 * releases, the shown release and the shown release's tracks.
 */
data class AlbumPage(
    val head: BridgeAlbumHead,
    val choices: BridgeAlbumReleaseChoices,
    val release: BridgeRelease,
    val trackList: BridgeAlbumTrackList,
) {
    val album: BridgeAlbum get() = head.album

    /** How the page shows the album's ratings, and who gave them. */
    val rating: BridgeAlbumRating get() = head.rating

    /** The release the page shows. */
    val shownRelease: BridgeRelease get() = release

    /** The album's releases in album order, the primary release first. */
    val releases: List<BridgeReleaseChoice> get() = choices.releases

    /** The shown release's place in [releases], which the release menu marks. */
    val shownReleaseIndex: UInt get() = choices.shownReleaseIndex

    /** Whether the shown release is not the primary release, so the page offers Set as primary release. */
    val shownReleaseCanBecomePrimary: Boolean get() = choices.shownReleaseCanBecomePrimary

    /** Whether the album has more than one release, so its page offers a choice between them. */
    val showsReleaseChoices: Boolean get() = choices.showsReleaseChoices

    /** The shown release's tracks by side, in playing order. */
    val trackGroups: List<BridgeTrackGroup> get() = trackList.trackGroups
}

/**
 * The page's four reads of [albumId] for [request], as the one value they answer together ([albumPageState]), so
 * that a screen reading it runs again when that value changes and not for each read.
 */
@Composable
internal fun collectAlbumPage(
    queries: LibraryQueryStores,
    albumId: String,
    request: BridgeAlbumDetailRequest,
): State<LiveQueryState<AlbumPage?>> {
    val head = queries.albumHead.collectShownFor(albumId)
    val choices = queries.albumChoices.collectShownFor(request)
    val release = queries.albumRelease.collectShownFor(request)
    val trackList = queries.albumTrackList.collectShownFor(request)
    return remember(request, head, choices, release, trackList) {
        derivedStateOf {
            albumPageState(request, head.value, choices.value, release.value, trackList.value)
        }
    }
}

/**
 * What the page's four reads answer together for [request]: the first failure, else nothing until every read
 * answers [request] (the head, its album), else no page when the library holds no such album.
 */
fun albumPageState(
    request: BridgeAlbumDetailRequest,
    head: LiveQueryState<BridgeAlbumHead?>,
    choices: LiveQueryState<Shown<BridgeAlbumDetailRequest, BridgeAlbumReleaseChoices?>?>,
    release: LiveQueryState<Shown<BridgeAlbumDetailRequest, BridgeRelease?>?>,
    trackList: LiveQueryState<Shown<BridgeAlbumDetailRequest, BridgeAlbumTrackList?>?>,
): LiveQueryState<AlbumPage?> {
    val failure = listOf(head, choices, release, trackList).firstNotNullOfOrNull { it as? LiveQueryState.Failed }
    val answeredHead = head as? LiveQueryState.Answered
    val answeredChoices = choices.answeredFor(request)
    val answeredRelease = release.answeredFor(request)
    val answeredTrackList = trackList.answeredFor(request)
    return when {
        failure != null -> {
            failure
        }

        answeredHead == null || answeredChoices == null || answeredRelease == null || answeredTrackList == null -> {
            LiveQueryState.Waiting
        }

        else -> {
            LiveQueryState.Answered(
                albumPageOf(
                    answeredHead.value,
                    answeredChoices.value,
                    answeredRelease.value,
                    answeredTrackList.value,
                ),
            )
        }
    }
}

/** The page of four answers, or null when one says there is no such album. */
private fun albumPageOf(
    head: BridgeAlbumHead?,
    choices: BridgeAlbumReleaseChoices?,
    release: BridgeRelease?,
    trackList: BridgeAlbumTrackList?,
): AlbumPage? =
    if (head == null || choices == null) {
        null
    } else if (release == null || trackList == null) {
        null
    } else {
        AlbumPage(head, choices, release, trackList)
    }

/**
 * The read's answer for the request [id]: the answered value, or null once the library holds no such item, and nothing
 * while the read has answered no request, answers another, or failed.
 */
private fun <Id, Value> LiveQueryState<Shown<Id, Value?>?>.answeredFor(id: Id): Shown<Id, Value?>? =
    (this as? LiveQueryState.Answered)?.value?.takeIf { it.key == id }
