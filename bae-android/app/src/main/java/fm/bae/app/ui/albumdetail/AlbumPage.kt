package fm.bae.app.ui.albumdetail

import fm.bae.app.data.LiveQueryState
import uniffi.bae_bridge.BridgeAlbum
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
 * What the page's four reads answer together for the album [albumId]: the first failure, else nothing
 * until every read answers what the page shows now, else no page when the library holds no such album.
 */
internal fun albumPageState(
    albumId: String,
    head: LiveQueryState<BridgeAlbumHead?>,
    choices: LiveQueryState<BridgeAlbumReleaseChoices?>,
    release: LiveQueryState<BridgeRelease?>,
    trackList: LiveQueryState<BridgeAlbumTrackList?>,
): LiveQueryState<AlbumPage?> {
    val failure = listOf(head, choices, release, trackList).firstNotNullOfOrNull { it as? LiveQueryState.Failed }
    // The head's read is one shared slot that still holds the previous album right after navigation.
    val answeredHead = (head as? LiveQueryState.Answered)?.value?.takeIf { it.album.id == albumId }
    val headAnswered = head is LiveQueryState.Answered && (head.value == null || answeredHead != null)
    val answeredChoices = (choices as? LiveQueryState.Answered)?.value
    val answeredTrackList = (trackList as? LiveQueryState.Answered)?.value
    val shownId = answeredChoices?.releases?.getOrNull(answeredChoices.shownReleaseIndex.toInt())?.id
    val answeredRelease = (release as? LiveQueryState.Answered)?.value?.takeIf { it.id == shownId }
    val everyReadAnswered =
        headAnswered && choices is LiveQueryState.Answered && trackList is LiveQueryState.Answered
    return when {
        failure != null -> failure
        !everyReadAnswered -> LiveQueryState.Waiting
        answeredHead == null || answeredChoices == null || answeredTrackList == null -> LiveQueryState.Answered(null)
        answeredRelease == null -> LiveQueryState.Waiting
        else -> LiveQueryState.Answered(AlbumPage(answeredHead, answeredChoices, answeredRelease, answeredTrackList))
    }
}
