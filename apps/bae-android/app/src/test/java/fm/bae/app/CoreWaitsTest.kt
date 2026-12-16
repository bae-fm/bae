package fm.bae.app

import fm.bae.app.fakecore.FakeAppHandle
import fm.bae.app.fakecore.FakePlaylists
import fm.bae.screensubscription.whileAnswering
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.async
import kotlinx.coroutines.cancelAndJoin
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test
import uniffi.bae_bridge.AppHandle
import uniffi.bae_bridge.BridgeLibraryClosing
import uniffi.bae_bridge.NoHandle
import uniffi.bae_bridge_people.BridgePeople
import uniffi.bae_bridge_playback.BridgePlayback
import uniffi.bae_bridge_playlists.BridgePlaylists
import uniffi.bae_bridge_settings.BridgeSettings
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgePlayOutcome
import kotlin.coroutines.Continuation

/** The counted handle counts each call from its start until it returns to its caller, however it returns. */
class CoreWaitsTest {
    private val waits = CoreWaits()
    private val handle = WaitingHandle()
    private val counted = waits.calls.counting(handle)

    @Test
    fun aSuspendedCallCountsUntilItResumesItsCaller() =
        runBlocking {
            val playing = async(start = CoroutineStart.UNDISPATCHED) { counted.playlistsArea.playPlaylist("playlist-1", null, false) }
            assertEquals(listOf("playPlaylist"), waits.calls.running)
            assertEquals(false, waits.isEmpty)

            handle.outcome.complete(BridgePlayOutcome.Playing)

            assertEquals(BridgePlayOutcome.Playing, playing.await())
            assertEquals(0, waits.calls.count)
        }

    @Test
    fun aCallThatFailsEndsItsCountAndThrowsItsOwnError() {
        val error = assertThrows(BridgeException::class.java) { runBlocking { counted.playlistsArea.deletePlaylist("playlist-1") } }

        assertEquals(handle.failure, error)
        assertEquals(0, waits.calls.count)
    }

    @Test
    fun aCallThatThrowsBeforeItReturnsPassesItsErrorOn() {
        val error = assertThrows(BridgeException::class.java) { counted.closeLibrary(null) }

        assertEquals(handle.failure, error)
        assertEquals(0, waits.calls.count)
    }

    /**
     * A proxy rethrows only the errors its interface declares, and the bindings' interface declares none, so the counted
     * handle runs each call that throws before it returns itself.
     */
    @Test
    fun theCountedHandleRunsEachCallThatThrowsBeforeItReturns() {
        assertEquals(
            "each call the counted handle runs itself",
            setOf(
                "closeLibrary",
                "subscribeListCount",
                "subscribeListView",
            ),
            throwingCalls(AppHandle::class.java),
        )
        assertEquals(
            "each synchronous settings call that can throw",
            setOf(
                "followAddDevice",
                "storeKeyState",
                "subscribeAdminChanges",
                "subscribeInvite",
                "subscribeMember",
                "subscribeWaitingJoinRequest",
            ),
            throwingCalls(BridgeSettings::class.java),
        )
        assertEquals(
            "each synchronous people call that can throw",
            setOf("subscribeListCount", "subscribeListView", "subscribePersonShownText"),
            throwingCalls(BridgePeople::class.java),
        )
        assertEquals(
            "each synchronous playback call that can throw",
            setOf("previewPlay"),
            throwingCalls(BridgePlayback::class.java),
        )
    }

    private fun throwingCalls(type: Class<*>): Set<String> =
        type.declaredMethods
            .filter { it.exceptionTypes.isNotEmpty() && it.parameterTypes.lastOrNull() != Continuation::class.java }
            .map { it.name.substringBefore('-') }
            .toSet()

    @Test
    fun aCallThatReturnsAtOnceEndsItsCount() {
        counted.playbackArea.pause()
        runBlocking { counted.playbackArea.savePlaybackState() }

        assertEquals(1, handle.playback.pauseCount)
        assertEquals(0, waits.calls.count)
    }

    @Test
    fun aCancelledCallEndsItsCount() =
        runBlocking {
            val playing = async(start = CoroutineStart.UNDISPATCHED) { counted.playlistsArea.playPlaylist("playlist-1", null, false) }

            playing.cancelAndJoin()

            assertEquals(0, waits.calls.count)
        }

    /**
     * A held value waits while core works or a call runs, and reaches its caller once nothing else can arrive first.
     */
    @Test
    fun aHeldValueIsHandedOnOnlyOnceCoreAndTheCallsAreDone() =
        runBlocking {
            var works = 1uL
            val changes = UndeliveredChanges(undelivered = { 1uL }, works = { works })
            val waiting = CoreWaits(changes)
            changes.following(AppHandle(NoHandle), handle)
            waiting.reads.holdAnswers()
            val handedOn = async(start = CoroutineStart.UNDISPATCHED) { waiting.reads.whileAnswering {} }

            assertEquals("core works on something", false, waiting.releaseHeld())
            works = 0uL

            val playing =
                async(start = CoroutineStart.UNDISPATCHED) {
                    waiting.calls
                        .counting(handle)
                        .playlistsArea
                        .playPlaylist("playlist-1", null, false)
                }
            assertEquals("a call runs", false, waiting.releaseHeld())
            handle.outcome.complete(BridgePlayOutcome.Playing)
            playing.await()

            val written = CompletableDeferred<Unit>()
            val writing = async(start = CoroutineStart.UNDISPATCHED) { waiting.reads.whileAnswering { written.await() } }
            assertEquals("a one-shot call waits for its answer", false, waiting.releaseHeld())
            writing.cancelAndJoin()

            assertEquals(true, waiting.releaseHeld())
            handedOn.await()
        }

    /** Plays once a test completes [outcome], and fails each deletion with [failure]. */
    private class WaitingHandle : FakeAppHandle() {
        val outcome = CompletableDeferred<BridgePlayOutcome>()
        val failure = BridgeException.Diagnostic(BridgeErrorCategory.Database, "delete failed")

        private val playlists =
            object : FakePlaylists() {
                override suspend fun playPlaylist(
                    playlistId: String,
                    startPositionId: String?,
                    shuffle: Boolean,
                ): BridgePlayOutcome = outcome.await()

                override suspend fun deletePlaylist(id: String): Unit = throw failure
            }

        override fun playlists(): BridgePlaylists = playlists

        override fun closeLibrary(closing: BridgeLibraryClosing?): Unit = throw failure
    }
}
