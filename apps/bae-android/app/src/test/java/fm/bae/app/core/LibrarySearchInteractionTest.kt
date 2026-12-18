package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BrowseFakeApp
import fm.bae.app.HARBOR_TRACK
import fm.bae.app.HARBOR_WORK
import fm.bae.app.NEWEST_ALBUM
import fm.bae.app.fakecore.BrowseLibrary
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Each interaction with the search bar, in the app's own activity on a fake core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BrowseFakeApp::class, qualifiers = "w411dp-h914dp")
class LibrarySearchInteractionTest : InteractionOnFake() {
    private fun startInSearch() {
        openLibrary(NEWEST_ALBUM)
        compose.openSearch()
    }

    private fun search(text: String) {
        startInSearch()
        compose.typeInSearch(text)
    }

    /** The queries the app set on its one live search, in order; null is a query that clears it. */
    private fun queries() = handle.searchSubscriptions.single().queries

    @Test
    fun typingShowsEachKindOfResult() {
        startInSearch()

        perform(
            Interaction.TYPE_SEARCH,
            action = {
                compose.typeInSearch(BrowseLibrary.SEARCH_QUERY)
                compose.waitUntilShown(HARBOR_WORK)
            },
            shows = {
                listOf("Albums", "Artists", "Tracks", "Composers", "Works", HARBOR_TRACK, "2 works", "3 albums")
                    .forEach { compose.onNodeWithText(it).assertIsDisplayed() }
                compose.onNodeWithText(NEWEST_ALBUM).assertDoesNotExist()
                assertEquals(listOf<String?>(BrowseLibrary.SEARCH_QUERY), queries())
            },
        )
    }

    @Test
    fun typingWhatNothingMatchesSaysSo() {
        startInSearch()

        perform(
            Interaction.TYPE_SEARCH_WITHOUT_RESULTS,
            action = {
                compose.typeInSearch("zzz")
                compose.waitUntilShown("No results for zzz")
            },
            shows = {
                compose.onNodeWithText("No results for zzz").assertIsDisplayed()
                assertEquals(listOf<String?>("zzz"), queries())
            },
        )
    }

    /** The field comes back with the query in it, and what the person types then goes after the query. */
    @Test
    fun typingBackFromAResultAddsToTheQuery() {
        search(BrowseLibrary.SEARCH_QUERY)
        compose.waitUntilShown(HARBOR_WORK)
        compose.onNodeWithText(HARBOR_TRACK).performClick()
        compose.waitForIdle()
        goBack()
        compose.waitUntilShown(HARBOR_WORK)
        val typed = BrowseLibrary.SEARCH_QUERY + "s"

        perform(
            Interaction.TYPE_SEARCH_AFTER_A_RESULT,
            action = {
                compose.typeInSearch("s")
                compose.waitUntilShown("No results for $typed")
            },
            shows = {
                compose.onNode(hasSetTextAction()).assertTextContains(typed)
                assertEquals(
                    typed,
                    handle.searchSubscriptions
                        .last()
                        .queries
                        .last(),
                )
            },
        )
    }

    @Test
    fun clearShowsTheLibraryAgainUnderTheField() {
        search(BrowseLibrary.SEARCH_QUERY)

        perform(
            Interaction.CLEAR_SEARCH,
            action = { compose.onNodeWithContentDescription("Clear search").performClick() },
            shows = {
                compose.onNodeWithText(NEWEST_ALBUM).assertIsDisplayed()
                compose.onNodeWithText(HARBOR_WORK).assertDoesNotExist()
                compose.onNode(hasSetTextAction()).assertIsDisplayed()
                assertEquals(listOf<String?>(BrowseLibrary.SEARCH_QUERY), queries())
            },
        )
    }

    @Test
    fun theArrowClosesSearch() {
        search(BrowseLibrary.SEARCH_QUERY)

        perform(
            Interaction.CLOSE_SEARCH,
            action = { compose.onNodeWithContentDescription("Close search").performClick() },
            shows = {
                compose.onNodeWithText(NEWEST_ALBUM).assertIsDisplayed()
                compose.onNode(hasSetTextAction()).assertDoesNotExist()
                assertEquals(true, handle.searchSubscriptions.single().cancelled)
            },
        )
    }

    @Test
    fun backClosesSearch() {
        search(BrowseLibrary.SEARCH_QUERY)

        perform(
            Interaction.BACK_FROM_SEARCH,
            action = { compose.goBack() },
            shows = {
                compose.onNodeWithText(NEWEST_ALBUM).assertIsDisplayed()
                compose.onNode(hasSetTextAction()).assertDoesNotExist()
                assertEquals(true, handle.searchSubscriptions.single().cancelled)
            },
        )
    }
}
