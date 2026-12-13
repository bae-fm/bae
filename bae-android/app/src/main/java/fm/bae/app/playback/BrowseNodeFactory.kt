package fm.bae.app.playback

import android.net.Uri
import androidx.media3.common.MediaItem
import androidx.media3.common.MediaMetadata
import uniffi.bae_bridge.BridgeComposerDetailItem
import uniffi.bae_bridge.BridgeComposerDetailRow
import uniffi.bae_bridge.BridgeComposerSummary
import uniffi.bae_bridge.BridgeListedTrack
import uniffi.bae_bridge.BridgeWorkChild
import uniffi.bae_bridge.BridgeWorkSummary
import uniffi.bae_bridge_shared.BridgeCreditLine
import uniffi.bae_bridge_shared.BridgeDurationClock
import uniffi.bae_bridge_shared.BridgeImageRef

/**
 * Builds the [MediaItem] browse nodes the [LibraryBrowseTree] serves, from the
 * bridge library records it reads. This is the tree's presentation layer: it
 * turns a release/composer/work/track into the browsable or playable node a
 * head unit renders, and tags each node's artwork with the content URI its
 * bytes are fetched from lazily.
 */
class BrowseNodeFactory(
    /** Maps a library image reference (a release/composer/work cover) to the
     *  content URI the browse client fetches its bytes from — the same bytes the
     *  bridge's `fetchLibraryImageBytes` serves. */
    private val artworkUri: (image: BridgeImageRef) -> Uri,
    /** The credit line in the person's language, for a track node's artist. */
    private val creditLineText: (BridgeCreditLine) -> String,
) {
    /** A browsable (non-playable) node: a category, album, composer, or work the
     *  client drills into. */
    fun browsable(
        id: BrowseId,
        title: String,
        cover: BridgeImageRef?,
        mediaType: Int,
        subtitle: String? = null,
    ): MediaItem {
        val metadata =
            baseMetadata(title, cover)
                .setSubtitle(subtitle)
                .setIsBrowsable(true)
                .setIsPlayable(false)
                .setMediaType(mediaType)
                .build()
        return MediaItem
            .Builder()
            .setMediaId(id.mediaId)
            .setMediaMetadata(metadata)
            .build()
    }

    fun album(
        albumId: String,
        title: String,
        cover: BridgeImageRef?,
    ): MediaItem = browsable(BrowseId.Album(albumId), title, cover, MediaMetadata.MEDIA_TYPE_ALBUM)

    fun composer(composer: BridgeComposerSummary): MediaItem =
        browsable(
            id = BrowseId.Composer(composer.personId),
            title = composer.name,
            cover = composer.image,
            mediaType = MediaMetadata.MEDIA_TYPE_ARTIST,
        )

    fun work(work: BridgeWorkSummary): MediaItem =
        browsable(
            id = BrowseId.Work(work.workId),
            title = work.title,
            cover = work.representativeCover,
            mediaType = MediaMetadata.MEDIA_TYPE_FOLDER_MIXED,
            subtitle = work.composerNames,
        )

    /**
     * A row of a composer's page: a work opens its parts and releases, and a credit opens its
     * album.
     */
    fun composerPageRow(row: BridgeComposerDetailRow): MediaItem =
        when (val item = row.item) {
            is BridgeComposerDetailItem.Work -> {
                work(item.work)
            }

            is BridgeComposerDetailItem.ReleaseCredit -> {
                album(item.credit.albumId, item.credit.albumTitle, null)
            }

            is BridgeComposerDetailItem.TrackCredit -> {
                val display = item.credit.track.display
                album(display.albumId, display.albumTitle, display.coverImage)
            }
        }

    /** A child of a work: a part opens its own parts and releases, and a release opens its album. */
    fun workChild(child: BridgeWorkChild): MediaItem =
        when (child) {
            is BridgeWorkChild.Part -> work(child.work)
            is BridgeWorkChild.Release -> album(child.release.albumId, child.release.albumTitle, child.release.cover)
        }

    /** A playable track node, carrying its release and track ids so the player starts the release at that track. */
    fun browseTrack(track: BridgeListedTrack): MediaItem =
        playable(
            BrowseId.Track(track.display.releaseId, track.trackId),
            track.display.title,
            track.display.artistLine,
            track.durationClock.lengthMs(),
            track.display.coverImage,
        )

    private fun playable(
        id: BrowseId.Track,
        title: String,
        artistLine: BridgeCreditLine,
        durationMs: Long,
        cover: BridgeImageRef?,
    ): MediaItem {
        val metadata =
            baseMetadata(title, cover)
                .setArtist(creditLineText(artistLine))
                .setDurationMs(durationMs)
                .setIsBrowsable(false)
                .setIsPlayable(true)
                .setMediaType(MediaMetadata.MEDIA_TYPE_MUSIC)
                .build()
        return MediaItem
            .Builder()
            .setMediaId(id.mediaId)
            .setMediaMetadata(metadata)
            .build()
    }

    /** The length a track's clock label counts, to the label's whole seconds. */
    private fun BridgeDurationClock.lengthMs(): Long = (((hours?.toLong() ?: 0L) * 60 + minutes.toLong()) * 60 + seconds.toLong()) * 1_000

    private fun baseMetadata(
        title: String,
        cover: BridgeImageRef?,
    ): MediaMetadata.Builder {
        val builder = MediaMetadata.Builder().setTitle(title)
        cover?.let { builder.setArtworkUri(artworkUri(it)) }
        return builder
    }
}
