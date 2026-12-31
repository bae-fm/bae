package fm.bae.app.core

import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.doubleClick
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isDialog
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeLeft
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.PeopleFakeApp
import fm.bae.app.fakecore.PersonCall
import fm.bae.app.fakecore.PersonPages
import fm.bae.app.ui.work.PersonLightboxInteraction
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_people.BridgeFetchedSource
import uniffi.bae_bridge_people.BridgePersonGallery
import uniffi.bae_bridge_people.BridgePersonGalleryGroup
import uniffi.bae_bridge_people.BridgePersonGalleryImage
import uniffi.bae_bridge_people.BridgePersonGalleryPicture
import uniffi.bae_bridge_shared.BridgeImageRef
import uniffi.bae_bridge_shared.BridgeLibraryImageType

/**
 * The person's interactions with the pictures an artist's photo opens, in the app's own activity over a fake core whose
 * lightbox shows what the test hands it.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = PeopleFakeApp::class, qualifiers = "w411dp-h914dp")
class PersonLightboxInteractionTest : PersonInteraction() {
    private companion object {
        const val KEPT = "Kept in your library"
        const val COMMONS = "From Wikimedia Commons"
        const val DISCOGS = "From Discogs"
    }

    private val artist get() = personId(HARBOR_ARTIST)

    /** The artist's round picture: a button with their name. */
    private val photo =
        hasContentDescription(HARBOR_ARTIST) and SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Button)

    private val stagedPicture = SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Image)

    @Before
    fun openTheLibrary() = openBrowseLibrary()

    /** Opens the page of the artist, who links a record when [linked] and has a photo when [pictured]. */
    private fun openPage(
        linked: Boolean = true,
        pictured: Boolean = false,
    ) {
        if (linked) peoplePages.seedLink(artist)
        if (pictured) peoplePages.seedTwoPictures(artist)
        compose.openArtist(HARBOR_ARTIST)
    }

    private fun openLightbox(gallery: BridgePersonGallery) {
        peoplePages.answerGallery(artist, gallery)
        compose.onNode(photo).performClick()
        compose.waitForIdle()
    }

    /** Waits until the lightbox shows a picture from where [caption] says, which the app reads off the main thread. */
    private fun shows(caption: String) {
        compose.waitUntilShows(hasText(caption))
        compose.waitUntilShows(hasContentDescription(caption) and stagedPicture)
    }

    private fun swipeOn() {
        compose.onNode(isDialog()).performTouchInput { swipeLeft() }
        compose.waitForIdle()
    }

    private fun picture(
        id: String,
        image: BridgePersonGalleryImage,
    ) = BridgePersonGalleryPicture(id = id, image = image, discogsPage = null, neighbours = null)

    private fun kept() =
        BridgePersonGalleryGroup.Library(
            listOf("person-picture-1", "person-picture-2").map {
                picture(it, BridgePersonGalleryImage.Kept(BridgeImageRef(it, it, BridgeLibraryImageType.PERSON_PICTURE)))
            },
        )

    /** [source]'s picture at [address]. */
    private fun from(
        source: BridgeFetchedSource,
        address: String,
    ) = BridgePersonGalleryGroup.Source(source, listOf(picture(address, BridgePersonGalleryImage.Source(source, address))))

    private fun commons() = from(BridgeFetchedSource.COMMONS, PersonPages.SOURCE_PICTURE)

    private fun discogs() = from(BridgeFetchedSource.DISCOGS, PersonPages.DISCOGS_SOURCE_PICTURE)

    /** [groups], opening on their first picture. */
    private fun pictures(vararg groups: BridgePersonGalleryGroup) =
        BridgePersonGallery.Pictures(
            groups = groups.toList(),
            opensOn =
                groups.firstNotNullOf { group ->
                    when (group) {
                        is BridgePersonGalleryGroup.Library -> group.pictures.first()
                        is BridgePersonGalleryGroup.Source -> group.pictures.first()
                        is BridgePersonGalleryGroup.Waiting -> null
                    }
                },
            showsStrip = true,
            keepsDiscogsLine = false,
        )

    @Test
    fun aTapOnThePhotoOpensThePicturesAndSwipesGoOnToEachSources() {
        openPage(pictured = true)
        peoplePages.answerGallery(artist, pictures(kept(), commons()))
        perform(
            PersonLightboxInteraction.OPEN_PERSON_LIGHTBOX,
            action = { compose.onNode(photo).performClick() },
            shows = {
                shows(KEPT)
                compose.onNodeWithText("Wikimedia Commons").assertIsDisplayed()
                assertEquals(PersonCall.Gallery(artist), peoplePages.calls.filterIsInstance<PersonCall.Gallery>().single())
            },
        )
        perform(PersonLightboxInteraction.SWIPE_PERSON_LIGHTBOX, action = { swipeOn() }, shows = { shows(KEPT) })
        swipeOn()
        shows(COMMONS)
    }

    @Test
    fun aPersonWithNoPhotoSeesTheirRecordsPicturesOrWordsThatThereAreNone() {
        openPage()
        openLightbox(BridgePersonGallery.Waiting)
        compose.onNodeWithContentDescription("Loading").assertIsDisplayed()

        peoplePages.answerGallery(artist, pictures(commons()))
        shows(COMMONS)

        peoplePages.answerGallery(artist, BridgePersonGallery.NoPictures)
        compose.waitUntilShows(hasText("No pictures of $HARBOR_ARTIST"))
        compose.onNodeWithText("Done").performClick()
        compose.waitUntilGone(isDialog())
        assertFalse(peoplePages.readsAGallery)
    }

    @Test
    fun aPersonWithNoRecordAndNoPhotoHasNoButton() {
        openPage(linked = false)
        compose.onNodeWithText(HARBOR_ARTIST).assertIsDisplayed()
        compose.onNode(photo).assertDoesNotExist()
    }

    @Test
    fun aSourceThatAnswersLaterLeavesThePictureThePersonLooksAt() {
        openPage()
        val asked = BridgePersonGalleryGroup.Waiting(BridgeFetchedSource.COMMONS)
        openLightbox(pictures(asked, discogs()))
        shows(DISCOGS)
        compose.onNodeWithText("Wikimedia Commons").assertIsDisplayed()
        compose.onNodeWithContentDescription("Loading").assertExists()

        peoplePages.answerGallery(artist, pictures(commons(), discogs()))
        compose.waitUntilGone(hasContentDescription("Loading"))
        shows(DISCOGS)

        // Core no longer lists the picture: the lightbox goes to the one core opens on.
        peoplePages.answerGallery(artist, pictures(commons()))
        shows(COMMONS)
    }

    @Test
    fun withNoPictureTheLightboxSaysWhy() {
        openPage()
        openLightbox(BridgePersonGallery.Unreachable(listOf(BridgeFetchedSource.COMMONS, BridgeFetchedSource.DISCOGS)))
        compose.onNodeWithText("bae cannot reach Wikimedia Commons or Discogs.").assertIsDisplayed()

        peoplePages.answerGallery(artist, BridgePersonGallery.DiscogsNeedsKey)
        compose.waitUntilShows(hasText("Needs a key"))
        compose.onNodeWithText("Discogs").assertIsDisplayed()
    }

    @Test
    fun aDoubleTapLeavesThePicturesSizeSoASwipeStillTurnsToTheNext() {
        openPage()
        openLightbox(pictures(commons(), discogs()))
        shows(COMMONS)
        compose.onNode(hasContentDescription(COMMONS) and stagedPicture).performTouchInput { doubleClick() }
        compose.waitForIdle()
        swipeOn()
        shows(DISCOGS)
    }

    @Test
    fun closeEndsTheReadThatAsksTheSources() {
        openPage()
        openLightbox(BridgePersonGallery.Waiting)
        assertTrue(peoplePages.readsAGallery)
        perform(
            PersonLightboxInteraction.CLOSE_PERSON_LIGHTBOX,
            action = { compose.onNodeWithContentDescription("Close").performClick() },
            shows = {
                compose.waitUntilGone(isDialog())
                assertFalse(peoplePages.readsAGallery)
            },
        )
    }
}
