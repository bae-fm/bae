package fm.bae.app.widget

import android.view.View
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.fakecore.FakeAppHandle
import fm.bae.app.plainCreditText
import fm.bae.app.playback.AudioFocus
import fm.bae.app.playback.BaeCorePlayer
import fm.bae.app.playback.PlaybackSystem
import fm.bae.app.playback.applyPlaybackState
import fm.bae.app.playback.artist
import fm.bae.app.playback.library
import fm.bae.app.playback.pausedState
import fm.bae.app.playback.playbackValues
import fm.bae.app.playback.playingState
import fm.bae.app.playback.removedPlayingState
import fm.bae.app.playback.title
import fm.bae.app.session.PlaybackService
import fm.bae.app.session.WidgetButton
import fm.bae.app.session.WidgetContent
import fm.bae.app.session.widgetButtons
import fm.bae.app.session.widgetContent
import fm.bae.app.testCoverRef
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import uniffi.bae_bridge_playback.BridgePlaybackValueState

/**
 * The widget draws what the open library's player plays: its track, shown as
 * playing only while the player plays it, a track the library no longer holds
 * as removed, and no track when no library is open or the player plays
 * nothing. Play and Next keep their order on screen in Arabic and Hebrew.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class WidgetContentTest {
    private val context = RuntimeEnvironment.getApplication()

    @Test
    fun aPlayingPlayerShowsItsTrackAsPlaying() {
        val content = widgetContent(playingPlayer()) as WidgetContent.Track

        val display = content.nowPlaying.display
        assertEquals("Track Title", display.title(context))
        assertEquals("Artist Name", display.artist(context))
        assertEquals(testCoverRef("rel-1"), display.library?.coverImage)
        assertTrue(content.isPlaying)
    }

    @Test
    fun aTrackTheLibraryNoLongerHoldsShowsAsRemovedWithNoArtistOrCover() {
        val player = player()
        player.applyPlaybackState(removedPlayingState(trackId = "t1"))

        val content = widgetContent(player) as WidgetContent.Track

        val display = content.nowPlaying.display
        assertEquals("Removed from library", display.title(context))
        assertNull(display.artist(context))
        assertNull(display.library?.coverImage)
        assertTrue(content.isPlaying)
    }

    @Test
    fun aPausedPlayerShowsItsTrackAsStopped() {
        val player = playingPlayer()
        player.applyPlaybackState(pausedState(trackId = "t1"))

        val content = widgetContent(player) as WidgetContent.Track
        assertFalse(content.isPlaying)
    }

    @Test
    fun aStoppedPlayerShowsNothingPlaying() {
        val player = player()
        player.applyValues(playbackValues(BridgePlaybackValueState.Stopped))

        assertEquals(WidgetContent.NothingPlaying, widgetContent(player))
    }

    @Test
    fun noOpenLibraryShowsNothingPlaying() {
        assertEquals(WidgetContent.NothingPlaying, widgetContent(player = null))
    }

    @Test
    fun fromLeftToRightTheWidgetPlacesPlayBeforeNext() {
        assertEquals(listOf(WidgetButton.PLAY_PAUSE, WidgetButton.NEXT), widgetButtons(View.LAYOUT_DIRECTION_LTR))
    }

    /** The home screen mirrors the row from right to left, which shows these two as Play, Next. */
    @Test
    fun fromRightToLeftTheWidgetPlacesNextBeforePlay() {
        assertEquals(listOf(WidgetButton.NEXT, WidgetButton.PLAY_PAUSE), widgetButtons(View.LAYOUT_DIRECTION_RTL))
    }

    private fun playingPlayer(): BaeCorePlayer =
        player().apply {
            applyPlaybackState(
                playingState(
                    trackId = "t1",
                    title = "Track Title",
                    artistNames = "Artist Name",
                    albumId = "album-1",
                    albumTitle = "Album Title",
                    coverImage = testCoverRef("rel-1"),
                    durationMs = 185_000uL,
                ),
            )
        }

    private fun player(): BaeCorePlayer {
        val context = RuntimeEnvironment.getApplication()
        return BaeCorePlayer(
            applicationLooper = android.os.Looper.getMainLooper(),
            appHandle = FakeAppHandle(),
            system = PlaybackSystem(context, AudioFocus(context), PlaybackService::class.java, { false }),
            creditLineText = ::plainCreditText,
            scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate),
        )
    }
}
