@file:OptIn(androidx.compose.ui.test.ExperimentalTestApi::class)

package fm.bae.app.core

import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isSelectable
import androidx.compose.ui.test.isSelected
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.HANG_GUARD_MS
import fm.bae.app.SettingsFakeApp
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.fakecore.SettingsCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowLog
import uniffi.bae_bridge_settings.BridgeCacheLimitChoice
import uniffi.bae_bridge_transfers.BridgePhoneReleaseFilter

/** Each interaction with the Storage screen and the releases it lists, in the app's own activity over the fake core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = SettingsFakeApp::class, qualifiers = "w411dp-h914dp")
class StorageInteractionTest : SettingsInteraction() {
    private fun openStorage() {
        compose.openSettings()
        compose.clickText("Storage")
        compose.waitForText("Keep up to")
    }

    @Test
    fun theStorageRowShowsWhatThePhoneKeeps() {
        compose.openSettings()

        val counter =
            compose.counting {
                compose.clickText("Storage")
                compose.waitForText("Keep up to")
            }

        compose.onNodeWithText("Clear cache").assertIsDisplayed()
        compose.onNodeWithText("Releases").assertIsDisplayed()
        assertWithinBudget(Interaction.OPEN_STORAGE, counter)
    }

    @Test
    fun theKeepUpToRowOffersSizesAndShowsTheOnePicked() {
        openStorage()
        val unselected = !isSelected() and isSelectable()

        val counter =
            compose.counting {
                compose.clickText("Keep up to")
                val choice = compose.onAllNodes(unselected)[0]
                val label =
                    checkNotNull(choice.fetchSemanticsNode().config.getOrNull(SemanticsProperties.Text)) {
                        "the size's radio shows a text"
                    }.joinToString { it.text }
                choice.performClick()
                compose.waitUntilDoesNotExist(isSelectable(), HANG_GUARD_MS)
                compose.waitUntilShows(hasText(label))
            }

        assertEquals(listOf(SettingsCall.CacheLimit(BridgeCacheLimitChoice.GB1)), settings.calls)
        assertWithinBudget(Interaction.SET_CACHE_LIMIT, counter)
    }

    @Test
    fun theSwitchChangesWhetherUnpinningAsksFirst() {
        openStorage()

        val counter = compose.counting { compose.toggle("Ask before unpinning") }

        assertEquals(listOf(false), settings.askBeforeUnpinningCalls)
        assertWithinBudget(Interaction.TOGGLE_ASK_BEFORE_UNPINNING, counter)
    }

    @Test
    fun theReleasesRowListsTheLibrarysReleases() {
        openStorage()

        val counter =
            compose.counting {
                compose.clickText("Releases")
                compose.waitForText(TWELVE_DISC_ALBUM)
            }

        compose.onNodeWithText("Not pinned").assertIsDisplayed()
        assertEquals(listOf(BridgePhoneReleaseFilter.ALL), checkNotNull(handle.transfers().phoneReleases).views)
        assertWithinBudget(Interaction.OPEN_RELEASES, counter)
    }

    @Test
    fun aReleaseCountWithoutItsTotalShowsAsAFailedReadAndIsReported() {
        openStorage()
        checkNotNull(handle.transfers().phoneReleases).countsTotal = false

        compose.clickText("Releases")
        compose.waitForText("Could not load your releases.")

        val report = ShadowLog.getLogsForTag("bae.BugReports").single()
        assertEquals("bug: Read the release list failed", report.msg.lineSequence().first())
    }

    @Test
    fun theNotPinnedFilterListsTheReleasesNoDeviceHasPinned() {
        openStorage()
        compose.clickText("Releases")
        compose.waitForText(TWELVE_DISC_ALBUM)

        val counter =
            compose.counting {
                compose.clickText("Not pinned")
                compose.waitForText(TWELVE_DISC_ALBUM)
            }

        compose.onNodeWithText(TWELVE_DISC_ALBUM).assertIsDisplayed()
        assertEquals(BridgePhoneReleaseFilter.NOT_PINNED, checkNotNull(handle.transfers().phoneReleases).views.last())
        assertWithinBudget(Interaction.FILTER_RELEASES, counter)
    }

    @Test
    fun cancelClosesTheKeepUpToDialog() {
        openStorage()
        compose.clickText("Keep up to")

        val counter = compose.counting { compose.clickText("Cancel") }

        compose.onNodeWithText("Cancel").assertDoesNotExist()
        assertWithinBudget(Interaction.CANCEL_CACHE_LIMIT, counter)
    }

    @Test
    fun thePinnedFilterListsNoReleaseWhileNoneIsPinned() {
        openStorage()
        compose.clickText("Releases")
        compose.waitForText(TWELVE_DISC_ALBUM)

        val counter =
            compose.counting {
                compose.clickText("Pinned")
                compose.waitForText("No releases")
            }

        compose.onNodeWithText(TWELVE_DISC_ALBUM).assertDoesNotExist()
        assertEquals(BridgePhoneReleaseFilter.PINNED, checkNotNull(handle.transfers().phoneReleases).counts.last())
        assertWithinBudget(Interaction.FILTER_PINNED_RELEASES, counter)
    }

    @Test
    fun theAllFilterListsEveryReleaseAgain() {
        openStorage()
        compose.clickText("Releases")
        compose.waitForText(TWELVE_DISC_ALBUM)
        compose.clickText("Pinned")
        compose.waitForText("No releases")

        val counter =
            compose.counting {
                compose.clickText("All")
                compose.waitForText(TWELVE_DISC_ALBUM)
            }

        compose.onNodeWithText("No releases").assertDoesNotExist()
        assertEquals(BridgePhoneReleaseFilter.ALL, checkNotNull(handle.transfers().phoneReleases).views.last())
        assertWithinBudget(Interaction.FILTER_ALL_RELEASES, counter)
    }
}
