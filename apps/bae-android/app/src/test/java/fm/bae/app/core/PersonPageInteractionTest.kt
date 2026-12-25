package fm.bae.app.core

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotDisplayed
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasAnyDescendant
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.HARBOR_ALBUM
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.HARBOR_COMPOSER
import fm.bae.app.HARBOR_TRACK
import fm.bae.app.HARBOR_WORK
import fm.bae.app.MARA_ARTIST
import fm.bae.app.PeopleFakeApp
import fm.bae.app.fakecore.BrowseLibrary
import fm.bae.app.ui.components.BAR_SUBJECT_TAG
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_people.BridgePeopleList
import uniffi.bae_bridge_people.BridgePersonSectionKind

/**
 * The person's interactions with an artist's or a composer's page and its See all screens over the fake core.
 * [HARBOR_ARTIST] has three albums. The phone lists two on the artist's page and three on See all.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = PeopleFakeApp::class, qualifiers = "w411dp-h914dp")
class PersonPageInteractionTest : PersonInteraction() {
    private companion object {
        /** The third of [HARBOR_ARTIST]'s albums by title, which only the See all screen lists. */
        const val UNLISTED_ALBUM = "Stone Ladle Garden"
        const val LISTED_ALBUM = "Night Kettle Ferry"
        const val SEE_ALL_TITLE = "Albums · $HARBOR_ARTIST"
        const val OTHER_NAME = "H. K. Choir"
        const val WIKIPEDIA_LINK = "https://en.wikipedia.org/wiki/Harbor_Kettle_Choir"
        const val OTHER_LINK = "https://example.test/harbor-kettle-choir"

        /** Longer than the four lines the page shows before More. */
        val BIO = (1..12).joinToString("\n") { "Harbor Kettle Choir sang in harbor number $it." }
    }

    @Before
    fun openTheLibrary() {
        openBrowseLibrary()
    }

    private fun openDescribedArtist() {
        peoplePages.describe(
            personId(HARBOR_ARTIST),
            names = listOf(OTHER_NAME),
            bio = BIO,
            links = listOf(WIKIPEDIA_LINK, OTHER_LINK),
        )
        compose.openArtist(HARBOR_ARTIST)
    }

    @Test
    fun aPersonWhoLeavesTheLibrarySaysSo() {
        compose.openArtist(HARBOR_ARTIST)

        peoplePages.remove(personId(HARBOR_ARTIST))

        compose.onNodeWithText("This person is not in your library anymore.").assertIsDisplayed()
        compose.onNodeWithText(HARBOR_ALBUM).assertDoesNotExist()
        compose.onNodeWithContentDescription("Back to artists").assertIsDisplayed()
    }

    @Test
    fun aWholeListSaysThatItsPersonLeftTheLibrary() {
        compose.openArtist(HARBOR_ARTIST)
        compose.clickText("See all")

        peoplePages.remove(personId(HARBOR_ARTIST))

        compose.onNodeWithText("This person is not in your library anymore.").assertIsDisplayed()
        compose.onNodeWithText(UNLISTED_ALBUM).assertDoesNotExist()
    }

    @Test
    fun aTapOnAnArtistInTheListOpensTheirPage() {
        compose.showArtists()
        perform(
            Interaction.OPEN_ARTIST,
            action = { compose.onNodeWithText(HARBOR_ARTIST).performClick() },
            shows = {
                compose.onNodeWithText(HARBOR_ALBUM).assertIsDisplayed()
                compose.onNodeWithText(LISTED_ALBUM).assertIsDisplayed()
                compose.onNodeWithText(UNLISTED_ALBUM).assertDoesNotExist()
                compose.onNodeWithText("See all").assertIsDisplayed()
                compose.onNodeWithContentDescription("Back to artists").assertIsDisplayed()
                assertEquals(personId(HARBOR_ARTIST), people.personHeadsRead.last())
                assertEquals(
                    BridgePeopleList.PersonSection(personId(HARBOR_ARTIST), BridgePersonSectionKind.Albums),
                    peoplePages.sectionReads.last(),
                )
            },
        )
    }

    @Test
    fun backReturnsToTheArtistsList() {
        compose.openArtist(HARBOR_ARTIST)
        perform(
            Interaction.CLOSE_ARTIST,
            action = { compose.onNodeWithContentDescription("Back to artists").performClick() },
            shows = {
                compose.onNodeWithText(MARA_ARTIST).assertIsDisplayed()
                compose.onNodeWithText(HARBOR_ALBUM).assertDoesNotExist()
            },
        )
    }

    @Test
    fun aScrollPastTheHeaderShowsTheArtistInTheBar() {
        peoplePages.describe(
            personId(HARBOR_ARTIST),
            names = listOf(OTHER_NAME),
            bio = BIO,
            links = (1..12).map { "$OTHER_LINK/$it" },
        )
        compose.openArtist(HARBOR_ARTIST)
        perform(
            Interaction.SCROLL_PERSON,
            action = { compose.list().performTouchInput { swipeUp() } },
            shows = {
                compose.onNodeWithText("Also known as $OTHER_NAME").assertIsNotDisplayed()
                compose
                    .onNodeWithTag(BAR_SUBJECT_TAG)
                    .assert(hasAnyDescendant(hasText(HARBOR_ARTIST)))
                    .assertIsDisplayed()
                    .assert(!SemanticsMatcher.keyIsDefined(SemanticsProperties.InvisibleToUser))
            },
        )
    }

    @Test
    fun moreShowsTheRestOfTheBio() {
        openDescribedArtist()
        perform(
            Interaction.SHOW_MORE_BIO,
            action = { compose.onNodeWithText("More").performClick() },
            shows = {
                compose.onNodeWithText("More").assertDoesNotExist()
                compose.onNodeWithText("From Wikipedia").assertExists()
            },
        )
    }

    private fun scrollToLink(site: String) {
        compose.list().performScrollToNode(hasText(site))
        compose.waitForIdle()
    }

    /** Taps the page's right edge, level with [text]. */
    private fun ComposeTestRule.tapEndOfRow(text: String) {
        val height =
            onNodeWithText(text)
                .fetchSemanticsNode()
                .boundsInRoot.center.y
        onRoot().performTouchInput { click(Offset(right - 1f, height)) }
    }

    @Test
    fun aWikipediaLinkOpensAtOnce() {
        openDescribedArtist()
        scrollToLink("Wikipedia")
        perform(
            Interaction.OPEN_SITE_LINK,
            // At the row's far end, well past the site's name: the whole row is the link.
            action = { compose.tapEndOfRow("Wikipedia") },
            shows = {
                assertEquals(WIKIPEDIA_LINK, compose.openedAddress())
                compose.onNodeWithText("Open link?").assertDoesNotExist()
            },
        )
    }

    @Test
    fun aLinkToAnotherSiteAsksFirst() {
        openDescribedArtist()
        scrollToLink("Website")
        perform(
            Interaction.ASK_TO_OPEN_LINK,
            action = { compose.onNodeWithText("Website").performClick() },
            shows = {
                compose.onNodeWithText("Open link?").assertIsDisplayed()
                compose.onNodeWithText("The link goes to $OTHER_LINK").assertIsDisplayed()
                assertNull(compose.openedAddress())
            },
        )
    }

    @Test
    fun cancelLeavesTheLinkClosed() {
        openDescribedArtist()
        scrollToLink("Website")
        compose.clickText("Website")
        perform(
            Interaction.CANCEL_OPEN_LINK,
            action = { compose.onNodeWithText("Cancel").performClick() },
            shows = {
                compose.onNodeWithText("Open link?").assertDoesNotExist()
                assertNull(compose.openedAddress())
            },
        )
    }

    @Test
    fun openOpensTheAskedLink() {
        openDescribedArtist()
        scrollToLink("Website")
        compose.clickText("Website")
        perform(
            Interaction.OPEN_ASKED_LINK,
            action = { compose.onNodeWithText("Open").performClick() },
            shows = {
                compose.onNodeWithText("Open link?").assertDoesNotExist()
                assertEquals(OTHER_LINK, compose.openedAddress())
            },
        )
    }

    @Test
    fun aLinkThatNoAppOpensSaysSo() {
        openDescribedArtist()
        scrollToLink("Wikipedia")
        compose.refuseToOpenPages()
        perform(
            Interaction.OPEN_SITE_LINK_WITH_NO_APP,
            action = { compose.onNodeWithText("Wikipedia").performClick() },
            shows = { compose.onNodeWithText(NO_APP).assertIsDisplayed() },
        )
    }

    @Test
    fun anAskedLinkThatNoAppOpensSaysSo() {
        openDescribedArtist()
        scrollToLink("Website")
        compose.refuseToOpenPages()
        compose.clickText("Website")
        perform(
            Interaction.OPEN_ASKED_LINK_WITH_NO_APP,
            action = { compose.onNodeWithText("Open").performClick() },
            shows = {
                compose.onNodeWithText("Open link?").assertDoesNotExist()
                compose.onNodeWithText(NO_APP).assertIsDisplayed()
            },
        )
    }

    @Test
    fun seeAllListsEveryAlbum() {
        compose.openArtist(HARBOR_ARTIST)
        perform(
            Interaction.OPEN_SECTION,
            action = { compose.onNodeWithText("See all").performClick() },
            shows = {
                compose.onNodeWithText(SEE_ALL_TITLE).assertIsDisplayed()
                compose.onNodeWithText(HARBOR_ALBUM).assertIsDisplayed()
                compose.onNodeWithText(LISTED_ALBUM).assertIsDisplayed()
                compose.onNodeWithText(UNLISTED_ALBUM).assertIsDisplayed()
            },
        )
    }

    @Test
    fun backOnSeeAllReturnsToThePage() {
        compose.openArtist(HARBOR_ARTIST)
        compose.clickText("See all")
        perform(
            Interaction.CLOSE_SECTION,
            action = { compose.onNodeWithContentDescription("Back", substring = true).performClick() },
            shows = {
                compose.onNodeWithText(SEE_ALL_TITLE).assertDoesNotExist()
                compose.onNodeWithText("See all").assertIsDisplayed()
                compose.onNodeWithText(UNLISTED_ALBUM).assertDoesNotExist()
            },
        )
    }

    @Test
    fun aTapOnAnAlbumOnSeeAllOpensIt() {
        compose.openArtist(HARBOR_ARTIST)
        compose.clickText("See all")
        perform(
            Interaction.OPEN_ALBUM_FROM_SECTION,
            action = { compose.onNodeWithText(UNLISTED_ALBUM).performClick() },
            shows = { compose.onNodeWithText("$UNLISTED_ALBUM Song 1").assertIsDisplayed() },
        )
    }

    @Test
    fun aTapOnAnAlbumOnThePageOpensIt() {
        compose.openArtist(HARBOR_ARTIST)
        perform(
            Interaction.OPEN_ALBUM_FROM_PERSON,
            action = { compose.onNodeWithText(HARBOR_ALBUM).performClick() },
            shows = { compose.onNodeWithText(HARBOR_TRACK).assertIsDisplayed() },
        )
    }

    @Test
    fun aTapOnAWorkOnAComposersPageOpensIt() {
        compose.openComposer(HARBOR_COMPOSER)
        perform(
            Interaction.OPEN_WORK_FROM_PERSON,
            action = { compose.onNodeWithText(HARBOR_WORK).performClick() },
            shows = {
                compose.onNodeWithText(HARBOR_ALBUM).assertIsDisplayed()
                compose.onNodeWithText("Tide Ledger Studies").assertDoesNotExist()
                assertEquals(BrowseLibrary.workId(HARBOR_WORK), people.workHeadsRead.last())
            },
        )
    }
}
