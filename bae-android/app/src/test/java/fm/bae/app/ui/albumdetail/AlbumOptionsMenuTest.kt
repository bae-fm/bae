package fm.bae.app.ui.albumdetail

import android.app.Application
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.ui.TestTheme
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * The album's menu offers Shuffle, Play next and Add to queue when the release can play here.
 * Rate and Delete album… are always available, and other actions depend on the release. The tests in
 * [fm.bae.app.core] run the menu's items.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class AlbumOptionsMenuTest {
    @get:Rule
    val compose = createComposeRule()

    private fun showMenu(
        pin: PinMenuItem? = null,
        withPlayback: Boolean = true,
    ) {
        val play =
            if (withPlayback) {
                PlayMenuActions(onShuffle = {}, onPlayNext = {}, onAddToQueue = {})
            } else {
                null
            }
        compose.setContent {
            TestTheme {
                AlbumOptionsMenu(
                    AlbumMenuActions(
                        play = play,
                        rating = { AlbumRatingAction.Rate {} },
                        pin = { pin },
                        onSetPrimaryRelease = null,
                        onDelete = {},
                    ),
                )
            }
        }
        compose.onNodeWithContentDescription("Album options").performClick()
    }

    @Test
    fun anUnavailableReleaseOmitsThePlaybackActions() {
        showMenu(withPlayback = false)

        compose.onNodeWithText("Shuffle").assertDoesNotExist()
        compose.onNodeWithText("Play next").assertDoesNotExist()
        compose.onNodeWithText("Add to queue").assertDoesNotExist()
        compose.onNodeWithText("Rate").assertExists()
        compose.onNodeWithText("Delete album…").assertExists()
    }

    @Test
    fun aPinnedReleaseOffersUnpinInPlaceOfPin() {
        showMenu(pin = PinMenuItem(pinned = true) {})

        compose.onNodeWithText("Unpin").assertExists()
        compose.onNodeWithText("Pin").assertDoesNotExist()
    }

    @Test
    fun withoutActionsTheMenuHoldsNeitherPinNorSetAsPrimary() {
        showMenu()

        compose.onNodeWithText("Pin").assertDoesNotExist()
        compose.onNodeWithText("Unpin").assertDoesNotExist()
        compose.onNodeWithText("Set as primary release").assertDoesNotExist()
        compose.onNodeWithText("Delete album…").assertExists()
    }
}
