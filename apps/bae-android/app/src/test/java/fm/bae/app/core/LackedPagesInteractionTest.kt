package fm.bae.app.core

import android.net.Uri
import androidx.compose.ui.test.assertHasNoClickAction
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.HARBOR_ALBUM
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.HARBOR_TRACK
import fm.bae.app.HARBOR_WORK
import fm.bae.app.MARA_ARTIST
import fm.bae.app.PeopleFakeApp
import fm.bae.app.creditLineNamed
import fm.bae.app.fakecore.BrowseLibrary
import fm.bae.app.fakecore.PeopleLibrary
import fm.bae.app.ui.work.LackedPageInteraction
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_albums.BridgeCreditsSection
import uniffi.bae_bridge_albums.BridgeDetailsCredit
import uniffi.bae_bridge_albums.BridgeDetailsWork
import uniffi.bae_bridge_albums.BridgeKeptLackedAlbum
import uniffi.bae_bridge_albums.BridgeLackedAlbum
import uniffi.bae_bridge_albums.BridgeLackedAlbumContent
import uniffi.bae_bridge_albums.BridgeLackedTrack
import uniffi.bae_bridge_albums.BridgeLackedTrackGroup
import uniffi.bae_bridge_albums.BridgeNameLink
import uniffi.bae_bridge_albums.BridgeTrackCredits
import uniffi.bae_bridge_albums.BridgeWorksHeading
import uniffi.bae_bridge_people.BridgeKeptLackedWork
import uniffi.bae_bridge_people.BridgeLackedItem
import uniffi.bae_bridge_people.BridgeLackedWork
import uniffi.bae_bridge_people.BridgeLackedWorkContent
import uniffi.bae_bridge_people.BridgeLackedWorkPart
import uniffi.bae_bridge_people.BridgeLackedWorkWriter
import uniffi.bae_bridge_people.BridgeListedWork
import uniffi.bae_bridge_people.BridgePersonSectionKind
import uniffi.bae_bridge_shared.BridgeCreditRole
import uniffi.bae_bridge_shared.BridgePersonLink
import uniffi.bae_bridge_shared.BridgeTermLabel
import uniffi.bae_bridge_shared.BridgeWorkPage

/**
 * The person's taps on an album and on a work that the library lacks, on a person's page: each opens the page with
 * what the catalogs say about it, over the fake core.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = PeopleFakeApp::class, qualifiers = "w411dp-h914dp")
class LackedPagesInteractionTest : PersonInteraction() {
    private companion object {
        const val ALBUM = "Salt Lantern"
        const val WORK = "Unwritten Reach"
        const val TRACK = "Lamp Oil"
        const val PART = "I. Ford"
        const val CREDITED_WORK = "Harbor Study"
        const val LACKED_PART_KEY = "ford"
        const val PART_OF_THE_PART = "II. Weir"

        const val ALBUM_WORDS = "$ALBUM, 1968, Not in your library"
        const val WORK_WORDS = "$WORK, $HARBOR_ARTIST, Not in your library"
        const val NOT_IN_LIBRARY = "Not in your library"
        const val VIEW_IN_LIBRARY = "View in library"
    }

    @Before
    fun openTheLibrary() {
        openBrowseLibrary()
        peoplePages.setSections(
            personId(HARBOR_ARTIST),
            listOf(
                PeopleLibrary.albumSection(
                    BridgePersonSectionKind.Albums,
                    emptyList(),
                    listOf(BridgeLackedItem("salt-lantern", ALBUM, 1968u, null, null)),
                ),
                PeopleLibrary.listedWorkSection(
                    listOf(BridgeListedWork.Lacked(BridgeLackedItem("unwritten-reach", WORK, null, HARBOR_ARTIST, null))),
                    shown = 1,
                ),
            ),
        )
    }

    private fun giveAlbum(
        held: String?,
        sections: List<BridgeCreditsSection> = emptyList(),
    ) {
        handle.albums().lackedAlbums["salt-lantern"] =
            BridgeLackedAlbum(
                title = ALBUM,
                year = 1968,
                coverUrl = null,
                catalogs = emptyList(),
                heldAlbumId = held,
                content =
                    BridgeLackedAlbumContent.Kept(
                        BridgeKeptLackedAlbum(
                            artistLine = creditLineNamed(HARBOR_ARTIST),
                            discogsPage = null,
                            trackGroups =
                                listOf(
                                    BridgeLackedTrackGroup(
                                        heading = null,
                                        tracks = listOf(BridgeLackedTrack("1", TRACK, null, null)),
                                        secondColumnStart = null,
                                    ),
                                ),
                            sections = sections,
                        ),
                    ),
            )
    }

    @Test
    fun aLackedAlbumsRowOpensItsPageWithItsTracks() {
        giveAlbum(held = null)
        compose.openArtist(HARBOR_ARTIST)

        perform(
            LackedPageInteraction.OPEN_LACKED_ALBUM,
            action = { compose.onNodeWithContentDescription(ALBUM_WORDS).performClick() },
            shows = {
                compose.onNodeWithText(NOT_IN_LIBRARY).assertIsDisplayed()
                // A track of an album the library lacks plays nothing.
                compose.onNodeWithText(TRACK).assertIsDisplayed().assertHasNoClickAction()
            },
        )
        perform(
            LackedPageInteraction.CLOSE_LACKED_ALBUM,
            action = { compose.tapBack() },
            shows = { compose.onNodeWithContentDescription(ALBUM_WORDS).assertIsDisplayed() },
        )
    }

    @Test
    fun aLackedAlbumThatTheLibraryHasGainedLinksToIt() {
        val held = BrowseLibrary.albumId(HARBOR_ALBUM)
        giveAlbum(held = held)
        compose.openArtist(HARBOR_ARTIST)
        compose.onNodeWithContentDescription(ALBUM_WORDS).performClick()
        compose.waitForIdle()
        compose.onNodeWithText(NOT_IN_LIBRARY).assertDoesNotExist()

        perform(
            LackedPageInteraction.OPEN_ALBUM_FROM_LACKED_ALBUM,
            action = { compose.onNodeWithText(VIEW_IN_LIBRARY).performClick() },
            shows = { compose.onNodeWithText(HARBOR_ALBUM).assertIsDisplayed() },
        )
    }

    private fun lackedWork(
        title: String,
        parts: List<BridgeLackedWorkPart>,
        writers: List<BridgeLackedWorkWriter> = emptyList(),
        held: String? = null,
    ) = BridgeLackedWork(
        title = title,
        musicbrainzUrl = Uri.parse("https://example.com/work"),
        heldWorkId = held,
        content =
            BridgeLackedWorkContent.Kept(
                BridgeKeptLackedWork(workType = "Suite", writers = writers, parts = parts),
            ),
    )

    private fun lackedPart(title: String) = BridgeLackedWorkPart(BridgeWorkPage.Lacked(LACKED_PART_KEY), title, null)

    /** The page of [work], opened from the row of the work that the library lacks. */
    private fun openLackedWork(work: BridgeLackedWork) {
        handle.people().lackedWorks["unwritten-reach"] = work
        compose.openArtist(HARBOR_ARTIST)
        compose.onNodeWithContentDescription(WORK_WORDS).performClick()
        compose.waitForIdle()
    }

    /** The page of the album, which credits the work [CREDITED_WORK] with [page], opened from its row. */
    private fun openLackedAlbumCrediting(page: BridgeWorkPage) {
        val work = BridgeDetailsWork("credited", CREDITED_WORK, 0u, page, null, null)
        giveAlbum(held = null, sections = listOf(BridgeCreditsSection.Works(BridgeWorksHeading.WORK, listOf(work))))
        compose.openArtist(HARBOR_ARTIST)
        compose.onNodeWithContentDescription(ALBUM_WORDS).performClick()
        compose.waitForIdle()
    }

    @Test
    fun aLackedWorksRowOpensItsPageWithItsParts() {
        handle.people().lackedWorks["unwritten-reach"] = lackedWork(WORK, listOf(lackedPart(PART)))
        compose.openArtist(HARBOR_ARTIST)

        perform(
            LackedPageInteraction.OPEN_LACKED_WORK,
            action = { compose.onNodeWithContentDescription(WORK_WORDS).performClick() },
            shows = {
                compose.onNodeWithText("Suite · $NOT_IN_LIBRARY", useUnmergedTree = true).assertIsDisplayed()
                compose.onNodeWithText(PART).assertIsDisplayed()
            },
        )
        perform(
            LackedPageInteraction.CLOSE_LACKED_WORK,
            action = { compose.tapBack() },
            shows = { compose.onNodeWithContentDescription(WORK_WORDS).assertIsDisplayed() },
        )
    }

    @Test
    fun aWriterOnALackedWorksPageOpensTheirPage() {
        val writer =
            BridgeLackedWorkWriter(
                name = MARA_ARTIST,
                link = BridgePersonLink.Artist(personId(MARA_ARTIST)),
                picture = null,
                role = BridgeCreditRole(BridgeTermLabel.Verbatim("Composer"), emptyList()),
            )
        openLackedWork(lackedWork(WORK, emptyList(), writers = listOf(writer)))

        perform(
            LackedPageInteraction.OPEN_WRITER_FROM_LACKED_WORK,
            action = { compose.onNodeWithText(MARA_ARTIST).performClick() },
            shows = {
                compose.onAllNodesWithText(MARA_ARTIST).onFirst().assertIsDisplayed()
                compose.onNodeWithText("Composer").assertDoesNotExist()
            },
        )
        assertEquals(personId(MARA_ARTIST), people.personHeadsRead.last())
    }

    @Test
    fun aPartThatTheLibraryLacksOpensItsOwnPage() {
        handle.people().lackedWorks[LACKED_PART_KEY] = lackedWork(PART, listOf(lackedPart(PART_OF_THE_PART)))
        openLackedWork(lackedWork(WORK, listOf(lackedPart(PART))))

        perform(
            LackedPageInteraction.OPEN_LACKED_PART,
            action = { compose.onNodeWithText(PART).performClick() },
            shows = { compose.onNodeWithText(PART_OF_THE_PART).assertIsDisplayed() },
        )
    }

    @Test
    fun aPartThatTheLibraryHoldsOpensTheWork() {
        openLackedWork(lackedWork(WORK, listOf(BridgeLackedWorkPart(BridgeWorkPage.Held(BrowseLibrary.workId(HARBOR_WORK)), PART, null))))

        perform(
            LackedPageInteraction.OPEN_HELD_PART,
            action = { compose.onNodeWithText(PART).performClick() },
            shows = { compose.onAllNodesWithText(HARBOR_WORK).onFirst().assertIsDisplayed() },
        )
        assertEquals(BrowseLibrary.workId(HARBOR_WORK), people.workHeadsRead.last())
    }

    @Test
    fun aLackedWorkThatTheLibraryHasGainedLinksToIt() {
        openLackedWork(lackedWork(WORK, emptyList(), held = BrowseLibrary.workId(HARBOR_WORK)))
        compose.onNodeWithText(NOT_IN_LIBRARY, substring = true).assertDoesNotExist()

        perform(
            LackedPageInteraction.OPEN_WORK_FROM_LACKED_WORK,
            action = { compose.onNodeWithText(VIEW_IN_LIBRARY).performClick() },
            shows = { compose.onAllNodesWithText(HARBOR_WORK).onFirst().assertIsDisplayed() },
        )
        assertEquals(BrowseLibrary.workId(HARBOR_WORK), people.workHeadsRead.last())
    }

    @Test
    fun aWorkInALackedAlbumsCreditsThatTheLibraryHoldsOpensIt() {
        openLackedAlbumCrediting(BridgeWorkPage.Held(BrowseLibrary.workId(HARBOR_WORK)))

        perform(
            LackedPageInteraction.OPEN_HELD_WORK_FROM_LACKED_ALBUM,
            action = { compose.onNodeWithText(CREDITED_WORK, useUnmergedTree = true).performClick() },
            shows = { compose.onAllNodesWithText(HARBOR_WORK).onFirst().assertIsDisplayed() },
        )
        assertEquals(BrowseLibrary.workId(HARBOR_WORK), people.workHeadsRead.last())
    }

    @Test
    fun aMusicianInALackedAlbumsCreditsOpensTheirPage() {
        val musician = BridgeNameLink(MARA_ARTIST, BridgePersonLink.Artist(personId(MARA_ARTIST)), null)
        val credit =
            BridgeDetailsCredit(
                role = BridgeCreditRole(BridgeTermLabel.Verbatim("Piano"), emptyList()),
                people = listOf(musician),
                picture = null,
                tracks = null,
            )
        giveAlbum(held = null, sections = listOf(BridgeCreditsSection.Musicians(listOf(credit))))
        compose.openArtist(HARBOR_ARTIST)
        compose.onNodeWithContentDescription(ALBUM_WORDS).performClick()
        compose.waitForIdle()

        perform(
            LackedPageInteraction.OPEN_PERSON_FROM_LACKED_ALBUM,
            action = { compose.onNodeWithText(MARA_ARTIST).performClick() },
            shows = { compose.onNodeWithText(TRACK).assertDoesNotExist() },
        )
        assertEquals(personId(MARA_ARTIST), people.personHeadsRead.last())
    }

    @Test
    fun aWorkThatTheLibraryLacksInATracksCreditsOpensItsPage() {
        giveAlbum(held = BrowseLibrary.albumId(HARBOR_ALBUM))
        handle.people().lackedWorks[LACKED_PART_KEY] = lackedWork(CREDITED_WORK, listOf(lackedPart(PART_OF_THE_PART)))
        val trackId = BrowseLibrary.trackId(HARBOR_ALBUM)
        val work = BridgeDetailsWork("credited", CREDITED_WORK, 0u, BridgeWorkPage.Lacked(LACKED_PART_KEY), null, null)
        handle.albums().trackCredits[trackId] =
            BridgeTrackCredits(trackId, HARBOR_TRACK, "1", listOf(BridgeCreditsSection.Works(BridgeWorksHeading.WORK, listOf(work))))
        compose.openArtist(HARBOR_ARTIST)
        compose.onNodeWithContentDescription(ALBUM_WORDS).performClick()
        compose.waitForIdle()
        compose.onNodeWithText(VIEW_IN_LIBRARY).performClick()
        compose.waitForIdle()
        compose.onNodeWithText(HARBOR_TRACK).performTouchInput { longClick() }
        compose.waitForIdle()
        compose.onNodeWithText("Credits").performClick()
        compose.waitForIdle()

        perform(
            LackedPageInteraction.OPEN_LACKED_WORK_FROM_TRACK_CREDITS,
            action = { compose.onNodeWithText(CREDITED_WORK, useUnmergedTree = true).performClick() },
            shows = { compose.onNodeWithText(PART_OF_THE_PART).assertIsDisplayed() },
        )
    }

    @Test
    fun aWorkInALackedAlbumsCreditsThatTheLibraryLacksOpensItsPage() {
        handle.people().lackedWorks[LACKED_PART_KEY] = lackedWork(CREDITED_WORK, listOf(lackedPart(PART_OF_THE_PART)))
        openLackedAlbumCrediting(BridgeWorkPage.Lacked(LACKED_PART_KEY))

        perform(
            LackedPageInteraction.OPEN_LACKED_WORK_FROM_LACKED_ALBUM,
            action = { compose.onNodeWithText(CREDITED_WORK, useUnmergedTree = true).performClick() },
            shows = { compose.onNodeWithText(PART_OF_THE_PART).assertIsDisplayed() },
        )
    }
}
