package fm.bae.app.ui.albumdetail

import fm.bae.app.data.LiveQueryState
import fm.bae.app.data.Requested
import uniffi.bae_bridge.BridgeAlbum
import uniffi.bae_bridge.BridgeAlbumDetailRequest
import uniffi.bae_bridge.BridgeAlbumHead
import uniffi.bae_bridge.BridgeAlbumRating
import uniffi.bae_bridge.BridgeAlbumReleaseChoices
import uniffi.bae_bridge.BridgeAlbumTrackList
import uniffi.bae_bridge.BridgeRelease
import uniffi.bae_bridge.BridgeReleaseChoice
import uniffi.bae_bridge.BridgeTrackGroup

/**
 * What the album page's four reads last answered together: the album's head, the choices among its
 * releases, the shown release and the shown release's tracks.
 */
internal data class AlbumPage(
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
 * What the page's four reads answer together for [request]: the first failure, else nothing until every read
 * answers [request] (the head, its album), else no page when the library holds no such album.
 */
internal fun albumPageState(
    request: BridgeAlbumDetailRequest,
    head: LiveQueryState<Requested<String, BridgeAlbumHead>?>,
    choices: LiveQueryState<Requested<BridgeAlbumDetailRequest, BridgeAlbumReleaseChoices>?>,
    release: LiveQueryState<Requested<BridgeAlbumDetailRequest, BridgeRelease>?>,
    trackList: LiveQueryState<Requested<BridgeAlbumDetailRequest, BridgeAlbumTrackList>?>,
): LiveQueryState<AlbumPage?> {
    val failure = listOf(head, choices, release, trackList).firstNotNullOfOrNull { it as? LiveQueryState.Failed }
    val answeredHead = head.answeredFor(request.albumId)
    val answeredChoices = choices.answeredFor(request)
    val answeredRelease = release.answeredFor(request)
    val answeredTrackList = trackList.answeredFor(request)
    val answers = listOf(answeredHead, answeredChoices, answeredRelease, answeredTrackList)
    return when {
        failure != null -> {
            failure
        }

        answers.any { it == null } -> {
            LiveQueryState.Waiting
        }

        else -> {
            LiveQueryState.Answered(
                albumPageOf(
                    answeredHead?.value,
                    answeredChoices?.value,
                    answeredRelease?.value,
                    answeredTrackList?.value,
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
private fun <Id, Value> LiveQueryState<Requested<Id, Value>?>.answeredFor(id: Id): LiveQueryState.Answered<Value?>? =
    (this as? LiveQueryState.Answered)?.let { answered ->
        val answer = answered.value
        when {
            answer == null -> LiveQueryState.Answered(null)
            answer.request == id -> LiveQueryState.Answered(answer.value)
            else -> null
        }
    }
