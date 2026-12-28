package fm.bae.app.core

import android.net.Uri
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotDisplayed
import androidx.compose.ui.test.click
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasAnyDescendant
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import fm.bae.app.BAND_MEMBER
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.HARBOR_ALBUM
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.HARBOR_COMPOSER
import fm.bae.app.HARBOR_TRACK
import fm.bae.app.HARBOR_WORK
import fm.bae.app.MARA_ARTIST
import fm.bae.app.PeopleFakeApp
import fm.bae.app.fakecore.BrowseLibrary
import fm.bae.app.fakecore.PeopleLibrary
import fm.bae.app.fakecore.PersonSectionModel
import fm.bae.app.plainCreditText
import fm.bae.app.ui.components.BAR_SUBJECT_TAG
import fm.bae.app.ui.work.Interaction
import fm.bae.app.ui.work.PersonNoticeInteraction
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowLog
import uniffi.bae_bridge_people.BridgeMembershipDiscogsPages
import uniffi.bae_bridge_people.BridgePeopleList
import uniffi.bae_bridge_people.BridgePeopleListRows
import uniffi.bae_bridge_people.BridgePersonMember
import uniffi.bae_bridge_people.BridgePersonSection
import uniffi.bae_bridge_people.BridgePersonSectionKind
import uniffi.bae_bridge_people.BridgePersonSource
import uniffi.bae_bridge_people.BridgePersonWork
import uniffi.bae_bridge_shared.BridgeAlbumAppearance

/**
 * The person's interactions with an artist's or a composer's page and its See all screens over the fake core.
 * [HARBOR_ARTIST] has three albums, which the phone lists on the artist's page. A test of See all gives the page six,
 * of which the phone lists five.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = PeopleFakeApp::class, qualifiers = "w411dp-h914dp")
class PersonPageInteractionTest : PersonInteraction() {
    private companion object {
        /** The sixth of [HARBOR_ARTIST]'s albums by title, which only the See all screen lists. */
        const val UNLISTED_ALBUM = "Stone Ladle Garden"
        const val LISTED_ALBUM = "Night Kettle Ferry"

        /** The albums a See all test adds to the browse library's, which sort before [LISTED_ALBUM]. */
        val MORE_ALBUMS = listOf("Cold Harbor Thimble", "Juniper Ledger Songs", "Mill Kettle Waltz")
        const val SEE_ALL_TITLE = "Albums · $HARBOR_ARTIST"
        const val OTHER_NAME = "H. K. Choir"
        const val WIKIPEDIA_LINK = "https://en.wikipedia.org/wiki/Harbor_Kettle_Choir"
        const val OTHER_LINK = "https://example.test/harbor-kettle-choir"

        const val DISCOGS_NOTICE = "Data provided by Discogs."
        const val DISCOGS_PAGE = "https://www.discogs.com/artist/1"

        /** Longer than the four lines the page shows before More. */
        val BIO = (1..12).joinToString("\n") { "Harbor Kettle Choir sang in harbor number $it." }
    }

    @Before
    fun openTheLibrary() {
        openBrowseLibrary()
    }

    /** Gives [HARBOR_ARTIST]'s page six albums, one more than the page lists, so that it offers See all. */
    private fun giveTheArtistSixAlbums() {
        val browsed = BrowseLibrary.albums.filter { plainCreditText(it.artistLine) == HARBOR_ARTIST }
        val more = MORE_ALBUMS.map { BridgeFixtures.album("album-$it", it) }
        val albums = (browsed + more).sortedBy { it.title }.map { BridgeAlbumAppearance(it, false, null) }
        peoplePages.setSections(
            personId(HARBOR_ARTIST),
            listOf(PeopleLibrary.albumSection(BridgePersonSectionKind.Albums, albums)),
        )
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
        giveTheArtistSixAlbums()
        compose.openArtist(HARBOR_ARTIST)
        compose.clickText("See all")

        peoplePages.remove(personId(HARBOR_ARTIST))

        compose.onNodeWithText("This person is not in your library anymore.").assertIsDisplayed()
        compose.onNodeWithText(UNLISTED_ALBUM).assertDoesNotExist()
    }

    @Test
    fun aTapOnAnArtistInTheListOpensTheirPage() {
        giveTheArtistSixAlbums()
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

    @Test
    fun aTapOnTheDiscogsNoticeOpensItsPage() {
        peoplePages.describe(
            personId(HARBOR_ARTIST),
            names = emptyList(),
            bio = BIO,
            links = emptyList(),
            source = BridgePersonSource.DISCOGS,
            discogsPage = Uri.parse(DISCOGS_PAGE),
        )
        compose.openArtist(HARBOR_ARTIST)
        compose.onNodeWithText("From Discogs").assertDoesNotExist()
        perform(
            PersonNoticeInteraction.OPEN_PERSON_DISCOGS_NOTICE,
            action = { compose.onNodeWithText(DISCOGS_NOTICE).performClick() },
            shows = { assertEquals(DISCOGS_PAGE, compose.openedAddress()) },
        )
    }

    @Test
    fun theMembersDiscogsNoticeOpensThePageWithTheData() {
        val page = Uri.parse(DISCOGS_PAGE)
        val members = PeopleLibrary.memberSection(BridgePersonSectionKind.Members, BAND_MEMBER, page)
        peoplePages.setSections(personId(HARBOR_ARTIST), listOf(members))
        compose.openArtist(HARBOR_ARTIST)
        perform(
            PersonNoticeInteraction.OPEN_PERSON_DISCOGS_NOTICE,
            action = { compose.onNodeWithText(DISCOGS_NOTICE).performClick() },
            shows = { assertEquals(DISCOGS_PAGE, compose.openedAddress()) },
        )
    }

    @Test
    fun membersWithNothingFromDiscogsHaveNoNotice() {
        val members = PeopleLibrary.memberSection(BridgePersonSectionKind.Members, BAND_MEMBER)
        peoplePages.setSections(personId(HARBOR_ARTIST), listOf(members))
        compose.openArtist(HARBOR_ARTIST)
        compose.onNodeWithText(BAND_MEMBER).assertExists()
        compose.onNodeWithText(DISCOGS_NOTICE).assertDoesNotExist()
    }

    @Test
    fun aBioFromAnotherSourceHasNoDiscogsNotice() {
        openDescribedArtist()
        compose.onNodeWithText("From Wikipedia").assertExists()
        compose.onNodeWithText(DISCOGS_NOTICE).assertDoesNotExist()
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
        giveTheArtistSixAlbums()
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
        giveTheArtistSixAlbums()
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
        giveTheArtistSixAlbums()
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

    /** The work [number] of a numbered list of works, or with [part] its part of that number. */
    private fun workRow(
        number: Int,
        part: Int = 0,
    ): BridgePersonWork {
        val pageWorkId = "numbered-work-$number"
        val title = if (part == 0) "Work $number" else "Work $number.$part"
        val summary = BridgeFixtures.workSummary("$pageWorkId-$part", title)
        return BridgePersonWork((number * 10 + part).toLong(), summary, part > 0, pageWorkId)
    }

    private fun member(number: Int) = BridgePersonMember("member-$number", "Member $number", null, emptyList())

    private fun membersSection(
        kind: BridgePersonSectionKind,
        members: List<BridgePersonMember>,
        most: Int,
    ) = PersonSectionModel(
        BridgePersonSection(kind, members.size.toULong(), members.size.toULong(), most.toULong(), false),
        BridgePeopleListRows.PersonMembers(members, members.size.toULong(), BridgeMembershipDiscogsPages(null, null)),
    )

    /** The section under the one a test scrolls into, with rows enough to put that one's last row on top. */
    private val below = membersSection(BridgePersonSectionKind.MemberOf, (0 until 20).map(::member), most = 20)

    /** Opens [HARBOR_COMPOSER]'s page with [section], scrolled to the middle of the row at its item [item]. */
    private fun openIntoTheRow(
        section: PersonSectionModel,
        item: Int,
    ) {
        peoplePages.setSections(personId(HARBOR_COMPOSER), listOf(section, below))
        compose.openComposer(HARBOR_COMPOSER)
        compose.list().performScrollToIndex(item)
        compose.waitForIdle()
        compose.list().performSemanticsAction(SemanticsActions.ScrollBy) { it(0f, 20f) }
        compose.waitForIdle()
    }

    private fun topOf(row: String) = compose.onNodeWithText(row).getUnclippedBoundsInRoot().top

    /**
     * [section]'s rows arrive with one more above the row [row], then the sections, then the count of [items] items:
     * the row keeps its place after each.
     */
    private fun arriveAbove(
        interaction: Interaction,
        section: PersonSectionModel,
        row: String,
        items: Int,
        size: Int,
    ) {
        val composer = personId(HARBOR_COMPOSER)
        val kind = section.section.kind
        val top = topOf(row)
        perform(
            interaction,
            action = {
                peoplePages.answerSectionRows(composer, kind, section.rows, movedBy = 1)
                compose.waitForIdle()
                assertEquals(top, topOf(row))
                peoplePages.answerSections(composer, listOf(section.section, below.section))
                compose.waitForIdle()
                assertEquals(top, topOf(row))
                peoplePages.answerSectionCount(composer, kind, rows = size, items = items)
            },
            shows = { assertEquals(top, topOf(row)) },
        )
    }

    @Test
    fun aPartAboveTheLastShownRowLeavesTheTopRowInPlace() {
        // Seven works with two parts each, so the page shows the first five's fifteen rows.
        val works = (0..6).flatMap { number -> (0..2).map { workRow(number, it) } }
        // The head and the heading are the items above the rows.
        openIntoTheRow(PeopleLibrary.workSection(works, shown = 15), item = 16)
        val more = works.toMutableList().apply { add(3, workRow(0, part = 3)) }

        arriveAbove(
            Interaction.SYNC_PART_ON_A_PERSON_PAGE,
            PeopleLibrary.workSection(more, shown = 16),
            row = "Work 4.2",
            items = 7,
            size = 22,
        )
    }

    @Test
    fun aMemberThatArrivesBeforeItsSectionCountsItLeavesTheTopRowInPlace() {
        val three = (100 until 103).map(::member)
        openIntoTheRow(membersSection(BridgePersonSectionKind.Members, three, most = 5), item = 4)

        arriveAbove(
            Interaction.SYNC_MEMBER_ON_A_PERSON_PAGE,
            membersSection(BridgePersonSectionKind.Members, listOf(member(200)) + three, most = 5),
            row = "Member 102",
            items = 4,
            size = 4,
        )
    }

    @Test
    fun aFirstWindowShorterThanItsSectionLeavesTheSectionItsPlaces() {
        val composer = personId(HARBOR_COMPOSER)
        val kind = BridgePersonSectionKind.Members
        val five = (100 until 105).map(::member)
        peoplePages.setSections(composer, listOf(membersSection(kind, five, most = 5), below))
        // The window answers three of the five rows.
        peoplePages.answerSectionRows(
            composer,
            kind,
            BridgePeopleListRows.PersonMembers(five.take(3), 5uL, BridgeMembershipDiscogsPages(null, null)),
            movedBy = 0,
        )
        compose.openComposer(HARBOR_COMPOSER)
        val under = topOf("Member of")

        peoplePages.answerSectionRows(
            composer,
            kind,
            BridgePeopleListRows.PersonMembers(five, 5uL, BridgeMembershipDiscogsPages(null, null)),
            movedBy = 0,
        )
        compose.waitForIdle()

        assertEquals(under, topOf("Member of"))
    }

    @Test
    fun aMemberThatLeavesBeforeTheCountLeavesNoBlankRow() {
        val composer = personId(HARBOR_COMPOSER)
        val kind = BridgePersonSectionKind.Members
        val three = (100 until 103).map(::member)
        val two = membersSection(kind, three.take(2), most = 5)
        peoplePages.setSections(composer, listOf(membersSection(kind, three, most = 5), below))
        compose.openComposer(HARBOR_COMPOSER)
        val under = topOf("Member of")
        val pitch = topOf("Member 101") - topOf("Member 100")

        peoplePages.answerSectionRows(composer, kind, two.rows, movedBy = 0)
        compose.waitForIdle()
        assertEquals(under - pitch, topOf("Member of"))

        peoplePages.answerSectionCount(composer, kind, rows = 2, items = 2)
        compose.waitForIdle()
        assertEquals(under - pitch, topOf("Member of"))

        peoplePages.answerSections(composer, listOf(two.section, below.section))
        compose.waitForIdle()
        assertEquals(under - pitch, topOf("Member of"))
    }

    @Test
    fun theLastMemberThatLeavesBeforeTheSectionsLeavesNoBlankRow() {
        val composer = personId(HARBOR_COMPOSER)
        val kind = BridgePersonSectionKind.Members
        peoplePages.setSections(composer, listOf(membersSection(kind, listOf(member(100)), most = 5), below))
        compose.openComposer(HARBOR_COMPOSER)
        val under = topOf("Member of")
        val pitch = topOf("Member 1") - topOf("Member 0")

        peoplePages.answerSectionRows(
            composer,
            kind,
            BridgePeopleListRows.PersonMembers(emptyList(), 0uL, BridgeMembershipDiscogsPages(null, null)),
            movedBy = 0,
        )
        compose.waitForIdle()

        assertEquals(under - pitch, topOf("Member of"))
    }

    @Test
    fun aSectionThatDeliversAnotherListsRowsShowsAFailedReadAndReportsIt() {
        val composer = personId(HARBOR_COMPOSER)
        val kind = BridgePersonSectionKind.Members
        peoplePages.setSections(composer, listOf(membersSection(kind, listOf(member(100)), most = 5), below))
        peoplePages.answerSectionRows(composer, kind, BridgePeopleListRows.ComposerPage(emptyList()), movedBy = 0)

        compose.openComposer(HARBOR_COMPOSER)

        compose.waitForText("Could not load this person")
        val report = ShadowLog.getLogsForTag("bae.BugReports").single()
        assertEquals("bug: Read a person's section failed", report.msg.lineSequence().first())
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
