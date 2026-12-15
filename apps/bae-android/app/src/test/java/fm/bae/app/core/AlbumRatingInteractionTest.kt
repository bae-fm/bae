package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.FakeCoreTestApp
import fm.bae.app.fakecore.RatingCall
import fm.bae.app.fakecore.RunLibrary
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeStars

/**
 * The person's interactions with the album's rating from its ⋮ menu, under Stars, the library's system until the
 * person picks another, and under Heart, in the app's own activity over a fake core that records each rating write
 * and answers the album's new rating.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = FakeCoreTestApp::class, qualifiers = "w411dp-h914dp")
class AlbumRatingInteractionTest : InteractionOnFake() {
    private val rated = hasContentDescription("4 of 5 stars")

    /** The sheet's row of four stars, which the stars the row draws, of the same name, are not. */
    private val fourStarChoice = rated and hasClickAction()

    private val ratingCalls get() = handle.settings.ratingCalls

    @Before
    fun openTheAlbumsPage() = openAlbum()

    private fun openTheRatingSheet() = compose.chooseAlbumOption("Rate")

    private fun rateFourStars() {
        openTheRatingSheet()
        compose.onNode(fourStarChoice).performClick()
        compose.waitUntilGone(hasText("Clear rating"))
        compose.waitUntilShows(rated)
    }

    /** The library rates its albums with hearts from now on, which the album's page then reads. */
    private fun showRatingsAsHearts() {
        handle.albums().model(RunLibrary.ALBUM_ID).rateWithHearts()
        handle.albums().changed()
        compose.waitForIdle()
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
        assertEquals(emptyList<RatingCall>(), ratingCalls)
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
        assertEquals(listOf(RatingCall.Rate(RunLibrary.ALBUM_ID, BridgeStars.FOUR)), ratingCalls)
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
        assertEquals(
            listOf(RatingCall.Rate(RunLibrary.ALBUM_ID, BridgeStars.FOUR), RatingCall.Rate(RunLibrary.ALBUM_ID, null)),
            ratingCalls,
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
        assertEquals(listOf(RatingCall.Heart(RunLibrary.ALBUM_ID, true)), ratingCalls)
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
        assertEquals(
            listOf(RatingCall.Heart(RunLibrary.ALBUM_ID, true), RatingCall.Heart(RunLibrary.ALBUM_ID, false)),
            ratingCalls,
        )
    }
}
