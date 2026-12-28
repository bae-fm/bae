package fm.bae.app.playback

import android.net.Uri
import android.os.Bundle
import androidx.media3.common.MediaItem
import androidx.media3.session.MediaSession
import androidx.media3.session.SessionError
import androidx.media3.session.SessionResult
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.BugReports
import fm.bae.app.fakecore.FakeAlbumList
import fm.bae.app.fakecore.FakeAppHandle
import fm.bae.app.plainCreditText
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import uniffi.bae_bridge_search.BridgeTopPlayable
import java.util.concurrent.TimeUnit

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class BaeLibrarySessionCallbackTest {
    @Test
    fun legacyGetChildrenEstablishesInterestBeforeOpeningAView() {
        val handle = FakeAppHandle(albumList = FakeAlbumList(albums(25), deliverImmediately = false))
        val tree = tree(handle)
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Unconfined)
        val request =
            BaeLibrarySessionCallback(
                tree,
                grants(),
                scope,
            ) { "not found: $it" }.getChildren(controller(), BrowseId.Albums.mediaId, 0, 20, null)

        assertFalse(request.isDone)
        assertTrue(handle.albumList.pages.isEmpty())
        handle.albumList.emitCount()
        handle.albumList.pages
            .single()
            .deliver()

        assertEquals(SessionResult.RESULT_SUCCESS, request.get(1, TimeUnit.SECONDS).resultCode)
        assertEquals(
            0..19,
            handle.albumList.pages
                .single()
                .places,
        )
        tree.close()
        scope.cancel()
    }

    @Test
    fun repeatedGetChildrenCoalescesOneParentCollection() {
        val handle = FakeAppHandle(albumList = FakeAlbumList(albums(5)))
        val tree = tree(handle)
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Unconfined)
        val callback = BaeLibrarySessionCallback(tree, grants(), scope) { "not found: $it" }
        val browser = controller()

        repeat(2) {
            assertEquals(
                SessionResult.RESULT_SUCCESS,
                callback
                    .getChildren(browser, BrowseId.Albums.mediaId, 0, 20, null)
                    .get(1, TimeUnit.SECONDS)
                    .resultCode,
            )
        }

        assertEquals(1, handle.albumList.counts.size)
        assertEquals(1, handle.albumList.pages.size)
        tree.close()
        scope.cancel()
    }

    /** A failed read is an I/O error for the car, not an unknown one. */
    @Test
    fun aFailedReadIsAnIoError() {
        val handle = FakeAppHandle(albumList = FakeAlbumList(albums(5), windowFailure = queryFailure()))
        val tree = tree(handle)
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Unconfined)

        val result =
            BaeLibrarySessionCallback(tree, grants(), scope) { "not found: $it" }
                .getChildren(controller(), BrowseId.Albums.mediaId, 0, 20, null)
                .get(1, TimeUnit.SECONDS)

        assertEquals(SessionError.ERROR_IO, result.resultCode)
        tree.close()
        scope.cancel()
    }

    @Test
    fun databaseSnapshotNotifiesAndTheFollowingReadUsesIt() {
        val handle = FakeAppHandle(albumList = FakeAlbumList(listOf(BridgeFixtures.album(id = "album-old"))))
        val notifications = mutableListOf<Pair<String, Int>>()
        val tree = tree(handle) { parent, count -> notifications += parent to count }
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Unconfined)
        val callback = BaeLibrarySessionCallback(tree, grants(), scope) { "not found: $it" }
        val browser = controller()
        callback.getChildren(browser, BrowseId.Albums.mediaId, 0, 20, null).get(1, TimeUnit.SECONDS)

        handle.albumList.albums = listOf(BridgeFixtures.album(id = "album-new"))
        handle.albumList.changed()
        val result = callback.getChildren(browser, BrowseId.Albums.mediaId, 0, 20, null).get(1, TimeUnit.SECONDS)

        // The fake delivers its count again with each change; the page's new rows tell the car too.
        assertEquals(
            listOf(BrowseId.Albums.mediaId to 1, BrowseId.Albums.mediaId to UNKNOWN_CHILD_COUNT),
            notifications,
        )
        assertEquals(BrowseId.Album("album-new").mediaId, result.value!!.single().mediaId)
        tree.close()
        scope.cancel()
    }

    /** A library that closed isn't available: that, not a failure, is what the car hears. */
    @Test
    fun aClosedLibraryIsNotAvailable() {
        val tree = tree(FakeAppHandle())
        tree.close()
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Unconfined)

        val result =
            BaeLibrarySessionCallback(tree, grants(), scope) { "not found: $it" }
                .getChildren(controller(), BrowseId.Albums.mediaId, 0, 20, null)
                .get(1, TimeUnit.SECONDS)

        assertEquals(SessionError.ERROR_INVALID_STATE, result.resultCode)
        scope.cancel()
    }

    @Test
    fun aSpokenQueryMatchingNothingIsNotFound() {
        val handle = FakeAppHandle(searchResults = { BridgeFixtures.searchResults() })
        val tree = tree(handle)
        val callback = BaeLibrarySessionCallback(tree, grants(), CoroutineScope(Dispatchers.Unconfined)) { "not found: $it" }

        val request = runBlocking { callback.resolve(listOf(spoken("a song this library lacks"))) }

        assertEquals(PlayRequest.NotFound("a song this library lacks"), request)
        tree.close()
    }

    @Test
    fun aSpokenQueryResolvesToTheTopTrack() {
        val handle =
            FakeAppHandle(searchTopPlayable = { BridgeTopPlayable(releaseId = "rel-1", trackId = "trk-1") })
        val tree = tree(handle)
        val callback = BaeLibrarySessionCallback(tree, grants(), CoroutineScope(Dispatchers.Unconfined)) { "not found: $it" }

        val request = runBlocking { callback.resolve(listOf(spoken("Track Title"))) }

        assertEquals(
            listOf(BrowseId.Track("rel-1", "trk-1").mediaId),
            (request as PlayRequest.Tracks).items.map { it.mediaId },
        )
        tree.close()
    }

    @Test
    fun anItemThatIsNotATrackIsNotPlayable() {
        val tree = tree(FakeAppHandle())
        val callback = BaeLibrarySessionCallback(tree, grants(), CoroutineScope(Dispatchers.Unconfined)) { "not found: $it" }
        val album = MediaItem.Builder().setMediaId(BrowseId.Album("album-1").mediaId).build()

        val request = runBlocking { callback.resolve(listOf(album)) }

        assertEquals(PlayRequest.NotPlayable(BrowseId.Album("album-1").mediaId), request)
        tree.close()
    }

    private fun spoken(query: String): MediaItem =
        MediaItem
            .Builder()
            .setRequestMetadata(
                MediaItem.RequestMetadata
                    .Builder()
                    .setSearchQuery(query)
                    .build(),
            ).build()

    private fun tree(
        handle: FakeAppHandle,
        changed: (String, Int) -> Unit = { _, _ -> },
    ): LibraryBrowseTree<MediaSession.ControllerInfo> =
        LibraryBrowseTree(
            handle,
            BugReports(),
            { BrowseLabels("Library", "Albums", "Composers") },
            BrowseNodeFactory({ Uri.parse("content://test/cover/${it.id}") }, ::plainCreditText),
            onChildrenChanged = changed,
        )

    private fun grants() = ArtworkReadGrants(RuntimeEnvironment.getApplication())

    private fun controller(): MediaSession.ControllerInfo =
        MediaSession.ControllerInfo.createTestOnlyControllerInfo(
            "fm.bae.test",
            1000,
            1,
            1,
            1,
            true,
            Bundle.EMPTY,
        )

    private fun albums(count: Int) = List(count) { BridgeFixtures.album(id = "album-%04d".format(it)) }

    private fun queryFailure() =
        uniffi.bae_bridge_shared.BridgeException.Diagnostic(
            uniffi.bae_bridge_shared.BridgeErrorCategory.Database,
            "query failed",
        )
}
