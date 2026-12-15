package fm.bae.app.core

import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasProgressBarRangeInfo
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeDown
import androidx.compose.ui.test.swipeUp
import androidx.compose.ui.unit.height
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.BrowseFakeApp
import fm.bae.app.HANG_GUARD_MS
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.NEWEST_ALBUM
import fm.bae.app.fakecore.BrowseLibrary
import fm.bae.app.session.AppSessionHolder
import fm.bae.app.ui.settings.syncLineText
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeSyncStatusWord
import uniffi.bae_bridge_shared.BridgeSyncTone

/**
 * Each interaction with the library's album grid but opening an album, in the app's own activity on a fake core.
 * [AlbumDetailOpensTest] opens an album from its card.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BrowseFakeApp::class, qualifiers = "w411dp-h914dp")
class LibraryGridInteractionTest : InteractionOnFake() {
    @Test
    fun aScrollShrinksTheHeading() {
        openLibrary(NEWEST_ALBUM)
        val fullHeight = compose.onNodeWithText("Albums").getUnclippedBoundsInRoot().height

        // The heading's height follows the fling and an animation, so the clock moves only as far as the test says.
        compose.mainClock.autoAdvance = false

        perform(
            Interaction.SCROLL_ALBUMS,
            action = {
                compose.list().performTouchInput { swipeUp() }
                compose.mainClock.advanceTimeBy(FLING_AND_HEADING_END_MS)
            },
            shows = {
                compose.onNodeWithText(NEWEST_ALBUM).assertDoesNotExist()
                assertTrue(compose.onNodeWithText("Albums").getUnclippedBoundsInRoot().height < fullHeight)
            },
        )
    }

    @Test
    fun anArtistsHeadingOpensTheArtist() {
        openLibrary(NEWEST_ALBUM)
        compose.chooseInMoreMenu("Group by artist")

        perform(
            Interaction.OPEN_GROUP_ARTIST,
            action = { compose.clickText(HARBOR_ARTIST) },
            shows = {
                compose.assertOnAPage()
                compose.onNodeWithText(HARBOR_ARTIST).assertIsDisplayed()
                assertEquals(BrowseLibrary.personId(HARBOR_ARTIST), handle.people().personHeadsRead.last())
            },
        )
    }

    @Test
    fun thePinnedStripOpensItsArtist() {
        openLibrary(NEWEST_ALBUM)
        compose.chooseInMoreMenu("Group by artist")
        // The first group's second row at the top: its full heading has scrolled away, and the strip is pinned.
        compose.list().performScrollToIndex(3)
        compose.waitForIdle()

        perform(
            Interaction.OPEN_PINNED_ARTIST,
            action = { compose.onNodeWithText(HARBOR_ARTIST).performClick() },
            shows = {
                compose.assertOnAPage()
                compose.onNodeWithText(HARBOR_ARTIST).assertIsDisplayed()
                assertEquals(BrowseLibrary.personId(HARBOR_ARTIST), handle.people().personHeadsRead.last())
            },
        )
    }

    @Test
    fun aPullShowsTheRetryUntilItsPassHasAnswered() {
        openLibrary(NEWEST_ALBUM)
        val retrying = hasProgressBarRangeInfo(ProgressBarRangeInfo.Indeterminate)
        // The retry's answer waits for the test, so the spinner stays to be looked at.
        answers.hold("retryNow")

        perform(
            Interaction.PULL_TO_RETRY_SYNC,
            action = {
                compose.list().performTouchInput { swipeDown() }
                handle.sync().syncStatus.deliver(
                    BridgeFixtures.syncStatus(BridgeSyncStatusWord.SYNCING, "core.sync.syncing", BridgeSyncTone.NEUTRAL),
                )
                compose.waitForIdle()
                compose.waitUntil(HANG_GUARD_MS) { compose.onAllNodes(retrying).fetchSemanticsNodes().isNotEmpty() }
                compose.onNodeWithText(syncLine()).assertIsDisplayed()
                handle.sync().syncStatus.deliver(
                    BridgeFixtures.syncStatus(BridgeSyncStatusWord.SYNCED, "core.sync.synced", BridgeSyncTone.SUCCESS),
                )
                answers.handOnHeld("retryNow")
            },
            shows = {
                compose.onNode(retrying).assertDoesNotExist()
                compose.onNodeWithText(NEWEST_ALBUM).assertIsDisplayed()
                assertEquals(1, handle.sync().retriedNow)
            },
        )
    }

    /** The words of what sync is doing, which show under the pull's spinner. */
    private fun syncLine(): String {
        val session = checkNotNull(AppSessionHolder.currentSession())
        return checkNotNull(syncLineText(compose.activity, session.syncStatusStore.line.value))
    }

    private companion object {
        /** Longer than the fling of one swipe and the heading's animation after it. */
        const val FLING_AND_HEADING_END_MS = 5_000L
    }
}
