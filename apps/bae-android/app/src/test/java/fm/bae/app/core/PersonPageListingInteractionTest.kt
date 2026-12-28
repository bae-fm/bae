package fm.bae.app.core

import android.net.Uri
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertHasClickAction
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.HARBOR_ALBUM
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.HARBOR_WORK
import fm.bae.app.PeopleFakeApp
import fm.bae.app.fakecore.BrowseLibrary
import fm.bae.app.fakecore.PeopleLibrary
import fm.bae.app.fakecore.PersonCall
import fm.bae.app.ui.work.Interaction
import fm.bae.app.ui.work.PersonNoticeInteraction
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_people.BridgeLackedItem
import uniffi.bae_bridge_people.BridgeListedWork
import uniffi.bae_bridge_people.BridgeListsNotice
import uniffi.bae_bridge_people.BridgePersonSectionKind
import uniffi.bae_bridge_people.BridgePersonWork
import uniffi.bae_bridge_shared.BridgeAlbumAppearance

/**
 * What a person's page and its See all screens show of what the catalogs list for the person, over the fake core: the
 * albums and works the library holds come first and the ones it lacks follow them, dimmed, the headings count both, and
 * one line above the sections says where the lists are not saved whole.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = PeopleFakeApp::class, qualifiers = "w411dp-h914dp")
class PersonPageListingInteractionTest : PersonInteraction() {
    private companion object {
        const val FIRST_HELD = "Salt Lantern"
        const val SECOND_HELD = "Paper Harbor"
        const val FIRST_LACKED = "Lantern Year"
        const val SECOND_LACKED = "Quiet Machinery"

        const val FIRST_LACKED_WORDS = "$FIRST_LACKED, 1968, Not in your library"
        const val SECOND_LACKED_WORDS = "$SECOND_LACKED, 1975, Not in your library"
        const val LACKED_WORK_WORDS = "Paper Weather, $HARBOR_ARTIST, Not in your library"
        const val CREDITED_WORK = "Copper Wire"

        const val COVER = "https://example.test/lantern-year"
        const val DISCOGS_NOTICE = "Data provided by Discogs."
        const val DISCOGS_PAGE = "https://www.discogs.com/artist/1"

        const val FETCHING = "Fetching more albums and works…"
        const val UNREACHABLE = "bae cannot reach MusicBrainz or Discogs, so these lists may be missing albums and works."
        const val NO_RECORD =
            "bae has no MusicBrainz or Discogs record of this person, so this page lists your library only."

        val held =
            listOf(FIRST_HELD to "salt", SECOND_HELD to "paper").map { (title, id) ->
                BridgeAlbumAppearance(BridgeFixtures.album(id, title), false, null)
            }

        val lacked =
            listOf(
                BridgeLackedItem("lacked-lantern", FIRST_LACKED, 1968u, null, COVER),
                BridgeLackedItem("lacked-quiet", SECOND_LACKED, 1975u, null, null),
            )
    }

    @Before
    fun openTheLibrary() {
        openBrowseLibrary()
        peoplePages.catalogCovers += COVER
    }

    private val works
        get() =
            listOf(
                BridgeListedWork.Credited(
                    BridgePersonWork(
                        1L,
                        BridgeFixtures.workSummary("credited", CREDITED_WORK),
                        false,
                        "credited",
                    ),
                ),
                BridgeListedWork.Catalogued(BridgeFixtures.workSummary(BrowseLibrary.workId(HARBOR_WORK), HARBOR_WORK)),
                BridgeListedWork.Lacked(BridgeLackedItem("lacked-work", "Paper Weather", null, HARBOR_ARTIST, null)),
            )

    /**
     * Gives the artist two albums the library holds and two it lacks, of which the page shows the first [albumsShown],
     * and a work of each kind.
     */
    private fun list(
        albumsShown: Int = 4,
        discogsPage: Uri? = null,
        wholeListDiscogsPage: Uri? = null,
    ) = peoplePages.setSections(
        personId(HARBOR_ARTIST),
        listOf(
            PeopleLibrary.albumSection(
                BridgePersonSectionKind.Albums,
                held,
                lacked,
                discogsPage = discogsPage,
                wholeListDiscogsPage = wholeListDiscogsPage,
                most = albumsShown,
            ),
            PeopleLibrary.listedWorkSection(works, shown = works.size),
        ),
    )

    private fun albumRows(): List<SemanticsNodeInteraction> =
        listOf(
            compose.onNodeWithText(FIRST_HELD),
            compose.onNodeWithText(SECOND_HELD),
            compose.onNodeWithContentDescription(FIRST_LACKED_WORDS),
            compose.onNodeWithContentDescription(SECOND_LACKED_WORDS),
        )

    private fun assertDownThePage(rows: List<SemanticsNodeInteraction>) {
        val tops =
            rows.map {
                it
                    .assertIsDisplayed()
                    .getUnclippedBoundsInRoot()
                    .top.value
            }
        assertEquals(tops.sorted(), tops)
        assertEquals(tops.size, tops.distinct().size)
    }

    @Test
    fun theLackedAlbumsAndWorksFollowTheLibrarysAndTheHeadingsCountBoth() {
        list()
        compose.openArtist(HARBOR_ARTIST)

        compose.onNodeWithText("4, 2 in your library").assertIsDisplayed()
        compose.onNodeWithText("3, 2 in your library").assertIsDisplayed()
        assertDownThePage(albumRows())
        assertDownThePage(
            listOf(
                compose.onNodeWithText(CREDITED_WORK),
                compose.onNodeWithText(HARBOR_WORK),
                compose.onNodeWithContentDescription(LACKED_WORK_WORDS),
            ),
        )
        assertTrue(PersonCall.CatalogCoverBytes(COVER) in peoplePages.calls)
    }

    @Test
    fun aRowThatTheLibraryLacksIsAButton() {
        list()
        compose.openArtist(HARBOR_ARTIST)

        val button = SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Button)
        compose.onNodeWithContentDescription(FIRST_LACKED_WORDS).assertHasClickAction().assert(button)
        compose.onNodeWithContentDescription(LACKED_WORK_WORDS).assertHasClickAction().assert(button)
    }

    @Test
    fun seeAllListsTheSameAlbumsInTheSameOrder() {
        list(albumsShown = 2)
        compose.openArtist(HARBOR_ARTIST)
        compose.onNodeWithContentDescription(FIRST_LACKED_WORDS).assertDoesNotExist()
        perform(
            Interaction.OPEN_SECTION,
            action = { compose.onNodeWithText("See all").performClick() },
            shows = {
                compose.onNodeWithText("Albums · $HARBOR_ARTIST").assertIsDisplayed()
                assertDownThePage(albumRows())
            },
        )
    }

    @Test
    fun aTapOnAWorkThatACatalogListsAndTheLibraryHoldsOpensIt() {
        list()
        compose.openArtist(HARBOR_ARTIST)
        perform(
            Interaction.OPEN_WORK_FROM_PERSON,
            action = { compose.onNodeWithText(HARBOR_WORK).performClick() },
            shows = {
                compose.onNodeWithText(HARBOR_ALBUM).assertIsDisplayed()
                assertEquals(BrowseLibrary.workId(HARBOR_WORK), people.workHeadsRead.last())
            },
        )
    }

    /** The page shows [words] above its sections while core says [notice], and no longer once it says nothing. */
    private fun assertLineAboveTheSections(
        notice: BridgeListsNotice,
        words: String,
    ) {
        list()
        compose.openArtist(HARBOR_ARTIST)
        val artist = personId(HARBOR_ARTIST)
        compose.onNodeWithText(words).assertDoesNotExist()

        peoplePages.setNotice(artist, notice)

        val line = compose.onNodeWithText(words).assertIsDisplayed()
        val heading = compose.onNodeWithText("Albums").getUnclippedBoundsInRoot()
        assertTrue(line.getUnclippedBoundsInRoot().bottom <= heading.top)

        peoplePages.setNotice(artist, null)

        compose.onNodeWithText(words).assertDoesNotExist()
    }

    @Test
    fun aLineAboveTheSectionsSaysThatBaeFetchesTheLists() = assertLineAboveTheSections(BridgeListsNotice.Fetching(share = 0.4), FETCHING)

    @Test
    fun aLineAboveTheSectionsSaysThatBaeCannotReachTheCatalogs() = assertLineAboveTheSections(BridgeListsNotice.Unreachable, UNREACHABLE)

    @Test
    fun aLineAboveTheSectionsSaysThatNoCatalogRecordsThePerson() = assertLineAboveTheSections(BridgeListsNotice.NoRecord, NO_RECORD)

    @Test
    fun theWholeListSaysNothingOfTheListsNotSavedWhole() {
        list(albumsShown = 2)
        compose.openArtist(HARBOR_ARTIST)
        peoplePages.setNotice(personId(HARBOR_ARTIST), BridgeListsNotice.Unreachable)
        compose.onNodeWithText(UNREACHABLE).assertIsDisplayed()

        compose.clickText("See all")

        compose.onNodeWithText(UNREACHABLE).assertDoesNotExist()
    }

    @Test
    fun theDiscogsNoticeUnderASectionOpensThePageWithTheData() {
        list(discogsPage = Uri.parse(DISCOGS_PAGE))
        compose.openArtist(HARBOR_ARTIST)
        perform(
            PersonNoticeInteraction.OPEN_PERSON_DISCOGS_NOTICE,
            action = { compose.onNodeWithText(DISCOGS_NOTICE).performClick() },
            shows = { assertEquals(DISCOGS_PAGE, compose.openedAddress()) },
        )
    }

    @Test
    fun theDiscogsNoticeUnderAWholeListOpensThePageWithTheData() {
        // Discogs named an album only past the ones the page shows.
        list(albumsShown = 2, wholeListDiscogsPage = Uri.parse(DISCOGS_PAGE))
        compose.openArtist(HARBOR_ARTIST)
        compose.onNodeWithText(DISCOGS_NOTICE).assertDoesNotExist()
        compose.clickText("See all")
        perform(
            PersonNoticeInteraction.OPEN_PERSON_DISCOGS_NOTICE,
            action = { compose.onNodeWithText(DISCOGS_NOTICE).performClick() },
            shows = { assertEquals(DISCOGS_PAGE, compose.openedAddress()) },
        )
    }
}
