package fm.bae.app.ui.library

import android.app.Application
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.ui.test.IdlingResource
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.CoreAnswered
import fm.bae.app.CoreWaits
import fm.bae.app.LocalBugReports
import fm.bae.app.LocalCoreWaits
import fm.bae.app.activity.LibraryDestinationScreen
import fm.bae.app.activity.LibraryNavigator
import fm.bae.app.data.ImageStore
import fm.bae.app.data.LocalImageStore
import fm.bae.app.openTestLibrary
import fm.bae.app.playback.FakeAppHandle
import fm.bae.app.playback.FakeDetailRead
import fm.bae.app.playback.FakePlaylistCountSubscription
import fm.bae.app.playback.FakePlaylists
import fm.bae.app.session.LibraryListing
import fm.bae.app.ui.SessionActions
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.navigation.LibraryDestination
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.MutableStateFlow
import org.junit.After
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_playlists.BridgeCanCreatePlaylist
import uniffi.bae_bridge_playlists.BridgePlaylistEntriesSnapshot
import uniffi.bae_bridge_playlists.BridgePlaylistEntryRow
import uniffi.bae_bridge_playlists.BridgePlaylistHead
import uniffi.bae_bridge_playlists.BridgePlaylistHeadSnapshot
import uniffi.bae_bridge_playlists.BridgePlaylistListRow
import uniffi.bae_bridge_playlists.BridgePlaylists
import uniffi.bae_bridge_playlists.CanCreatePlaylistSubscription
import uniffi.bae_bridge_playlists.PlaylistCountSubscription
import uniffi.bae_bridge_playlists.PlaylistEntriesSubscription
import uniffi.bae_bridge_playlists.PlaylistHeadSubscription
import uniffi.bae_bridge_playlists.PlaylistsSubscription
import uniffi.bae_bridge_shared.BridgeException
import java.util.concurrent.ConcurrentLinkedQueue
import java.util.concurrent.Executors
import uniffi.bae_bridge_playlists.NoHandle as PlaylistsNoHandle

/**
 * The compose rule's idle wait covers core's answers: after a tap opens a playlist from the Playlists page, the wait
 * returns once the page's reads have answered, with no wait of the test's own. Core answers on a thread of its own, and only while the test waits, so an answer the wait missed
 * would never reach the screen before the test reads it.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class, qualifiers = "w411dp-h914dp")
class PlaylistOpensSettledTest {
    @get:Rule
    val compose = createComposeRule()

    private val core = HeldCore()
    private val handle = CoreThreadHandle(core)
    private val waits = CoreWaits()

    @After
    fun stopCore() = core.close()

    @Test
    fun aTappedPlaylistOpensWithItsEntriesOnceTheAppSettles() {
        showPlaylists()

        compose.onNodeWithText("Late night").performClick()
        compose.waitForIdle()

        compose.onNodeWithText("Two Lamps above Brindle Cut").assertIsDisplayed()
        compose.onNodeWithText("Footpath past the Tile Kiln").assertIsDisplayed()
    }

    /** The library's Playlists page, as the person reaches it, with the app's navigation over it. */
    private fun showPlaylists() {
        val session = openTestLibrary(handle, waits = waits)
        compose.registerIdlingResource(CoreAnswered(waits))
        compose.registerIdlingResource(core.answersWhileWaited)
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(
                    LocalImageStore provides ImageStore.unresolved(),
                    LocalBugReports provides session.bugs,
                    LocalCoreWaits provides waits,
                ) {
                    val navigator = remember { LibraryNavigator().apply { push(LibraryDestination.Playlists) } }
                    val top = checkNotNull(navigator.top)
                    LibraryDestinationScreen(
                        session = session,
                        destination = top.destination,
                        libraries = MutableStateFlow(LibraryListing.Unlisted),
                        onBack = { navigator.pop() },
                        backLabel = "Back to library",
                        onPush = navigator::push,
                        actions = noActions,
                    )
                }
            }
        }
        compose.onNodeWithText("Late night").assertIsDisplayed()
    }

    /**
     * Core for the fake handle: each answer runs on a thread of its own, and only once the test waits for the app to
     * settle, which [answersWhileWaited] hears of. Until then core holds it, as a busy core would.
     */
    private class HeldCore : AutoCloseable {
        private val thread = Executors.newSingleThreadExecutor()
        private val held = ConcurrentLinkedQueue<() -> Unit>()

        /** Sends each held answer to core's thread whenever the compose rule asks whether the app is idle. */
        val answersWhileWaited =
            object : IdlingResource {
                override val isIdleNow: Boolean
                    get() {
                        generateSequence { held.poll() }.forEach { answer -> thread.execute(answer) }
                        return true
                    }
            }

        /** Run [answer] on core's thread once the test waits. */
        fun later(answer: () -> Unit) {
            held += answer
        }

        override fun close() {
            thread.shutdownNow()
        }
    }

    /** The playlist "Late night" and its two entries, each answered by [core]. */
    private class CoreThreadHandle(
        private val core: HeldCore,
    ) : FakeAppHandle() {
        private val head = BridgeFixtures.playlistHead(BridgeFixtures.playlistSummary(id = "playlist-1", name = "Late night"))
        private val entries =
            listOf(
                BridgeFixtures.playlistEntry("position-1", "Two Lamps above Brindle Cut", canMoveDown = true),
                BridgeFixtures.playlistEntry("position-2", "Footpath past the Tile Kiln", canMoveUp = true),
            )

        private val playlists =
            object : FakePlaylists() {
                override fun subscribePlaylists(): PlaylistsSubscription {
                    val answers = Channel<List<BridgePlaylistListRow>>(Channel.UNLIMITED)
                    core.later { answers.trySend(listOf(BridgePlaylistListRow(head.summary.card, head.summary.yours))) }
                    return object : PlaylistsSubscription(PlaylistsNoHandle) {
                        override suspend fun next(): List<BridgePlaylistListRow> = answers.receive()

                        override suspend fun cancel() {
                            answers.close(BridgeException.Cancelled())
                        }

                        override fun close() {
                            answers.close(BridgeException.Cancelled())
                        }
                    }
                }

                override fun subscribePlaylistCount(own: Boolean): PlaylistCountSubscription {
                    val answers = Channel<ULong>(Channel.UNLIMITED)
                    core.later { answers.trySend(1uL) }
                    return FakePlaylistCountSubscription(answers)
                }

                override fun subscribeCanCreatePlaylist(): CanCreatePlaylistSubscription {
                    val answers = Channel<BridgeCanCreatePlaylist>(Channel.UNLIMITED)
                    core.later { answers.trySend(BridgeCanCreatePlaylist(canCreate = true)) }
                    return object : CanCreatePlaylistSubscription(PlaylistsNoHandle) {
                        override suspend fun next(): BridgeCanCreatePlaylist = answers.receive()

                        override suspend fun cancel() {
                            answers.close(BridgeException.Cancelled())
                        }

                        override fun close() {
                            answers.close(BridgeException.Cancelled())
                        }
                    }
                }

                override fun subscribePlaylistHead(): PlaylistHeadSubscription {
                    val read = FakeDetailRead<String, BridgePlaylistHead> { id -> head.takeIf { it.summary.card.id == id } }
                    return object : PlaylistHeadSubscription(PlaylistsNoHandle) {
                        override fun setId(id: String) = core.later { read.setId(id) }

                        override suspend fun next(): BridgePlaylistHeadSnapshot =
                            read.next().let { (id, value) -> BridgePlaylistHeadSnapshot(id, value) }

                        override suspend fun cancel() = read.cancel()

                        override fun close() = read.cancel()
                    }
                }

                override fun subscribePlaylistEntries(): PlaylistEntriesSubscription {
                    val read = FakeDetailRead<String, List<BridgePlaylistEntryRow>> { id -> entries.takeIf { head.summary.card.id == id } }
                    return object : PlaylistEntriesSubscription(PlaylistsNoHandle) {
                        override fun setId(id: String) = core.later { read.setId(id) }

                        override suspend fun next(): BridgePlaylistEntriesSnapshot =
                            read.next().let { (id, value) -> BridgePlaylistEntriesSnapshot(id, value) }

                        override suspend fun cancel() = read.cancel()

                        override fun close() = read.cancel()
                    }
                }
            }

        override fun playlists(): BridgePlaylists = playlists
    }

    private val noActions =
        SessionActions(
            oauthProviders = null,
            switchLibrary = {},
            resetDevice = {},
            restoreFromCode = {},
            leaveLibrary = {},
            reloadLibraries = {},
        )
}
