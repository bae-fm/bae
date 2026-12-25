package fm.bae.app.core

import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isDialog
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.FIRST_PART
import fm.bae.app.NEWEST_WORKS_ALBUM
import fm.bae.app.SECOND_PART
import fm.bae.app.SUITE
import fm.bae.app.SUITE_ALBUM
import fm.bae.app.UNLISTED_WORK
import fm.bae.app.WORKS_PLAYLIST
import fm.bae.app.WorksFakeApp
import fm.bae.app.fakecore.QueueCall
import fm.bae.app.fakecore.WorksLibrary
import fm.bae.app.suiteTrack
import fm.bae.app.ui.components.BAR_SUBJECT_TAG
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * The person's interactions with a work's page, in the app's own activity over the fake core: [SUITE]'s page, opened from
 * its composer's, with its two parts, the two releases that perform them and their recordings.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = WorksFakeApp::class, qualifiers = "w411dp-h914dp")
class WorkPageInteractionTest : InteractionOnFake() {
    private val first = suiteTrack(SUITE_ALBUM, 1)
    private val second = suiteTrack(SUITE_ALBUM, 2)
    private val third = suiteTrack(SUITE_ALBUM, 3)

    @Before
    fun openTheWork() {
        openLibrary(NEWEST_WORKS_ALBUM)
        compose.openSuite()
    }

    /** Scrolls the page to the recording [track], which starts below the screen. */
    private fun scrollTo(track: String) {
        compose.list().performScrollToNode(hasText(track))
        compose.waitForIdle()
    }

    private fun longPress(track: String) {
        scrollTo(track)
        compose.onNodeWithText(track).performTouchInput { longClick() }
        compose.waitForIdle()
    }

    private fun chooseOnRecording(
        track: String,
        item: String,
    ) {
        longPress(track)
        compose.clickText(item)
    }

    /** [text] in the sheet that is open over the page. */
    private fun inSheet(text: String) = compose.onAllNodes(hasText(text) and hasAnyAncestor(isDialog()))

    /** Fails unless the page shows the album [SUITE_ALBUM] in place of the work. */
    private fun showsTheAlbum() {
        compose.onNodeWithText("Recordings").assertDoesNotExist()
        compose.onNodeWithText(second).assertIsDisplayed()
        compose.assertOnAPage()
    }

    @Test
    fun aWorkThatLeavesTheLibrarySaysSo() {
        handle.people().removeWork(handle.people().workHeadsRead.last())

        compose.onNodeWithText("This work is not in your library anymore.").assertIsDisplayed()
        compose.onNodeWithText(FIRST_PART).assertDoesNotExist()
    }

    @Test
    fun backReturnsToTheComposersPage() {
        val counter = compose.counting { compose.tapBack() }

        compose.onNodeWithText("See all").assertIsDisplayed()
        compose.onNodeWithText("Recordings").assertDoesNotExist()
        assertWithinBudget(Interaction.CLOSE_WORK, counter)
    }

    @Test
    fun aScrollPastTheHeaderShowsTheWorkInTheBar() {
        // A screen reader skips the bar's title while the page's header shows.
        val readByNoOne = SemanticsMatcher.keyIsDefined(SemanticsProperties.InvisibleToUser)
        compose.onNodeWithTag(BAR_SUBJECT_TAG).assert(readByNoOne)

        val counter = compose.counting { compose.list().performTouchInput { swipeUp() } }

        compose.onNodeWithTag(BAR_SUBJECT_TAG).assertIsDisplayed().assert(!readByNoOne)
        compose.onNodeWithText(FIRST_PART).assertDoesNotExist()
        assertWithinBudget(Interaction.SCROLL_WORK, counter)
    }

    @Test
    fun aTapOnAPartOpensThePart() {
        val counter = compose.counting { compose.onNodeWithText(FIRST_PART).performClick() }

        compose.onNodeWithText("Releases").assertIsDisplayed()
        compose.onNodeWithText(SECOND_PART).assertDoesNotExist()
        compose.onNodeWithText("Works").assertDoesNotExist()
        compose.onNodeWithText(UNLISTED_WORK).assertDoesNotExist()
        assertWithinBudget(Interaction.OPEN_WORK_PART, counter)
    }

    @Test
    fun aTapOnAReleaseOpensItsAlbum() {
        val counter = compose.counting { compose.onNodeWithText(SUITE_ALBUM).performClick() }

        showsTheAlbum()
        assertWithinBudget(Interaction.OPEN_ALBUM_FROM_WORK, counter)
    }

    @Test
    fun aTapOnARecordingOpensItsAlbum() {
        scrollTo(third)
        val counter = compose.counting { compose.onNodeWithText(third).performClick() }

        showsTheAlbum()
        compose.onNodeWithText(third).assertIsDisplayed()
        assertWithinBudget(Interaction.OPEN_RECORDING, counter)
    }

    @Test
    fun aLongPressOnARecordingShowsItsMenu() {
        scrollTo(first)
        val counter = compose.counting { compose.onNodeWithText(first).performTouchInput { longClick() } }

        listOf("Play", "Play next", "Add to queue", "Add to playlist…", "Credits", "Go to album").forEach {
            compose.onNodeWithText(it).assertIsDisplayed()
        }
        assertWithinBudget(Interaction.OPEN_RECORDING_MENU, counter)
    }

    @Test
    fun aRecordingsPlayItemPlaysIt() {
        longPress(first)

        val counter = compose.counting { compose.onNodeWithText("Play").performClick() }

        compose.onNode(hasContentDescription("Now playing, $first", substring = true)).assertIsDisplayed()
        assertEquals(listOf(Triple(WorksLibrary.RELEASE_ID, WorksLibrary.trackId(1), false)), handle.playback.playReleaseCalls)
        assertWithinBudget(Interaction.PLAY_RECORDING, counter)
    }

    /** Plays [first], then puts [second] in Up next. */
    private fun playWithOneTrackUpNext() {
        chooseOnRecording(first, "Play")
        chooseOnRecording(second, "Add to queue")
    }

    /**
     * Opens the queue, which lists Up next above what is playing from [SUITE_ALBUM], so [third] is there twice; returns
     * where the first [second] and the first [third] start.
     */
    private fun topsInTheQueue(): Pair<Float, Float> {
        compose.onNodeWithContentDescription("Queue").performClick()
        compose.waitForIdle()
        inSheet(third).assertCountEquals(2)
        val top = { track: String ->
            inSheet(track)
                .onFirst()
                .fetchSemanticsNode()
                .positionInRoot.y
        }
        return top(second) to top(third)
    }

    @Test
    fun aRecordingsPlayNextItemPutsItAtTheFrontOfUpNext() {
        playWithOneTrackUpNext()
        longPress(third)

        val counter = compose.counting { compose.onNodeWithText("Play next").performClick() }

        val (secondTop, thirdTop) = topsInTheQueue()
        assertTrue("$third at $thirdTop is not above $second at $secondTop", thirdTop < secondTop)
        assertEquals(
            listOf(QueueCall.AddToQueue(listOf(WorksLibrary.trackId(2))), QueueCall.AddNext(listOf(WorksLibrary.trackId(3)))),
            handle.playback.queueCalls,
        )
        assertWithinBudget(Interaction.PLAY_RECORDING_NEXT, counter)
    }

    @Test
    fun aRecordingsAddToQueueItemPutsItAtTheEndOfUpNext() {
        playWithOneTrackUpNext()
        longPress(third)

        val counter = compose.counting { compose.onNodeWithText("Add to queue").performClick() }

        val (secondTop, thirdTop) = topsInTheQueue()
        assertTrue("$second at $secondTop is not above $third at $thirdTop", secondTop < thirdTop)
        assertEquals(
            listOf(QueueCall.AddToQueue(listOf(WorksLibrary.trackId(2))), QueueCall.AddToQueue(listOf(WorksLibrary.trackId(3)))),
            handle.playback.queueCalls,
        )
        assertWithinBudget(Interaction.QUEUE_RECORDING, counter)
    }

    @Test
    fun aRecordingsAddToPlaylistItemOpensTheSheetOfThePlaylists() {
        longPress(first)

        val counter = compose.counting { compose.onNodeWithText("Add to playlist…").performClick() }

        compose.onNodeWithText(WORKS_PLAYLIST).assertIsDisplayed()
        assertWithinBudget(Interaction.OPEN_ADD_RECORDING_TO_PLAYLIST, counter)
    }

    @Test
    fun aRecordingsCreditsItemShowsItsCredits() {
        longPress(first)

        val counter = compose.counting { compose.onNodeWithText("Credits").performClick() }

        inSheet("Track 1").assertCountEquals(1)
        inSheet(FIRST_PART).assertCountEquals(1)
        assertWithinBudget(Interaction.OPEN_RECORDING_CREDITS, counter)
    }

    @Test
    fun aRecordingsGoToAlbumItemOpensItsAlbum() {
        longPress(third)

        val counter = compose.counting { compose.onNodeWithText("Go to album").performClick() }

        showsTheAlbum()
        assertWithinBudget(Interaction.GO_TO_RECORDING_ALBUM, counter)
    }
}
