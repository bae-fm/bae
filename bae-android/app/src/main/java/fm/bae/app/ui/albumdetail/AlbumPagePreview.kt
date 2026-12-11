package fm.bae.app.ui.albumdetail

import fm.bae.app.ui.PreviewData
import uniffi.bae_bridge.BridgeAlbum
import uniffi.bae_bridge.BridgeAlbumHead
import uniffi.bae_bridge.BridgeAlbumRating
import uniffi.bae_bridge.BridgeAlbumReleaseChoices
import uniffi.bae_bridge.BridgeAlbumTrackList
import uniffi.bae_bridge.BridgeRelease
import uniffi.bae_bridge.BridgeReleaseChoice
import uniffi.bae_bridge.BridgeRevealedTrack
import uniffi.bae_bridge.BridgeTrackGroup

/** The album page as its four reads answer it, showing the first of [releases] with its [trackGroups]. */
internal fun PreviewData.albumDetail(
    album: BridgeAlbum = album(),
    releases: List<BridgeRelease> = listOf(release(albumId = album().id)),
    trackGroups: List<BridgeTrackGroup> = listOf(trackGroup()),
    revealedTrack: BridgeRevealedTrack? = null,
): AlbumPage =
    AlbumPage(
        head = BridgeAlbumHead(album = album, rating = BridgeAlbumRating.Stars(mine = null, raters = null)),
        choices =
            BridgeAlbumReleaseChoices(
                releases = releases.map { BridgeReleaseChoice(id = it.id, name = it.name) },
                shownReleaseIndex = 0u,
                shownReleaseCanBecomePrimary = false,
                showsReleaseChoices = releases.size > 1,
            ),
        release = releases.first(),
        trackList = BridgeAlbumTrackList(trackGroups = trackGroups, revealedTrack = revealedTrack),
    )
