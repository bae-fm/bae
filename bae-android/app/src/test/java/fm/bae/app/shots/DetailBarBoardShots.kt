package fm.bae.app.shots

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.BridgeFixtures
import fm.bae.app.R
import fm.bae.app.creditLineNamed
import fm.bae.app.playback.NowPlaying
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.albumdetail.AlbumOptionsMenu
import fm.bae.app.ui.albumdetail.AlbumPlaybackState
import fm.bae.app.ui.components.AndroidDetailScreen
import fm.bae.app.ui.components.BarPicture
import fm.bae.app.ui.components.BarSubject
import fm.bae.app.ui.components.barSubject
import fm.bae.app.ui.library.PlaylistContent
import fm.bae.app.ui.library.PlaylistEntryActions
import fm.bae.app.ui.library.PlaylistOptionsMenu
import fm.bae.app.ui.library.PlaylistOwnerActions
import fm.bae.app.ui.library.WorkDetailContent
import fm.bae.app.ui.library.WorkPage
import org.junit.Test
import uniffi.bae_bridge.BridgeMemberRef
import uniffi.bae_bridge.BridgeNowPlayingDisplay
import uniffi.bae_bridge.BridgePlaylistCover
import uniffi.bae_bridge.BridgePlaylistHead
import uniffi.bae_bridge.BridgeSharing
import uniffi.bae_bridge.BridgeTrackSpan
import uniffi.bae_bridge_people.BridgeWorkSections
import uniffi.bae_bridge_shared.BridgeDurationClock
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgeReleaseName
import uniffi.bae_bridge_shared.BridgeTrackDisplay
import uniffi.bae_bridge_shared.BridgeTrackRating

/**
 * The shots of the album, work and playlist pages with their header scrolled under the bar, which then shows the
 * page's subject: half gone at half strength, wholly gone at full strength, and wholly gone under a name too long for
 * the bar. The playlist whose tracks have no cover has no picture, so its bar shows its name alone.
 */
class DetailBarBoardShots : BaeBoardShot() {
    /** A recording of a part of the suite, by [artist] on [album], [seconds] long. */
    private data class Recording(
        val part: String,
        val artist: String,
        val album: String,
        val seconds: Int,
    )

    /** An album page with [scrolled] points of it gone, as the boards draw it. */
    @Composable
    private fun Album(
        detail: fm.bae.app.ui.albumdetail.AlbumPage,
        scrolled: Int,
    ) {
        val offset = with(LocalDensity.current) { scrolled.dp.roundToPx() }
        val state = rememberLazyListState(initialFirstVisibleItemIndex = 0, initialFirstVisibleItemScrollOffset = offset)
        val bar = playingOn(detail)
        ScreenScene {
            AlbumPageContent(
                detail = detail,
                bar = bar,
                playback = AlbumPlaybackState(currentTrackId = bar.track.trackId, isPlaying = true),
                state = state,
                barSubject = BarSubject(detail.album.title, BarPicture.Cover(detail.shownRelease.cover)),
            ) { AlbumOptionsMenu(boardMenu) }
        }
    }

    @Test
    fun androidLibraryAlbumScrolledHalf() = shot("android.library.album.scrolled-half") { Album(boardAlbum(), scrolled = 200) }

    @Test
    fun androidLibraryAlbumScrolled() = shot("android.library.album.scrolled") { Album(boardAlbum(), scrolled = 400) }

    @Test
    fun androidLibraryAlbumScrolledLongName() =
        shot("android.library.album.scrolled-long-name") {
            Album(boardAlbum(title = "Songs for the Long Way Round the Harbor"), scrolled = 400)
        }

    /** The work page with [scrolled] points of it gone, as the boards draw it. */
    @Composable
    private fun Work(
        title: String,
        scrolled: Int,
    ) {
        val offset = with(LocalDensity.current) { scrolled.dp.roundToPx() }
        val state = rememberLazyListState(initialFirstVisibleItemIndex = 0, initialFirstVisibleItemScrollOffset = offset)
        val cover = PreviewData.imageRef("Blue Room Sessions")
        val summary = { name: String ->
            BridgeFixtures.workSummary(workId = name, title = name).copy(composerNames = "Ada Lindqvist", representativeCover = cover)
        }
        val detail =
            WorkPage(
                work = summary(title),
                parts = listOf("I. Ebb", "II. Slack Water", "III. Flood").map(summary),
                releases =
                    listOf("Blue Room Sessions" to "CD", "Glass Harbor" to "LP · 2014 reissue").map { (album, name) ->
                        BridgeFixtures.workRelease(releaseId = "$album release", albumId = album, albumTitle = album).copy(
                            name = BridgeReleaseName.Named(name),
                            cover = PreviewData.imageRef(album),
                        )
                    },
                // The page has more recordings than the screen shows, so the list can scroll as far as the boards draw.
                tracks =
                    listOf(
                        Recording("I. Ebb", "Northlight String Quartet", "Blue Room Sessions", 432),
                        Recording("II. Slack Water", "Northlight String Quartet", "Blue Room Sessions", 408),
                        Recording("III. Flood", "Northlight String Quartet", "Blue Room Sessions", 482),
                        Recording("I. Ebb", "Harbor Bells Ensemble", "Glass Harbor", 425),
                        Recording("II. Slack Water", "Harbor Bells Ensemble", "Glass Harbor", 411),
                        Recording("III. Flood", "Harbor Bells Ensemble", "Glass Harbor", 467),
                    ).map { recording ->
                        BridgeListedTrack(
                            trackId = "${recording.artist} ${recording.part}",
                            display =
                                BridgeTrackDisplay(
                                    title = "Low Tide Suite: ${recording.part}",
                                    artistLine = creditLineNamed(recording.artist),
                                    albumId = recording.album,
                                    releaseId = "${recording.album} release",
                                    albumTitle = recording.album,
                                    coverImage = PreviewData.imageRef(recording.album),
                                ),
                            durationClock = PreviewData.durationClock(recording.seconds.toULong() * 1_000uL),
                            durationMs = recording.seconds.toULong() * 1_000uL,
                            rating = BridgeTrackRating.Hidden,
                        )
                    },
                sections = BridgeWorkSections(childWorkCount = 3uL, releaseCount = 2uL, trackCount = 6uL),
            )
        Covers {
            ScreenScene {
                AndroidDetailScreen(
                    onBack = {},
                    backLabel = stringResource(R.string.back_to_library),
                    nowPlayingBar = { Bar(playingLowTideHours) },
                    barSubject = rememberUpdatedState(BarSubject(title, BarPicture.Cover(cover))),
                    listState = state,
                ) {
                    WorkDetailContent(
                        detail = detail,
                        listState = state,
                        track = noTrackActions,
                        currentTrackId = { null },
                        onSelectWork = {},
                        onSelectAlbum = { _, _ -> },
                    )
                }
            }
        }
    }

    @Test
    fun androidLibraryWorkScrolledHalf() = shot("android.library.work.scrolled-half") { Work("Low Tide Suite", scrolled = 40) }

    @Test
    fun androidLibraryWorkScrolled() = shot("android.library.work.scrolled") { Work("Low Tide Suite", scrolled = 80) }

    @Test
    fun androidLibraryWorkScrolledLongName() =
        shot("android.library.work.scrolled-long-name") {
            Work("Low Tide Suite for String Quartet and Harbor Bells", scrolled = 80)
        }

    /** A playlist page with [scrolled] points of it gone, as the boards draw it. */
    @Composable
    private fun Playlist(
        name: String,
        scrolled: Int,
        cover: BridgePlaylistCover = lateNightCover,
        tracks: List<PlaylistTrack> =
            lateNightTracks.map {
                PlaylistTrack(
                    it.title,
                    it.artist,
                    it.album.title,
                    it.durationMs,
                    withCover = true,
                )
            },
        bar: PlayerStaging = playingLowTideHours,
    ) {
        val offset = with(LocalDensity.current) { scrolled.dp.roundToPx() }
        val state = rememberLazyListState(initialFirstVisibleItemIndex = 0, initialFirstVisibleItemScrollOffset = offset)
        val summary =
            BridgeFixtures.playlistSummary(name = name, sharing = BridgeSharing.HOUSEHOLD).copy(
                owner = BridgeMemberRef(member = "person-ana", name = "Ana", initials = "A", avatarVersion = null),
                cover = cover,
            )
        val entries =
            tracks.mapIndexed { index, track ->
                BridgeFixtures
                    .playlistEntry(
                        "position-$index",
                        track.title,
                        canMoveUp = index > 0,
                        canMoveDown = index < tracks.lastIndex,
                        artist = track.artist,
                        album = track.album,
                        durationMs = track.durationMs,
                    ).let { row ->
                        row.copy(
                            track =
                                row.track.copy(
                                    display =
                                        row.track.display.copy(
                                            coverImage = if (track.withCover) PreviewData.imageRef(track.album) else null,
                                        ),
                                ),
                        )
                    }
            }
        Covers {
            ScreenScene {
                AndroidDetailScreen(
                    onBack = {},
                    backLabel = stringResource(R.string.back_to_library),
                    nowPlayingBar = { Bar(bar) },
                    barSubject = rememberUpdatedState(summary.barSubject()),
                    listState = state,
                    actions = { PlaylistOptionsMenu(onShuffle = {}, owner = PlaylistOwnerActions(onEdit = {}, onDelete = {})) },
                ) {
                    Box(modifier = Modifier.weight(1f).fillMaxWidth()) {
                        PlaylistContent(
                            head = BridgePlaylistHead(summary = summary, empty = false),
                            entries = BridgeFixtures.playlistEntries(entries),
                            actions = PlaylistEntryActions(onPlay = {}, track = noTrackActions, onRemove = {}, onMove = { _, _, _ -> }),
                            listState = state,
                            currentTrackId = { null },
                        )
                    }
                }
            }
        }
    }

    @Test
    fun androidPlaylistsPlaylistScrolledHalf() = shot("android.playlists.playlist.scrolled-half") { Playlist("Late night", scrolled = 206) }

    @Test
    fun androidPlaylistsPlaylistScrolled() = shot("android.playlists.playlist.scrolled") { Playlist("Late night", scrolled = 412) }

    @Test
    fun androidPlaylistsPlaylistScrolledLongName() =
        shot("android.playlists.playlist.scrolled-long-name") {
            Playlist("Songs for a Long Night Drive Home", scrolled = 412)
        }

    /** A playlist whose tracks have no cover has no picture, and its bar shows its name alone. */
    @Test
    fun androidPlaylistsPlaylistScrolledNoPicture() =
        shot("android.playlists.playlist.scrolled-no-picture") {
            Playlist(
                "Rainy Sunday",
                scrolled = 412,
                cover = BridgePlaylistCover.Single(cover = null),
                tracks = rainySundayTracks,
                bar = playingWindowSeat,
            )
        }
}

private val lateNightCover =
    BridgePlaylistCover.Grid(
        covers = listOf("Low Tide Hours", "Copper Sky", "Small Hours", "Paper Lanterns").map { PreviewData.imageRef(it) },
    )

/** One track of a playlist the boards draw: with its album's cover, or with none. */
private class PlaylistTrack(
    val title: String,
    val artist: String,
    val album: String,
    val durationMs: ULong,
    val withCover: Boolean,
)

/** The tracks of "Rainy Sunday", which have no cover. */
private val rainySundayTracks =
    listOf(
        Triple("Window Seat", "Pia Lund" to "Quiet Rooms", 250),
        Triple("Kettle Song", "Pia Lund" to "Quiet Rooms", 200),
        Triple("Rain Study No. 1", "Oskar Hale" to "Rain Study", 345),
        Triple("Rain Study No. 2", "Oskar Hale" to "Rain Study", 290),
        Triple("Field Note", "Dena Roe" to "Field Notes", 175),
        Triple("Long Corridor", "Pia Lund" to "Quiet Rooms", 365),
        Triple("Wet Pavement", "Oskar Hale" to "Rain Study", 215),
        Triple("Lamp Room", "Dena Roe" to "Field Notes", 265),
        Triple("Sunday Radio", "Dena Roe" to "Field Notes", 195),
        Triple("Cold Tea", "Pia Lund" to "Quiet Rooms", 220),
        Triple("Grey Light", "Oskar Hale" to "Rain Study", 240),
        Triple("Last Bus", "Dena Roe" to "Field Notes", 230),
    ).map { (title, byAndOn, seconds) ->
        PlaylistTrack(title, byAndOn.first, byAndOn.second, seconds.toULong() * 1_000uL, withCover = false)
    }

/** Window Seat, 4:10, which the boards play under the playlist whose tracks have no cover. */
private val playingWindowSeat =
    PlayerStaging(
        elapsedSeconds = 102,
        held = listOf(BridgeTrackSpan(0.0, 0.6)),
        durationSeconds = 250,
        track =
            NowPlaying(
                trackId = "window-seat",
                display =
                    BridgeNowPlayingDisplay.Library(
                        BridgeListedTrack(
                            trackId = "window-seat",
                            display =
                                BridgeTrackDisplay(
                                    title = "Window Seat",
                                    artistLine = creditLineNamed("Pia Lund"),
                                    albumId = "quiet-rooms",
                                    releaseId = "quiet-rooms-release",
                                    albumTitle = "Quiet Rooms",
                                    coverImage = null,
                                ),
                            durationClock = BridgeDurationClock(negative = false, hours = null, minutes = 0u, seconds = 0u),
                            durationMs = 0uL,
                            rating = BridgeTrackRating.Hidden,
                        ),
                    ),
                sidePausePrompt = null,
            ),
    )
