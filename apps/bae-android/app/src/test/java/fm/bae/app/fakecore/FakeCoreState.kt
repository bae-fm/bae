package fm.bae.app.fakecore

import fm.bae.app.BridgeFixtures
import fm.bae.app.RUN_LIBRARY
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.creditLineNamed
import fm.bae.app.twelveDiscTrack
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.albumdetail.AlbumPage
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryState
import uniffi.bae_bridge_shared.BridgeAlbum
import uniffi.bae_bridge_shared.BridgeSideHeading

/**
 * What a fake core answers for a device, as the bridge's own records: the libraries the device lists and, for the
 * library the app opens, the handle that answers its reads. [openLibrary] makes a handle for each open, with its
 * first values in place.
 */
internal class FakeCoreState(
    val libraries: List<BridgeLibrary>,
    val openLibrary: (libraryId: String) -> FakeAppHandle,
) {
    companion object {
        /** A device with the run library alone, which has no storage. */
        fun runLibrary(): FakeCoreState = FakeCoreState(listOf(deviceLibrary("run-library", RUN_LIBRARY))) { openedHandle(runAlbums()) }

        /**
         * A device with the library of the browse and search tests ([BrowseLibrary]): twelve albums by three artists
         * and three works by two composers.
         */
        fun browseLibrary(): FakeCoreState =
            FakeCoreState(listOf(deviceLibrary("run-library", RUN_LIBRARY))) { withStartValues(BrowseLibrary.handle()) }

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
        fun openedHandle(albums: List<AlbumPage>): FakeAppHandle {
            return withStartValues(
                FakeAppHandle(
                    albumList = FakeAlbumList(albums.map { it.album }),
                    albumDetails = albums.associateBy { it.album.id },
                ),
            )
        }

        /** [handle] with the values an open library's start waits for and the sync reads of a library that has synced. */
        fun withStartValues(handle: FakeAppHandle): FakeAppHandle {
            handle.settings.config.deliver(BridgeFixtures.config())
            handle.settings.recordedStorage.deliver(BridgeFixtures.recordedStorage())
            handle.downloadCounts.pulls.deliver(BridgeFixtures.downloadCounts())
            handle.unmeteredOnly.pulls.deliver(false)
            return handle
        }

        /**
         * The run's library: the album of twelve discs, 147 tracks in all, each title 19 characters long, which
         * [fm.bae.app.runFixture] writes into core.
         */
        private fun runAlbums(): List<AlbumPage> {
            val discs = listOf(16, 14, 13, 14, 10, 9, 13, 13, 11, 10, 11, 13)
            val album: BridgeAlbum =
                BridgeFixtures
                    .album("run-album", TWELVE_DISC_ALBUM)
                    .copy(artistLine = creditLineNamed("Artist"))
            val groups =
                discs.mapIndexed { disc, count ->
                    PreviewData
                        .trackGroup(
                            (1..count).map { number ->
                                PreviewData.track("run-track-${disc + 1}-$number", twelveDiscTrack(disc + 1, number), number)
                            },
                        ).copy(heading = BridgeSideHeading.Disc((disc + 1).toUInt()))
                }
            return listOf(BridgeFixtures.albumDetail(album, trackGroups = groups))
        }
    }
}
