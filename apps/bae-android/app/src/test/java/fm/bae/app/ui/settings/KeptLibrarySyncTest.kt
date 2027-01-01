package fm.bae.app.ui.settings

import android.app.Application
import android.content.Context
import androidx.compose.foundation.layout.Column
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.test.core.app.ApplicationProvider
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.NoErrorDisplays
import fm.bae.app.coreString
import fm.bae.app.data.SyncLine
import fm.bae.app.data.SyncStatusStore
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.welcome.ResettingScreen
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeStorageLocation
import uniffi.bae_bridge_shared.BridgeStoredAt
import uniffi.bae_bridge_shared.BridgeSyncCause
import uniffi.bae_bridge_shared.BridgeSyncTone
import uniffi.bae_bridge_shared.bridgeResetWords
import uniffi.bae_bridge_sync.BridgeCloudHome
import uniffi.bae_bridge_sync.BridgeComputerRoute
import java.util.Date

/** What the Sync page says about a library that one of the person's computers keeps. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class KeptLibrarySyncTest {
    @get:Rule
    val compose = createComposeRule()

    private val context: Context get() = ApplicationProvider.getApplicationContext()

    /** The page names the computer and how this device reaches it, and shows that section while it does. */
    @Test
    fun theComputersSectionShowsWhileThisDeviceReachesIt() {
        val status = SyncStatusStore()
        status.applyRoute(BridgeComputerRoute.LOCAL_NETWORK)
        compose.setContent {
            TestTheme { SyncPage(status) }
        }

        compose.onNodeWithText("Kept on Ana’s Mac").assertIsDisplayed()
        compose.onNodeWithText("On your local network").assertIsDisplayed()
        compose.onNodeWithText("Cloud home").assertDoesNotExist()

        status.applyRoute(BridgeComputerRoute.INTERNET)
        compose.onNodeWithText("Over the internet").assertIsDisplayed()

        status.applyRoute(null)
        compose.onNodeWithText("Kept on Ana’s Mac").assertDoesNotExist()
        compose.onNodeWithText("Restore code").assertIsDisplayed()
    }

    /** A reset loads the library from the computer, and says so as it asks and as it starts. */
    @Test
    fun aResetNamesTheComputerItLoadsFrom() {
        val words = bridgeResetWords(BridgeStoredAt.Computer(COMPUTER))
        compose.mainClock.autoAdvance = false
        compose.setContent {
            TestTheme {
                Column {
                    Text(checkNotNull(deviceResetParts(context.coreString(words.question), "", onConfirm = {}, onDismiss = {}).title))
                    ResettingScreen(status = mutableStateOf(null), steps = null, resetting = words.running)
                }
            }
        }

        compose.mainClock.advanceTimeByFrame()
        compose.onNodeWithText("Reset from Ana’s Mac?").assertIsDisplayed()
        compose.onNodeWithText("Resetting from Ana’s Mac…").assertIsDisplayed()
    }

    /** The printed page says where the library is, and what its code cannot do. */
    @Test
    fun thePrintedPageSaysTheCodeNeedsTheComputer() {
        val page = RestoreCodePage.of(context, "code", BridgeStorageLocation.OwnComputer(COMPUTER), Date(0))

        assertEquals("Kept on Ana’s Mac", page.location)
        assertEquals(
            "To add a new device, open bae on it and choose Scan code to scan this, or Enter code to type the code. " +
                "The new device connects to Ana’s Mac, so this code cannot bring your library back if you lose " +
                "Ana’s Mac. Anyone who has this page and can reach Ana’s Mac can open your library: keep it " +
                "somewhere private.",
            page.keep,
        )
    }

    /** The store names the computer while it does not answer, and no computer in another state. */
    @Test
    fun theLineNamesTheComputerThatDoesNotAnswer() {
        val synced = BridgeFixtures.syncStatus("core.sync.synced", BridgeSyncTone.SUCCESS).shown
        val away = synced.copy(cause = BridgeSyncCause.ComputerNotReached(COMPUTER, null, unsentChanges = false))

        assertEquals(COMPUTER, SyncLine.Read(away).computerAway)
        assertNull(SyncLine.Read(synced).computerAway)
        assertNull(SyncLine.Checking.computerAway)
    }
}

private const val COMPUTER = "Ana’s Mac"

/** The library synced with the computer, which this device reaches by [route]. */
private fun SyncStatusStore.applyRoute(route: BridgeComputerRoute?) =
    apply(
        BridgeFixtures
            .syncStatus("core.sync.synced", BridgeSyncTone.SUCCESS)
            .copy(cloudHome = BridgeCloudHome.KeptOn(COMPUTER, route)),
        NoErrorDisplays,
    )

/** The Sync page of the library, over [status]. */
@Composable
private fun SyncPage(status: SyncStatusStore) {
    val line by status.line.collectAsState()
    val route by status.route.collectAsState()
    AndroidSettingsSync(
        line = { line },
        notices = {},
        location = { BridgeStorageLocation.OwnComputer(COMPUTER) },
        route = { route },
        access = { null },
        keyLine = { null },
        onReplaceKey = {},
        onDismissKeyLine = {},
        restoreCode = { RestoreCodeState.Loading },
        onBack = {},
        onFix = {},
        onShowRestoreCode = {},
        onHideRestoreCode = {},
        onPrintRestoreCode = { _, _ -> },
    )
}
