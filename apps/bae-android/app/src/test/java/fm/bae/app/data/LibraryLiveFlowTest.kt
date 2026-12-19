package fm.bae.app.data

import fm.bae.app.BridgeFixtures
import fm.bae.app.fakecore.FakeAppHandle
import fm.bae.screensubscription.UnansweredReads
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import uniffi.bae_bridge_albums.BridgeAlbumDetailRequest
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException

@OptIn(ExperimentalCoroutinesApi::class)
class LibraryLiveFlowTest {
    /** A detail pane's values reach it on the main thread, which here runs each at once. */
    @Before
    fun setUp() = Dispatchers.setMain(Dispatchers.Unconfined)

    @After
    fun tearDown() = Dispatchers.resetMain()

    @Test
    fun a_detail_pane_moves_its_one_read_while_it_shows_and_closes_it_when_it_goes() =
        runBlocking {
            val handle =
                FakeAppHandle(
                    albumDetails =
                        listOf("album-1", "album-2", "album-3").associateWith {
                            BridgeFixtures.albumDetail(BridgeFixtures.album(it))
                        },
                )
            val scope = CoroutineScope(SupervisorJob() + Dispatchers.Unconfined)
            val store = LibraryQueryStores(Library(handle), scope).albumChoices

            store.activate(request("album-1"))
            store.activate(request("album-2"))
            assertEquals(
                "rel-album-2",
                store.state.value
                    .shownFor(request("album-2"))
                    .answer
                    ?.value
                    ?.releases
                    ?.first()
                    ?.id,
            )
            val first = handle.albumChoicesSubscriptions.single().read
            assertEquals(listOf(request("album-1"), request("album-2")), first.requestedIds)

            store.deactivate(request("album-1"))
            assertTrue("an album no longer shown leaves the read alone", !first.cancelled)
            store.deactivate(request("album-2"))
            assertTrue("the pane's read ends when the pane goes", first.cancelled)

            store.activate(request("album-3"))
            assertEquals(2, handle.albumChoicesSubscriptions.size)
            val second = handle.albumChoicesSubscriptions.last().read
            assertEquals(listOf(request("album-3")), second.requestedIds)
            assertEquals(
                "rel-album-3",
                store.state.value
                    .shownFor(request("album-3"))
                    .answer
                    ?.value
                    ?.releases
                    ?.first()
                    ?.id,
            )
            scope.cancel()
        }

    /** Choosing another release of the album shown keeps the album drawn until the new release's value arrives. */
    @Test
    fun another_release_of_the_album_shown_keeps_its_value_while_the_read_moves() =
        runBlocking {
            val handle =
                FakeAppHandle(albumDetails = mapOf("album-1" to BridgeFixtures.albumDetail(BridgeFixtures.album("album-1"))))
            val scope = CoroutineScope(SupervisorJob() + Dispatchers.Unconfined)
            val store = LibraryQueryStores(Library(handle), scope).albumChoices
            store.activate(request("album-1"))
            val shown = mutableListOf<String?>()
            val watching =
                scope.launch {
                    store.state.collect {
                        shown +=
                            it
                                .shownFor(request("album-1"))
                                .answer
                                ?.value
                                ?.releases
                                ?.first()
                                ?.id
                    }
                }

            store.activate(request("album-1", chosenReleaseId = "rel-2"))
            watching.cancel()
            assertEquals("the page never empties between releases", listOf("rel-album-1"), shown.distinct())
            store.deactivate(request("album-1"))
            assertTrue(
                "the album's read ends whichever release it shows",
                handle.albumChoicesSubscriptions
                    .single()
                    .read.cancelled,
            )
            scope.cancel()
        }

    /** A page that shows another item draws none of the item the read still answers for. */
    @Test
    fun the_read_answers_only_for_the_item_it_reads() =
        runBlocking {
            val scope = CoroutineScope(SupervisorJob() + Dispatchers.Unconfined)
            val read = HeldDetailRead()
            val store = DetailQueryStore(scope, { read })

            store.activate("album-1")
            read.answer("album-1")

            assertEquals(
                "detail of album-1",
                store.state.value
                    .shownFor("album-1")
                    .answer,
            )
            assertEquals(LiveQueryState.Waiting, store.state.value.shownFor("album-2"))
            store.deactivate("album-1")
            assertEquals(
                "a read that ended keeps its item's answer",
                "detail of album-1",
                store.state.value
                    .shownFor("album-1")
                    .answer,
            )
            store.cancel()
            assertEquals(LiveQueryState.Waiting, store.state.value.shownFor("album-1"))
            scope.cancel()
        }

    /** A failed read replaces the album the pane shows, and the read's next value replaces the failure. */
    @Test
    fun a_failed_read_replaces_the_album_until_the_read_answers_again() =
        runBlocking {
            val handle =
                FakeAppHandle(albumDetails = mapOf("album-1" to BridgeFixtures.albumDetail(BridgeFixtures.album("album-1"))))
            val scope = CoroutineScope(SupervisorJob() + Dispatchers.Unconfined)
            val store = LibraryQueryStores(Library(handle), scope).albumChoices
            store.activate(request("album-1"))
            val read = handle.albumChoicesSubscriptions.single().read
            val failure = BridgeException.Diagnostic(BridgeErrorCategory.Database, "read failed")

            read.fail(failure)
            assertEquals(LiveQueryState.Failed(failure), store.state.value.shownFor(request("album-1")))

            read.setId(request("album-1"))
            assertEquals(
                "rel-album-1",
                store.state.value
                    .shownFor(request("album-1"))
                    .answer
                    ?.value
                    ?.releases
                    ?.first()
                    ?.id,
            )
            scope.cancel()
        }

    /**
     * In a debug build's scope, a detail read waits for an answer from each request until the value of the request it
     * shows now arrives: a value of the request it showed before answers nothing.
     */
    @Test
    fun a_moved_read_waits_for_the_value_of_the_request_it_shows() =
        runBlocking {
            val reads = UnansweredReads()
            val scope = CoroutineScope(SupervisorJob() + Dispatchers.Unconfined + reads)
            val read = HeldDetailRead()
            val store = DetailQueryStore(scope, { read }) { a, b -> a.substringBefore('/') == b.substringBefore('/') }

            store.activate("album-1/release-1")
            assertEquals("the new read waits for the value of its request", 1, reads.count)
            read.answer("album-1/release-1")
            assertEquals(0, reads.count)

            store.activate("album-1/release-2")
            assertEquals("the moved read waits for its new request", 1, reads.count)
            read.answer("album-1/release-1")
            assertEquals("the last request's value answers nothing", 1, reads.count)
            read.answer("album-1/release-2")
            assertEquals(0, reads.count)

            store.activate("album-1/release-3")
            store.deactivate("album-1/release-3")
            assertEquals("an ended read waits for nothing", 0, reads.count)
            scope.cancel()
        }

    /** A detail read whose each value the test sends. */
    private class HeldDetailRead : DetailRead<String, String> {
        private val values = Channel<DetailDelivery<String, String>>(Channel.UNLIMITED)

        fun answer(id: String) {
            values.trySend(DetailDelivery(id, "detail of $id"))
        }

        override fun setId(id: String) = Unit

        override suspend fun next(): DetailDelivery<String, String> = values.receive()

        override suspend fun cancel() {
            values.close(BridgeException.Cancelled())
        }

        override fun release() {
            values.close(BridgeException.Cancelled())
        }
    }

    private fun request(
        albumId: String,
        chosenReleaseId: String? = null,
    ) = BridgeAlbumDetailRequest(albumId = albumId, chosenReleaseId = chosenReleaseId, trackId = null)
}
