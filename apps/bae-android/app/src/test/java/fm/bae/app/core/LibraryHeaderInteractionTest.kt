package fm.bae.app.core

import android.content.Intent
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.test.platform.app.InstrumentationRegistry
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BrowseFakeApp
import fm.bae.app.HARBOR_COMPOSER
import fm.bae.app.NEWEST_ALBUM
import fm.bae.app.activity.EXTRA_SHORTCUT_ACTION
import fm.bae.app.activity.ShortcutAction
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_albums.BridgeAlbumsList

/** Each interaction with the library's header, in the app's own activity on a fake core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BrowseFakeApp::class, qualifiers = "w411dp-h914dp")
class LibraryHeaderInteractionTest : InteractionOnFake() {
    private fun listsOpened() = handle.albums().listsOpened

    @Test
    @Config(application = ManyArtistsApp::class)
    fun theHeadingsMenuShowsTheArtists() {
        openLibrary()

        perform(
            Interaction.SHOW_ARTISTS,
            action = {
                compose.clickText("Albums")
                compose.onNodeWithText("Composers").assertIsDisplayed()
                compose.onNodeWithText("Playlists").assertDoesNotExist()
                compose.clickText("Artists")
            },
            shows = {
                compose.onNodeWithText("Artist 0200").assertIsDisplayed().assertTextContains("1 album")
                compose.onNodeWithText("Albums").assertDoesNotExist()
                assertTrue(listsOpened().last() is BridgeAlbumsList.Artists)
                assertReportsOneScreen(checkNotNull((compose.activity.application as ManyArtistsApp).artists))
            },
        )
    }

    @Test
    fun theHeadingsMenuShowsTheComposers() {
        openLibrary(NEWEST_ALBUM)

        perform(
            Interaction.SHOW_COMPOSERS,
            action = { compose.chooseView("Albums", "Composers") },
            shows = {
                compose.onNodeWithText(HARBOR_COMPOSER).assertIsDisplayed()
                compose.onNodeWithText("2 works").assertIsDisplayed()
                assertTrue(listsOpened().last() is BridgeAlbumsList.Composers)
            },
        )
    }

    @Test
    fun theHeadingsMenuShowsTheAlbumsAgain() {
        openLibrary(NEWEST_ALBUM)
        compose.chooseView("Albums", "Artists")

        perform(
            Interaction.SHOW_ALBUMS,
            action = { compose.chooseView("Artists", "Albums") },
            shows = {
                compose.onNodeWithText(NEWEST_ALBUM).assertIsDisplayed()
                assertTrue(listsOpened().last() is BridgeAlbumsList.AlbumGrid)
            },
        )
    }

    @Test
    fun theSearchButtonOpensTheSearchField() {
        openLibrary(NEWEST_ALBUM)

        perform(
            Interaction.OPEN_SEARCH,
            action = { compose.openSearch() },
            shows = {
                compose.onNode(hasSetTextAction()).assertIsFocused()
                compose.onNodeWithContentDescription("Close search").assertIsDisplayed()
                // The library's view stays under the field until the person types.
                compose.onNodeWithText(NEWEST_ALBUM).assertIsDisplayed()
            },
        )
    }

    @Test
    fun theSearchShortcutReturnsToTheLibraryWithSearchOpen() {
        openLibrary(NEWEST_ALBUM)
        compose.onNodeWithText(NEWEST_ALBUM).performClick()
        compose.waitForIdle()

        val activity = compose.activity
        // The compose rule follows the activity by its intent's action and categories, so the shortcut's intent keeps them.
        val intent = Intent(activity.intent).putExtra(EXTRA_SHORTCUT_ACTION, ShortcutAction.SEARCH.extraValue)

        perform(
            Interaction.OPEN_SEARCH_SHORTCUT,
            action = {
                compose.runOnUiThread { InstrumentationRegistry.getInstrumentation().callActivityOnNewIntent(activity, intent) }
            },
            shows = {
                compose.onNode(hasSetTextAction()).assertIsFocused()
                compose.onNodeWithText(NEWEST_ALBUM).assertIsDisplayed()
            },
        )
    }
}
