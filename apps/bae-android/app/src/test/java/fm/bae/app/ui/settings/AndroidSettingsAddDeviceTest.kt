package fm.bae.app.ui.settings

import android.app.Application
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BugReports
import fm.bae.app.LocalBugReports
import fm.bae.app.LocalErrorDisplays
import fm.bae.app.NoErrorDisplays
import fm.bae.app.fakecore.FakeAddDeviceStatusSubscription
import fm.bae.app.fakecore.FakeSettings
import fm.bae.app.fakecore.PullChannel
import fm.bae.app.ui.TestTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_settings.AddDeviceStatusSubscription
import uniffi.bae_bridge_settings.BridgeAddDevice
import uniffi.bae_bridge_settings.BridgeAddDeviceEnd
import uniffi.bae_bridge_settings.BridgeAddDeviceRequest
import uniffi.bae_bridge_settings.BridgeAddDeviceRequestInfo
import uniffi.bae_bridge_settings.BridgeAddDeviceStatus
import uniffi.bae_bridge_settings.NoHandle
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException

/**
 * While Add device shows the code it follows the pairing, says so once a new device is added, says why while it
 * can't read the pairing's status, and ends the pairing when it closes.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class AndroidSettingsAddDeviceTest {
    @get:Rule
    val compose = createComposeRule()

    /** Settings that keep the pairing followed and its subscription, so the test delivers what the live read would. */
    private class PairingSettings : FakeSettings() {
        val adding = BridgeAddDevice(id = "pairing-1", code = "CVP1 CODE", qrText = "CVP1-CODE")
        var followed: String? = null

        /** What following the pairing throws, or null when it starts. */
        var followFailure: BridgeException? = null
        var subscription: FakeAddDeviceStatusSubscription? = null
        val ended = mutableListOf<String>()

        override suspend fun addDevice() = adding

        override fun followAddDevice(pairing: String): AddDeviceStatusSubscription {
            followFailure?.let { throw it }
            followed = pairing
            return FakeAddDeviceStatusSubscription().also { subscription = it }
        }

        override suspend fun endAddDevice(pairing: String) {
            ended += pairing
            // coven forgets an ended pairing, so the pairing's live read delivers Forgotten.
            subscription?.pulls?.deliver(BridgeAddDeviceStatus.Forgotten)
        }
    }

    private var shown by mutableStateOf(true)

    /** The computer that keeps the library, while it does not answer. */
    private var computerAway by mutableStateOf<String?>(null)

    /** Shows the dialog over [settings] until it is dismissed or [shown] goes false. */
    private fun showDialog(settings: PairingSettings) {
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(
                    LocalBugReports provides BugReports(),
                    LocalErrorDisplays provides NoErrorDisplays,
                ) {
                    if (shown) {
                        AndroidSettingsAddDevice(
                            settings = settings,
                            computerAway = { computerAway },
                            onDismiss = { shown = false },
                        )
                    }
                }
            }
        }
        compose.waitForIdle()
    }

    /** Shows the dialog over [settings], and returns the status reads of the pairing it follows. */
    private fun followedStatuses(settings: PairingSettings): PullChannel<BridgeAddDeviceStatus> {
        showDialog(settings)
        return checkNotNull(settings.subscription) { "the dialog follows the pairing" }.pulls
    }

    private fun PullChannel<BridgeAddDeviceStatus>.hand(status: BridgeAddDeviceStatus) {
        deliver(status)
        compose.waitForIdle()
    }

    private fun PullChannel<BridgeAddDeviceStatus>.failRead() {
        fail(READ_FAILURE)
        compose.waitForIdle()
    }

    /** The dialog says why the status can't be read, offering nothing but Done. */
    private fun assertSaysWhy() {
        compose.onNodeWithText(FAILED_LINE).assertIsDisplayed()
        compose.onNodeWithText("Done").assertIsDisplayed()
        compose.onNodeWithText("Copy code").assertDoesNotExist()
        compose.onNodeWithText("Add").assertDoesNotExist()
        compose.onNodeWithText("Decline").assertDoesNotExist()
    }

    @Test
    fun theDialogSaysWhenThePersonsNewDeviceIsAddedAndEndsThePairingWhenItCloses() {
        val settings = PairingSettings()
        val statuses = followedStatuses(settings)
        assertEquals("the dialog follows the pairing its code came with", settings.adding.id, settings.followed)

        // The live read's first value: no request has come yet.
        statuses.deliver(BridgeAddDeviceStatus.Waiting(request = null))
        compose.waitForIdle()
        // The QR code takes the dialog's width, so what follows it is scrolled to.
        compose.onNodeWithText("Copy code").performScrollTo().assertIsDisplayed()

        statuses.deliver(BridgeAddDeviceStatus.Ended(BridgeAddDeviceEnd.Added(name = "New Phone")))
        compose.waitForIdle()
        compose.onNodeWithText("New Phone added").assertIsDisplayed()
        compose.onNodeWithText("Copy code").assertDoesNotExist()

        shown = false
        compose.waitForIdle()
        assertTrue("closing the dialog ends the subscription", statuses.cancelled)
        assertEquals("closing the dialog ends the pairing", listOf(settings.adding.id), settings.ended)
    }

    @Test
    fun closingTheDialogStopsItsStatusBeforeItEndsThePairing() {
        val settings = PairingSettings()
        val statuses = followedStatuses(settings)
        statuses.deliver(BridgeAddDeviceStatus.Waiting(request = null))
        compose.waitForIdle()

        shown = false
        compose.waitForIdle()
        assertEquals(listOf(settings.adding.id), settings.ended)
        assertEquals(
            "the dialog never takes the Forgotten status that ending the pairing delivers",
            BridgeAddDeviceStatus.Forgotten,
            statuses.untaken(),
        )
    }

    /** The code stays while the computer that keeps the library is away, over what the new device waits for. */
    @Test
    fun theDialogSaysThatTheComputerDoesNotAnswerWhileItDoesNot() {
        followedStatuses(PairingSettings()).hand(BridgeAddDeviceStatus.Waiting(request = null))
        compose.onNodeWithText("Ana’s Mac does not answer").assertDoesNotExist()

        computerAway = "Ana’s Mac"
        compose.waitForIdle()
        compose.onNodeWithText("Ana’s Mac does not answer").performScrollTo().assertIsDisplayed()
        compose.onNodeWithText("Copy code").performScrollTo().assertIsDisplayed()

        computerAway = null
        compose.waitForIdle()
        compose.onNodeWithText("Ana’s Mac does not answer").assertDoesNotExist()
    }

    @Test
    fun aForgottenPairingSaysItsCodeHasEnded() {
        followedStatuses(PairingSettings()).hand(BridgeAddDeviceStatus.Forgotten)
        compose.onNodeWithText("This code has ended").assertIsDisplayed()
        compose.onNodeWithText("Choose Add device again for a new one.").assertIsDisplayed()
    }

    /** The dialog stays open on [lines], with Done, when the pairing ends as [end]. */
    private fun assertSays(
        end: BridgeAddDeviceEnd,
        vararg lines: String,
    ) {
        followedStatuses(PairingSettings()).hand(BridgeAddDeviceStatus.Ended(end))
        lines.forEach { compose.onNodeWithText(it).assertIsDisplayed() }
        compose.onNodeWithText("Done").assertIsDisplayed()
    }

    @Test
    fun anExpiredPairingSaysSoInsteadOfClosing() =
        assertSays(
            BridgeAddDeviceEnd.Expired,
            "This code has ended",
            "Choose Add device again for a new one.",
        )

    @Test
    fun aRefusedPairingSaysSoInsteadOfClosing() =
        assertSays(
            BridgeAddDeviceEnd.Refused,
            "The new device’s request was refused, so it was not added. Try again with a new code.",
        )

    @Test
    fun aDeclinedPairingClosesTheDialog() {
        followedStatuses(PairingSettings()).hand(BridgeAddDeviceStatus.Ended(BridgeAddDeviceEnd.Declined))
        assertTrue("a declined pairing closes the dialog", !shown)
    }

    @Test
    fun aFailedReadTakesTheCodesPlaceUntilTheStatusReadsAgain() {
        val statuses = followedStatuses(PairingSettings())
        statuses.hand(BridgeAddDeviceStatus.Waiting(request = null))

        statuses.failRead()
        assertSaysWhy()

        statuses.hand(BridgeAddDeviceStatus.Waiting(request = null))
        compose.onNodeWithText("Copy code").performScrollTo().assertIsDisplayed()
        compose.onNodeWithText(FAILED_LINE).assertDoesNotExist()
    }

    @Test
    fun aFailedReadTakesTheRequestsPlace() {
        val statuses = followedStatuses(PairingSettings())
        statuses.hand(BridgeAddDeviceStatus.Waiting(request = addDeviceRequest()))
        compose.onNodeWithText("Add").assertIsDisplayed()

        statuses.failRead()
        assertSaysWhy()
        compose.onNodeWithText("412 778").assertDoesNotExist()
    }

    @Test
    fun aFailedReadTakesThePlaceOfTheDeviceBeingAdded() {
        val statuses = followedStatuses(PairingSettings())
        statuses.hand(BridgeAddDeviceStatus.Approved(deviceName = "New Phone"))
        compose.onNodeWithText("Adding New Phone…").assertIsDisplayed()

        statuses.failRead()
        assertSaysWhy()
        compose.onNodeWithText("Adding New Phone…").assertDoesNotExist()
    }

    @Test
    fun aFailedReadLeavesTheAddedDeviceShowing() {
        val statuses = followedStatuses(PairingSettings())
        statuses.hand(BridgeAddDeviceStatus.Ended(BridgeAddDeviceEnd.Added(name = "New Phone")))

        statuses.failRead()
        compose.onNodeWithText("New Phone added").assertIsDisplayed()
        compose.onNodeWithText(FAILED_LINE).assertDoesNotExist()
    }

    @Test
    fun aPairingThatCannotBeFollowedSaysWhyAndEndsWhenTheDialogCloses() {
        val settings = PairingSettings()
        settings.followFailure = READ_FAILURE

        showDialog(settings)
        assertSaysWhy()
        assertEquals("the pairing stays while the dialog is open", emptyList<String>(), settings.ended)

        compose.onNodeWithText("Done").performClick()
        compose.waitForIdle()
        assertEquals("closing the dialog ends the pairing", listOf(settings.adding.id), settings.ended)
    }

    /** A new device's request, as core hands it on. */
    private fun addDeviceRequest() =
        object : BridgeAddDeviceRequest(NoHandle) {
            override fun info() = BridgeAddDeviceRequestInfo(deviceName = "New Phone", confirmation = "412 778")
        }

    private companion object {
        val READ_FAILURE = BridgeException.Diagnostic(BridgeErrorCategory.Network, "offline")

        /** The line [NoErrorDisplays] gives a bridge error. */
        const val FAILED_LINE = "failed"
    }
}
