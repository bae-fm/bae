package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToNode
import fm.bae.app.BAND_MEMBER
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BandFakeApp
import fm.bae.app.HARBOR_ALBUM
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_people.BridgeMembershipSection
import uniffi.bae_bridge_people.BridgePeopleList

/** The person's taps between a band's page and a member's, over the fake core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BandFakeApp::class, qualifiers = "w411dp-h914dp")
class PersonMembershipInteractionTest : PersonInteraction() {
    @Before
    fun openTheBand() {
        openBrowseLibrary()
        peoplePages.seedLink(personId(HARBOR_ARTIST))
        compose.openArtist(HARBOR_ARTIST)
        compose.list().performScrollToNode(hasText(BAND_MEMBER))
        compose.waitForIdle()
    }

    @Test
    fun aTapOnAMemberOpensTheirPage() {
        perform(
            Interaction.OPEN_MEMBER_FROM_BAND,
            action = { compose.onNodeWithText(BAND_MEMBER).performClick() },
            shows = {
                compose.onNodeWithText("Member of").assertIsDisplayed()
                compose.onNodeWithText(HARBOR_ARTIST).assertIsDisplayed()
                compose.onNodeWithText(HARBOR_ALBUM).assertDoesNotExist()
                assertEquals(personId(BAND_MEMBER), people.personHeadsRead.last())
                assertEquals(listOf(personId(HARBOR_ARTIST), personId(BAND_MEMBER)), people.personPagesOpened)
                assertEquals(listOf(personId(HARBOR_ARTIST)), people.personPagesClosed)
                assertEquals(
                    BridgePeopleList.PersonSection(personId(BAND_MEMBER), BridgeMembershipSection.MEMBER_OF),
                    peoplePages.sectionReads.last(),
                )
            },
        )
    }

    @Test
    fun aTapOnABandOpensItsPage() {
        compose.clickText(BAND_MEMBER)
        perform(
            Interaction.OPEN_BAND_FROM_MEMBER,
            action = { compose.onNodeWithText(HARBOR_ARTIST).performClick() },
            shows = {
                compose.onNodeWithText("Member of").assertDoesNotExist()
                compose.onNodeWithText(HARBOR_ALBUM).assertIsDisplayed()
                assertEquals(personId(HARBOR_ARTIST), people.personHeadsRead.last())
            },
        )
    }
}
