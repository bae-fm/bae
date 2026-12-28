package fm.bae.app.ui.settings

import android.app.Application
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isDialog
import androidx.compose.ui.test.isToggleable
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.test.core.app.ApplicationProvider
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.DisplayError
import fm.bae.app.LocalBugReports
import fm.bae.app.data.LiveValue
import fm.bae.app.fakecore.FakeAppHandle
import fm.bae.app.fakecore.FakeDeviceStorageSubscription
import fm.bae.app.fakecore.FakeSettings
import fm.bae.app.formatFileSize
import fm.bae.app.openTestLibrary
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.navigation.LibraryDestination
import kotlinx.coroutines.CompletableDeferred
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeLibraryClosing
import uniffi.bae_bridge_settings.BridgeCacheLimitChoice
import uniffi.bae_bridge_settings.BridgeDeviceStorage
import uniffi.bae_bridge_settings.DeviceStorageSubscription
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException

/**
 * The Storage row of Settings says the total the phone keeps once core has measured it. The Storage page shows
 * "From before the reset" only while a reset's data is here and turns Clear cache off while the cache is empty; its
 * rows ask for the changes they name.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class SettingsStorageTest {
    @get:Rule
    val compose = createComposeRule()

    private val context = ApplicationProvider.getApplicationContext<Application>()

    @Test
    fun theSummaryIsNoneBeforeTheFirstMeasurement() {
        assertNull(storageSummary(null, context))
    }

    @Test
    fun theSummaryIsNoneWhileTheLastReadFailed() {
        assertNull(storageSummary(LiveValue.Failed(DisplayError("couldn't measure")), context))
    }

    @Test
    fun theSummaryIsTheTotalOnThisPhone() {
        assertEquals("${size(3_860_000_000)} on this phone", storageSummary(LiveValue.Current(BridgeFixtures.deviceStorage()), context))
    }

    @Test
    fun theTotalCountsWhatAResetKept() {
        val storage = BridgeFixtures.deviceStorage(beforeReset = 540_000_000uL)

        assertEquals("${size(4_400_000_000)} on this phone", storageSummary(LiveValue.Current(storage), context))
    }

    @Test
    fun theSettingsListShowsTheStorageRowUnderTransfersAndOpensIt() {
        val pushed = mutableListOf<LibraryDestination>()
        compose.setContent {
            TestTheme {
                AndroidSettingsList(
                    summaries = mutableStateOf(summaries(storage = "3.9 GB on this phone")),
                    onBack = {},
                    onOpen = {},
                    onPush = pushed::add,
                )
            }
        }

        compose.onNodeWithText("3.9 GB on this phone").assertExists()
        compose.onNodeWithText("Storage").performScrollTo().performClick()

        assertEquals(listOf<LibraryDestination>(LibraryDestination.Storage), pushed)
    }

    @Test
    fun theStorageRowHasNoSecondLineBeforeTheFirstMeasurement() {
        compose.setContent {
            TestTheme { AndroidSettingsList(summaries = mutableStateOf(summaries(storage = null)), onBack = {}, onOpen = {}, onPush = {}) }
        }

        compose.onNodeWithText("Storage").assertExists()
        compose.onNodeWithText("on this phone", substring = true).assertDoesNotExist()
    }

    @Test
    fun fromBeforeTheResetShowsOnlyWhileAResetKeptData() {
        var storage: BridgeDeviceStorage by mutableStateOf(BridgeFixtures.deviceStorage())
        compose.setContent { TestTheme { Page(storage) } }

        compose.onNodeWithText("Delete this data").assertDoesNotExist()

        storage = BridgeFixtures.deviceStorage(beforeReset = 540_000_000uL)
        compose.waitForIdle()
        compose.onNodeWithText("Delete this data").assertExists()
        compose.onNodeWithText("${size(540_000_000)} · nothing uses it").assertExists()
    }

    @Test
    fun clearCacheIsOffWhileTheCacheIsEmpty() {
        val empty = BridgeFixtures.deviceStorage().copy(cache = 0uL, canClearCache = false)
        var cleared = 0
        compose.setContent { TestTheme { Page(empty, onClearCache = { cleared++ }) } }

        compose.onNodeWithText("Clear cache").assertIsNotEnabled()
        compose.onNodeWithText("Clear cache").performScrollTo().performClick()

        assertEquals(0, cleared)
    }

    @Test
    fun clearCacheNamesTheCacheAndAsksToClearIt() {
        var cleared = 0
        compose.setContent { TestTheme { Page(BridgeFixtures.deviceStorage(), onClearCache = { cleared++ }) } }

        // The row names the cache's size, as the legend line of the bar does.
        compose.onAllNodesWithText(size(1_200_000_000)).assertCountEquals(2)
        compose.onNodeWithText("Clear cache").performScrollTo().performClick()

        assertEquals(1, cleared)
    }

    @Test
    fun keepUpToNamesTheLimit() {
        compose.setContent { TestTheme { Page(BridgeFixtures.deviceStorage()) } }

        compose.onNodeWithText("Keep up to").assertExists()
        compose.onNodeWithText(size(20_000_000_000)).assertExists()
    }

    @Test
    fun theKeepUpToDialogOffersEveryLimitAndChoosesOne() {
        val storage = BridgeFixtures.deviceStorage()
        val chosen = mutableListOf<BridgeCacheLimitChoice>()
        compose.setContent {
            TestTheme {
                AndroidDialog(onDismissRequest = {}, parts = keepUpToParts(storage.cacheLimits, storage.cacheLimit.choice, chosen::add, {}))
            }
        }

        for (gigabytes in listOf(1L, 5L, 10L, 20L, 50L)) {
            compose.onNode(inDialog(size(gigabytes * 1_000_000_000))).assertExists()
        }
        compose.onNode(inDialog(size(5_000_000_000))).performClick()

        assertEquals(listOf(BridgeCacheLimitChoice.GB5), chosen)
    }

    @Test
    fun theDeleteDialogNamesTheBytesAndAnswersCancelAndDelete() {
        var deleted = 0
        var dismissed = 0
        compose.setContent {
            TestTheme {
                AndroidDialog(
                    onDismissRequest = {},
                    parts = deleteBeforeResetParts(540_000_000uL, onConfirm = { deleted++ }, onDismiss = { dismissed++ }),
                )
            }
        }

        compose.onNode(inDialog("Delete this data?")).assertExists()
        compose
            .onNode(
                inDialog("bae will delete 540 MB from this phone. You cannot get this data back. Your library stays as it is."),
            ).assertExists()
        compose.onNode(inDialog("Cancel")).performClick()
        assertEquals(0 to 1, deleted to dismissed)

        compose.onNode(inDialog("Delete")).performClick()
        assertEquals(1 to 1, deleted to dismissed)
    }

    @Test
    fun theScreenFollowsCoresMeasurementAndRunsEachRowsCommand() {
        val handle = StorageHandle()
        val session = openTestLibrary(handle)
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(
                    LocalBugReports provides session.bugs,
                ) { AndroidSettingsStorageContainer(session = session, onBack = {}, onPush = {}) }
            }
        }

        compose.onNodeWithText("Clear cache").assertDoesNotExist()
        handle.storage.subscription.deliver(BridgeFixtures.deviceStorage(beforeReset = 540_000_000uL))
        compose.waitForIdle()

        compose.onNodeWithText("Clear cache").performScrollTo().performClick()
        compose.onNode(isToggleable()).performScrollTo().performClick()
        compose.onNodeWithText("Keep up to").performScrollTo().performClick()
        compose.onNode(inDialog(size(5_000_000_000))).performClick()
        compose.onNodeWithText("Delete this data").performScrollTo().performClick()
        compose.onNode(inDialog("Delete")).performClick()
        compose.waitForIdle()

        assertEquals(
            listOf("clearCache", "setAskBeforeUnpinning(false)", "setCacheLimit(GB5)", "deleteDataFromBeforeReset"),
            handle.storage.calls,
        )
        compose.onNode(inDialog("Delete this data?")).assertDoesNotExist()
    }

    @Test
    fun theRowStaysOffWithItsSizeWhileTheDeletionRuns() {
        val handle = StorageHandle()
        val deletion = CompletableDeferred<Unit>()
        handle.storage.deletion = deletion
        val session = openTestLibrary(handle)
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(
                    LocalBugReports provides session.bugs,
                ) { AndroidSettingsStorageContainer(session = session, onBack = {}, onPush = {}) }
            }
        }
        handle.storage.subscription.deliver(BridgeFixtures.deviceStorage(beforeReset = 540_000_000uL))
        compose.waitForIdle()

        compose.onNodeWithText("Delete this data").performScrollTo().performClick()
        compose.onNode(inDialog("Delete")).performClick()
        // Core's measurement stops counting the data as the deletion starts.
        handle.storage.subscription.deliver(BridgeFixtures.deviceStorage())
        compose.waitForIdle()

        compose.onNodeWithText("Delete this data").assertIsNotEnabled()
        compose.onNodeWithText("${size(540_000_000)} · nothing uses it").assertExists()

        deletion.complete(Unit)
        compose.waitForIdle()

        compose.onNodeWithText("Delete this data").assertDoesNotExist()
    }

    @Test
    fun aFailedReadShowsItsErrorInPlaceOfThePage() {
        val handle = StorageHandle()
        val session = openTestLibrary(handle)
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(
                    LocalBugReports provides session.bugs,
                ) { AndroidSettingsStorageContainer(session = session, onBack = {}, onPush = {}) }
            }
        }

        handle.storage.subscription.fail(BridgeException.Diagnostic(BridgeErrorCategory.Network, "offline"))
        compose.waitForIdle()

        compose.onNodeWithText("failed").assertExists()
        compose.onNodeWithText("Clear cache").assertDoesNotExist()
    }

    private fun size(bytes: Long) = context.formatFileSize(bytes)

    private fun inDialog(text: String) = hasText(text) and hasAnyAncestor(isDialog())

    @Composable
    private fun Page(
        storage: BridgeDeviceStorage,
        asksBeforeUnpinning: Boolean = true,
        onClearCache: () -> Unit = {},
    ) = AndroidSettingsStorage(
        storage = storage,
        asksBeforeUnpinning = asksBeforeUnpinning,
        onBack = {},
        onClearCache = onClearCache,
        onKeepUpTo = {},
        onOpenReleases = {},
        onAskBeforeUnpinning = {},
        onDeleteBeforeReset = {},
    )

    private fun summaries(storage: String?) =
        SettingsSummaries(
            appearance = "System · Midnight · Pink",
            library = "Home music · Synced",
            playback = "Off",
            transfers = "3 pins at once",
            storage = storage,
            about = "Version 0.0-dev",
        )

    /** A handle whose [StorageSettings] records the storage commands. */
    private class StorageHandle(
        val storage: StorageSettings = StorageSettings(),
    ) : FakeAppHandle(settings = storage) {
        override fun closeLibrary(closing: BridgeLibraryClosing?) = Unit

        override fun close() = Unit
    }

    /** Settings that record the storage commands in the order they arrive. */
    private class StorageSettings : FakeSettings() {
        val subscription = FakeDeviceStorageSubscription()
        val calls = mutableListOf<String>()

        /** What a deletion of the data from before a reset waits for; it ends at once without one. */
        var deletion: CompletableDeferred<Unit>? = null

        override fun subscribeDeviceStorage(): DeviceStorageSubscription = subscription

        override suspend fun clearCache() {
            calls += "clearCache"
        }

        override suspend fun setCacheLimit(choice: BridgeCacheLimitChoice) {
            calls += "setCacheLimit(${choice.name})"
        }

        override suspend fun deleteDataFromBeforeReset() {
            calls += "deleteDataFromBeforeReset"
            deletion?.await()
        }

        override suspend fun setAskBeforeUnpinning(enabled: Boolean) {
            calls += "setAskBeforeUnpinning($enabled)"
        }
    }
}
