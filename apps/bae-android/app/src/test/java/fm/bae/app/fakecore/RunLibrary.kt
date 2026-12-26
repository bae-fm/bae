package fm.bae.app.fakecore

import fm.bae.app.BridgeFixtures
import fm.bae.app.FIRST_PICTURE
import fm.bae.app.LONG_PLAYLIST
import fm.bae.app.SECOND_PICTURE
import fm.bae.app.SECOND_RELEASE_TRACKS
import fm.bae.app.SHORT_PLAYLIST
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.creditLineNamed
import fm.bae.app.twelveDiscTrack
import fm.bae.app.ui.PreviewData
import uniffi.bae_bridge.BridgeHistoryPlay
import uniffi.bae_bridge_albums.BridgeAlbumsList
import uniffi.bae_bridge_playlists.BridgeSharing
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgeReleaseName
import uniffi.bae_bridge_shared.BridgeSideHeading
import uniffi.bae_bridge_shared.BridgeTrackDisplay
import uniffi.bae_bridge_shared.BridgeTrackRating

/**
 * The tracks and playlists of the run library, as the bridge's own records, and the handle that answers for it: the
 * album of twelve discs, 147 tracks in all, each title 19 characters long, and two playlists of the person's own. With
 * a second release, the album has a second release of three tracks whose gallery lists two pictures.
 */
internal object RunLibrary {
    const val ALBUM_ID = "run-album"

    /** The release the album plays: [fm.bae.app.BridgeFixtures.album] names it after the album. */
    const val RELEASE_ID = "rel-$ALBUM_ID"

    /** The album's second release, when the library has one. */
    const val SECOND_RELEASE_ID = "rel-$ALBUM_ID-2"

    /** How many tracks each disc of the album holds, in the order of the discs. */
    val DISCS = listOf(16, 14, 13, 14, 10, 9, 13, 13, 11, 10, 11, 13)

    private const val TRACK_DURATION_MS = 214_000uL

    /** The id of the track [number] of the disc [disc] of the first release. */
    fun trackId(
        disc: Int,
        number: Int,
    ): String = "run-track-$disc-$number"

    /** The id of the track [number] of the second release. */
    fun secondReleaseTrackId(number: Int): String = "run-other-track-$number"

    /** The track of the album on [disc] at [number], as a list of tracks shows it. */
    fun track(
        disc: Int,
        number: Int,
    ): BridgeListedTrack = listedTrack(trackId(disc, number), RELEASE_ID, twelveDiscTrack(disc, number))

    private fun listedTrack(
        trackId: String,
        releaseId: String,
        title: String,
    ): BridgeListedTrack =
        BridgeListedTrack(
            trackId = trackId,
            display =
                BridgeTrackDisplay(
                    title = title,
                    artistLine = creditLineNamed("Artist"),
                    albumId = ALBUM_ID,
                    releaseId = releaseId,
                    albumTitle = TWELVE_DISC_ALBUM,
                    coverImage = null,
                ),
            durationClock = PreviewData.durationClock(TRACK_DURATION_MS),
            durationMs = TRACK_DURATION_MS,
            rating = BridgeTrackRating.Hidden,
        )

    /** The playlist of [LONG_PLAYLIST]: the first three tracks of the album. */
    fun longPlaylist(): PlaylistFixture =
        PlaylistFixture("run-playlist-long", LONG_PLAYLIST, BridgeSharing.PRIVATE, (1..3).map { trackId(1, it) })

    /** The playlist of [SHORT_PLAYLIST]: the album's first track. */
    fun shortPlaylist(): PlaylistFixture =
        PlaylistFixture("run-playlist-short", SHORT_PLAYLIST, BridgeSharing.PRIVATE, listOf(trackId(1, 1)))

    private fun album() = BridgeFixtures.album(ALBUM_ID, TWELVE_DISC_ALBUM).copy(artistLine = creditLineNamed("Artist"))

    private data class ReleaseFixture(
        val page: ModelRelease,
        val tracks: List<BridgeListedTrack>,
    )

    private fun trackGroup(tracks: List<BridgeListedTrack>) =
        PreviewData.trackGroup(tracks.mapIndexed { index, track -> PreviewData.track(track.trackId, track.display.title, index + 1) })

    private fun firstRelease(counts: List<Int>): ReleaseFixture {
        val discs = counts.mapIndexed { disc, count -> (1..count).map { number -> track(disc + 1, number) } }
        val groups =
            discs.mapIndexed { index, disc ->
                trackGroup(disc).copy(heading = BridgeSideHeading.Disc((index + 1).toUInt()))
            }
        return ReleaseFixture(ModelRelease(BridgeFixtures.release(RELEASE_ID, ALBUM_ID), groups), discs.flatten())
    }

    private fun secondRelease(titles: List<String>): ReleaseFixture {
        val tracks =
            titles.mapIndexed { index, title -> listedTrack(secondReleaseTrackId(index + 1), SECOND_RELEASE_ID, title) }
        val page =
            ModelRelease(
                release =
                    BridgeFixtures.release(SECOND_RELEASE_ID, ALBUM_ID, galleryItemCount = 2u).copy(name = BridgeReleaseName.Numbered(2)),
                trackGroups = listOf(trackGroup(tracks)),
                pictures = listOf(FIRST_PICTURE, SECOND_PICTURE),
            )
        return ReleaseFixture(page, tracks)
    }

    private val first by lazy { firstRelease(DISCS) }
    private val second by lazy { secondRelease(SECOND_RELEASE_TRACKS) }

    /**
     * A handle over the run library, whose album answers its page from a model a test changes, with the values an open
     * library's start waits for. Its playlists are the two of the person's own, its player plays the album's tracks
     * and its History lists [plays].
     */
    fun handle(
        line: AnswerLine,
        plays: List<BridgeHistoryPlay> = emptyList(),
        withSecondRelease: Boolean = false,
        albumLists: (BridgeAlbumsList) -> FakeList<*>? = { null },
    ): FakeAppHandle {
        val releases = if (withSecondRelease) listOf(first, second) else listOf(first)
        return opened(line, releases, listOf(longPlaylist(), shortPlaylist()), plays, albumLists)
    }

    /** The run library with one track from each release and one playlist. */
    fun twoTrackHandle(line: AnswerLine): FakeAppHandle =
        opened(line, listOf(firstRelease(listOf(1)), secondRelease(SECOND_RELEASE_TRACKS.take(1))), listOf(shortPlaylist()))

    private fun opened(
        line: AnswerLine,
        releases: List<ReleaseFixture>,
        playlists: List<PlaylistFixture>,
        plays: List<BridgeHistoryPlay> = emptyList(),
        albumLists: (BridgeAlbumsList) -> FakeList<*>? = { null },
    ): FakeAppHandle {
        val album = album()
        return FakeCoreState.openedHandle(
            line,
            listOf(album),
            mapOf(ALBUM_ID to AlbumPageModel(album, releases.map(ReleaseFixture::page))),
            tracks = releases.flatMap(ReleaseFixture::tracks),
            playlists = playlists,
            plays = plays,
            albumLists = albumLists,
        )
    }
}
