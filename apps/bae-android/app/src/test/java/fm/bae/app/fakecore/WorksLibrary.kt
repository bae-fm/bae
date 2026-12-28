package fm.bae.app.fakecore

import fm.bae.app.BaeLogger
import fm.bae.app.BridgeFixtures
import fm.bae.app.FIRST_PART
import fm.bae.app.LAST_COMPOSER
import fm.bae.app.OTHER_SUITE_ALBUM
import fm.bae.app.PARTS_COMPOSER
import fm.bae.app.RUN_LIBRARY
import fm.bae.app.SECOND_PART
import fm.bae.app.SUITE
import fm.bae.app.SUITE_ALBUM
import fm.bae.app.UNLISTED_WORK
import fm.bae.app.WORKS_PLAYLIST
import fm.bae.app.creditLineNamed
import fm.bae.app.suiteTrack
import fm.bae.app.ui.PreviewData
import uniffi.bae_bridge_albums.BridgeAlbumsList
import uniffi.bae_bridge_albums.BridgeCreditsSection
import uniffi.bae_bridge_albums.BridgeDetailsWork
import uniffi.bae_bridge_albums.BridgeTrack
import uniffi.bae_bridge_albums.BridgeTrackCredits
import uniffi.bae_bridge_albums.BridgeWorksHeading
import uniffi.bae_bridge_people.BridgePersonWork
import uniffi.bae_bridge_people.BridgeWorkSections
import uniffi.bae_bridge_playlists.BridgeSharing
import uniffi.bae_bridge_shared.BridgeAlbum
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgeSyncTone
import uniffi.bae_bridge_shared.BridgeWorkPage
import uniffi.bae_bridge_shared.BridgeWorkSummary

/** A composer's suite, its parts and two performances, in the library used by the work page tests. */
internal object WorksLibrary {
    private const val SUITE_ID = "works-suite"
    private const val DAWN_ID = "works-dawn"
    private const val DUSK_ID = "works-dusk"
    const val ALBUM_ID = "works-album"
    const val RELEASE_ID = "rel-$ALBUM_ID"
    private const val OTHER_ALBUM_ID = "works-album-other"

    fun trackId(number: Int) = trackId(ALBUM_ID, number)

    private fun trackId(
        albumId: String,
        number: Int,
    ) = "$albumId-track-$number"

    private fun tracks(album: BridgeAlbum) =
        (1..6).map { number -> PreviewData.track(trackId(album.id, number), suiteTrack(album.title, number), number) }

    private fun work(
        id: String,
        title: String,
    ): BridgeWorkSummary = BridgeFixtures.workSummary(id, title).copy(composerNames = PARTS_COMPOSER)

    fun device() = FakeCoreState(listOf(BridgeFixtures.library("works-library", RUN_LIBRARY))) { _, line -> handle(line) }

    private fun handle(line: AnswerLine): FakeAppHandle {
        val first = album(ALBUM_ID, SUITE_ALBUM)
        val second = album(OTHER_ALBUM_ID, OTHER_SUITE_ALBUM)
        val albums = listOf(second, first)
        val tracks = albums.associateWith(::tracks)
        val recordings = listOf(first, second).flatMap { album -> tracks.getValue(album).map { track(album, it.id, it.title) } }
        val releaseRows = listOf(first, second).map { BridgeFixtures.workRelease(it.primaryReleaseId, it.id, it.title) }
        val suite = work(SUITE_ID, SUITE)
        val dawn = work(DAWN_ID, FIRST_PART)
        val dusk = work(DUSK_ID, SECOND_PART)
        val parts = listOf(dawn, dusk)
        val more = listOf("Kettle Study", "Orchard Study", "Paper Study", "Salt Study", UNLISTED_WORK)
        val moreWorks = more.mapIndexed { index, title -> work("works-extra-$index", title) }
        val composerWorks = listOf(suite) + parts + moreWorks
        val workRows =
            composerWorks.mapIndexed { index, summary ->
                val part = summary in parts
                BridgePersonWork(index.toLong(), summary, part, if (part) SUITE_ID else summary.workId)
            }
        val composer = BrowseLibrary.personHead(PARTS_COMPOSER)
        // The suite with its two parts, then four of the five other works.
        val section = PeopleLibrary.workSection(workRows, shown = 7)
        val composerPage = PersonPageModel(composer, mutableListOf(section))
        val otherComposers = (1..19).map { "Composer %02d".format(it) } + LAST_COMPOSER
        val composerRows = (listOf(PARTS_COMPOSER) + otherComposers).map { BridgeFixtures.composerSummary(BrowseLibrary.personId(it), it) }
        val workTracks =
            mapOf(
                SUITE_ID to recordings,
                DAWN_ID to recordings.filterIndexed { index, _ -> index % 2 == 0 },
                DUSK_ID to recordings.filterIndexed { index, _ -> index % 2 == 1 },
            )
        val tracksById = recordings.associateBy(BridgeListedTrack::trackId)
        val player = FakePlayer(line, tracksById, BaeLogger("bae.FakePlayer")::warning)
        val handle =
            FakeAppHandle(
                line,
                albumList = FakeAlbumList(albums, line = line),
                albumModels = tracks.entries.associate { (album, rows) -> album.id to model(album, rows) },
                albumLists = { if (it is BridgeAlbumsList.Composers) FakeComposerList(line, composerRows) else null },
                workHeads = (listOf(suite) + parts).associateBy { it.workId },
                workParts = mapOf(SUITE_ID to parts),
                workReleases = workTracks.keys.associateWith { releaseRows },
                workTracks = workTracks,
                workSections =
                    workTracks.mapValues { (id, rows) ->
                        BridgeWorkSections(if (id == SUITE_ID) 2uL else 0uL, releaseRows.size.toULong(), rows.size.toULong())
                    },
                playback = player,
                playlists =
                    FakePlaylistLibrary(
                        line,
                        listOf(PlaylistFixture("works-playlist", WORKS_PLAYLIST, BridgeSharing.PRIVATE, emptyList())),
                        tracksById,
                        player,
                    ),
            )
        handle.people().providePersonPages { PersonPages(line, mapOf(composer.personId to composerPage)) }
        handle.syncStatus.deliver(BridgeFixtures.syncStatus("core.sync.synced", BridgeSyncTone.SUCCESS))
        return FakeCoreState.withStartValues(handle)
    }

    private fun album(
        id: String,
        title: String,
    ): BridgeAlbum = BridgeFixtures.album(id, title).copy(artistLine = creditLineNamed("The Lamp Menders"))

    private fun track(
        album: BridgeAlbum,
        id: String,
        title: String,
    ): BridgeListedTrack {
        val track = BridgeFixtures.trackSearchResult(id, album.primaryReleaseId, album.id)
        return track.copy(
            display = track.display.copy(title = title, artistLine = album.artistLine, albumTitle = album.title),
        )
    }

    private fun model(
        album: BridgeAlbum,
        tracks: List<BridgeTrack>,
    ): AlbumPageModel {
        val credits =
            tracks
                .mapIndexed { index, track ->
                    val part =
                        if (index % 2 == 0) {
                            BridgeDetailsWork(DAWN_ID, FIRST_PART, 0u, BridgeWorkPage.Held(SUITE_ID), null, null)
                        } else {
                            BridgeDetailsWork(DUSK_ID, SECOND_PART, 0u, BridgeWorkPage.Held(SUITE_ID), null, null)
                        }
                    track.id to
                        BridgeTrackCredits(
                            track.id,
                            track.title,
                            track.positionText,
                            listOf(BridgeCreditsSection.Works(BridgeWorksHeading.WORK, listOf(part))),
                        )
                }.toMap()
        return AlbumPageModel(
            album,
            listOf(
                ModelRelease(
                    BridgeFixtures.release(album.primaryReleaseId, album.id),
                    listOf(PreviewData.trackGroup(tracks)),
                    credits = credits,
                ),
            ),
        )
    }
}
