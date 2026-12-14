package fm.bae.app.core

import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
import fm.bae.app.OpenLibraryHandle
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.finishOnMain
import fm.bae.app.session.AppSessionHolder
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.cancel
import uniffi.bae_bridge_playback.BridgeRepeatMode

/** Opens the run's album from its card in the library, and waits for the app to settle. */
internal fun InAppRule.openAlbum() {
    startOnTheLibrary()
    clickText(TWELVE_DISC_ALBUM)
}

/** Opens the album's ⋮ menu from its page's bar, and waits for the app to settle. */
internal fun InAppRule.openAlbumOptions() {
    onNodeWithContentDescription("Album options").performClick()
    waitForIdle()
}

/** Chooses [item] in the album's ⋮ menu, and waits for the app to settle. */
internal fun InAppRule.chooseAlbumOption(item: String) {
    openAlbumOptions()
    clickText(item)
}

/** Runs [act] on the open library's handle, [doing] naming it should it never return, then lets the app settle. */
internal fun InAppRule.onLibrary(
    doing: String,
    act: suspend (OpenLibraryHandle) -> Unit,
) {
    val handle = checkNotNull(AppSessionHolder.currentSession()) { "the app has opened no library" }.appHandle
    val scope = MainScope()
    finishOnMain(scope, doing) { act(handle) }
    scope.cancel()
    waitForIdle()
}

/**
 * Has the playing track play over and over, so it is still the current track when the test looks: the fixture's
 * tracks are a second long and play in real time.
 */
internal fun InAppRule.repeatThePlayingTrack() =
    onLibrary("repeating the track") { it.playbackArea.setRepeatMode(BridgeRepeatMode.TRACK) }

/** The row of the album's track titled [title], which the now-playing bar's words for the same track are not. */
internal fun trackRow(title: String) = hasText(title) and hasText("0:01")

/** Waits until the now-playing bar names a track whose title starts with [title]. */
internal fun InAppRule.waitUntilTheBarPlays(title: String) =
    waitUntilShows(hasContentDescription("Now playing, $title", substring = true))
