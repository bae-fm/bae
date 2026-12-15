package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.ui.work.Interaction
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_settings.BridgeRatedItems
import uniffi.bae_bridge_settings.BridgeRatingSystem

/**
 * The person's interactions with the album's rating from its ⋮ menu, under Stars, the library's system until the
 * person picks another, and under Heart, in the app's own activity over the real core.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class AlbumRatingInteractionTest : InteractionOnCore() {
    private val rated = hasContentDescription("4 of 5 stars")

    /** The sheet's row of four stars, which the stars the row draws, of the same name, are not. */
    private val fourStarChoice = rated and hasClickAction()

    @Before
    fun openTheAlbumsPage() = compose.openAlbum()

    private fun openTheRatingSheet() = compose.chooseAlbumOption("Rate")

    private fun rateFourStars() {
        openTheRatingSheet()
        compose.onNode(fourStarChoice).performClick()
        compose.waitUntilGone(hasText("Clear rating"))
        compose.waitUntilShows(rated)
    }

    private fun showRatingsAsHearts() =
        compose.onLibrary("showing album ratings as hearts") {
            it.settingsArea.setRatingSystem(BridgeRatedItems.ALBUMS, BridgeRatingSystem.HEART)
        }

    /** Opens the menu again, which a test does after it counts, and checks that it offers [item]. */
    private fun menuOffers(item: String) {
        compose.openAlbumOptions()
        compose.onNodeWithText(item).assertIsDisplayed()
    }

    @Test
    fun rateOpensTheSheetOfStars() {
        compose.openAlbumOptions()
        perform(
            Interaction.OPEN_RATING_SHEET,
            action = { compose.onNodeWithText("Rate").performClick() },
            shows = {
                compose.onNodeWithText("Clear rating").assertIsDisplayed()
                compose.onNode(hasContentDescription("5 of 5 stars") and hasClickAction()).assertIsDisplayed()
            },
        )
    }

    @Test
    fun aChoiceInTheSheetRatesTheAlbum() {
        openTheRatingSheet()
        perform(
            Interaction.RATE_ALBUM,
            action = { compose.onNode(fourStarChoice).performClick() },
            shows = {
                compose.waitUntilGone(hasText("Clear rating"))
                compose.waitUntilShows(rated)
            },
        )
    }

    @Test
    fun clearRatingTakesTheStarsOff() {
        rateFourStars()
        openTheRatingSheet()
        perform(
            Interaction.CLEAR_ALBUM_RATING,
            action = { compose.onNodeWithText("Clear rating").performClick() },
            shows = {
                compose.waitUntilGone(hasText("Clear rating"))
                compose.waitUntilGone(rated)
            },
        )
    }

    @Test
    fun addHeartHeartsTheAlbum() {
        showRatingsAsHearts()
        compose.openAlbumOptions()
        perform(
            Interaction.HEART_ALBUM,
            action = { compose.onNodeWithText("Add heart").performClick() },
            shows = { compose.waitUntilShows(hasContentDescription("Hearted")) },
        )
        menuOffers("Remove heart")
    }

    @Test
    fun removeHeartTakesTheHeartOff() {
        showRatingsAsHearts()
        compose.chooseAlbumOption("Add heart")
        compose.waitUntilShows(hasContentDescription("Hearted"))
        compose.openAlbumOptions()
        perform(
            Interaction.UNHEART_ALBUM,
            action = { compose.onNodeWithText("Remove heart").performClick() },
            shows = { compose.waitUntilGone(hasContentDescription("Hearted")) },
        )
        menuOffers("Add heart")
    }
}
