package fm.bae.app.fakecore

import fm.bae.app.BridgeFixtures
import fm.bae.app.RUN_LIBRARY
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.creditLineNamed
import fm.bae.app.twelveDiscTrack
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.albumdetail.AlbumPage
import uniffi.bae_bridge.BridgeDay
import uniffi.bae_bridge.BridgeHistoryMember
import uniffi.bae_bridge.BridgeHistoryPlay
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryState
import uniffi.bae_bridge_settings.BridgeMembersView
import uniffi.bae_bridge_settings.BridgeMembership
import uniffi.bae_bridge_shared.BridgeAlbum
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgeMemberRef
import uniffi.bae_bridge_shared.BridgeSideHeading
import java.time.Instant
import java.util.TimeZone

/**
 * What a fake core answers for a device, as the bridge's own records: the libraries the device lists and, for the
 * library the app opens, the handle that answers its reads. [openLibrary] makes a handle for each open, with its
 * first values in place, whose reads and calls owe their answers to the line it is given.
 */
internal class FakeCoreState(
    val libraries: List<BridgeLibrary>,
    val openLibrary: (libraryId: String, line: AnswerLine) -> FakeAppHandle,
) {
    companion object {
        /** A device with the run library alone, which has no storage. */
        fun runLibrary(plays: List<BridgeHistoryPlay> = emptyList()): FakeCoreState =
            FakeCoreState(listOf(deviceLibrary("run-library", RUN_LIBRARY))) { _, line -> openedHandle(runAlbums(), line, plays) }

        /**
         * A device with the library of the browse and search tests ([BrowseLibrary]): twelve albums by three artists
         * and three works by two composers.
         */
        fun browseLibrary(): FakeCoreState =
            FakeCoreState(listOf(deviceLibrary("run-library", RUN_LIBRARY))) { _, line -> withStartValues(BrowseLibrary.handle(line)) }

        /** The library the device lists under [id]: a library that opens, stored on the device alone. */
        fun deviceLibrary(
            id: String,
            name: String,
        ): BridgeLibrary =
            BridgeFixtures
                .library(id, name)
                .copy(state = BridgeLibraryState.Openable(null))

        /**
         * A handle over [albums], each shown by its page, with the values an open library's start waits for and the
         * sync reads of a library that has synced.
         */
        fun openedHandle(
            albums: List<AlbumPage>,
            line: AnswerLine,
            plays: List<BridgeHistoryPlay> = emptyList(),
        ): FakeAppHandle {
            val player = FakePlayer(line)
            val handle =
                FakeAppHandle(
                    line,
                    albumList = FakeAlbumList(albums.map { it.album }, line = line),
                    albumDetails = albums.associateBy { it.album.id },
                    playback = player,
                    playlists = FakePlaylistLibrary(line, listOf(RunLibrary.longPlaylist(), RunLibrary.shortPlaylist()), player),
                    history =
                        FakeHistory(
                            line,
                            plays,
                            listOf(BridgeHistoryMember(member = MEMBER.member, name = MEMBER.name, chosen = false)),
                        ),
                )
            handle.settings.membersView = BridgeMembersView(own = PreviewData.person(), others = emptyList(), members = 1uL, devices = 1uL)
            handle.settings.membership = BridgeMembership(members = listOf(PreviewData.member()), selfIsAdmin = true)
            return withStartValues(handle)
        }

        /** [handle] with the values an open library's start waits for and the sync reads of a library that has synced. */
        fun withStartValues(handle: FakeAppHandle): FakeAppHandle {
            handle.settings.config.deliver(BridgeFixtures.config())
            handle.settings.recordedStorage.deliver(BridgeFixtures.recordedStorage())
            handle.downloadCounts.pulls.deliver(BridgeFixtures.downloadCounts())
            handle.unmeteredOnly.pulls.deliver(false)
            return handle
        }

        /** The person whose plays History lists. */
        val MEMBER = BridgeFixtures.person1

        /** The moment the app's clock reads in a run over the fake core, in Unix epoch milliseconds. */
        const val NOW_MS = 1_781_524_800_000L

        /** A play of [track] that began at [NOW_MS], the newest of its day. */
        fun play(track: BridgeListedTrack): BridgeHistoryPlay {
            val day = Instant.ofEpochMilli(NOW_MS).atZone(TimeZone.getDefault().toZoneId()).toLocalDate()
            return BridgeHistoryPlay(
                id = "play-1",
                track = track,
                startedAt = NOW_MS,
                playedOn = BridgeDay(day.year, day.monthValue.toUByte(), day.dayOfMonth.toUByte()),
                opensDay = true,
                member = MEMBER,
            )
        }

        /**
         * The run's library: the album of twelve discs, 147 tracks in all, each title 19 characters long, which
         * [fm.bae.app.runFixture] writes into core.
         */
        private fun runAlbums(): List<AlbumPage> {
            val album: BridgeAlbum =
                BridgeFixtures
                    .album(RunLibrary.ALBUM_ID, TWELVE_DISC_ALBUM)
                    .copy(artistLine = creditLineNamed("Artist"))
            val groups =
                RunLibrary.DISCS.mapIndexed { disc, count ->
                    PreviewData
                        .trackGroup(
                            (1..count).map { number ->
                                PreviewData.track(RunLibrary.trackId(disc + 1, number), twelveDiscTrack(disc + 1, number), number)
                            },
                        ).copy(heading = BridgeSideHeading.Disc((disc + 1).toUInt()))
                }
            return listOf(BridgeFixtures.albumDetail(album, trackGroups = groups))
        }
    }
}
