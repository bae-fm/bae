package fm.bae.app.ui.welcome

import android.app.Application
import android.os.Looper
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BugReports
import fm.bae.app.NoErrorDisplays
import fm.bae.app.fakecore.FakeBridgeCancellation
import fm.bae.app.fakecore.NoJoinsHost
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeBootstrapResult
import uniffi.bae_bridge.BridgeCodeInfo
import uniffi.bae_bridge.BridgeCodeMetadata
import uniffi.bae_bridge.BridgeCodeS3Key
import uniffi.bae_bridge.BridgeJoinControl
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge.BridgeS3Credentials
import uniffi.bae_bridge.NoHandle
import uniffi.bae_bridge_shared.BridgeCancellation
import uniffi.bae_bridge_shared.BridgeCloudProvider
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeStorageFailure
import uniffi.bae_bridge_shared.BridgeStorageLocation

/** A restore or a pairing whose computer does not answer keeps the code to try again; another failure shows as it is. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class OnboardingUnansweredTest {
    /** A host whose restores and pairings fail with [failure], and which records the code of each. */
    private class FailingHost : NoJoinsHost() {
        var failure = storage(BridgeStorageFailure.ComputerNotReached)
        val asked = mutableListOf<String>()

        override suspend fun restoreFromCode(
            code: String,
            credentials: BridgeS3Credentials?,
            deviceName: String,
            setup: BridgeLibrarySetup,
            cancellation: BridgeCancellation,
        ): BridgeBootstrapResult {
            asked += code
            throw failure
        }

        override suspend fun joinWithPairing(
            code: String,
            credentials: BridgeS3Credentials?,
            deviceName: String,
            setup: BridgeLibrarySetup,
            control: BridgeJoinControl,
        ): BridgeBootstrapResult {
            asked += code
            throw failure
        }
    }

    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private val host = FailingHost()
    private val metadata =
        BridgeCodeMetadata(
            libraryId = "library-1",
            memberId = "member-1",
            provider = BridgeCloudProvider.OWN_COMPUTER,
            location = BridgeStorageLocation.OwnComputer("Ana’s Mac"),
            oauthAccess = null,
            s3Key = BridgeCodeS3Key.UNUSED,
        )
    private val flow =
        OnboardingFlow(
            scope,
            RuntimeEnvironment.getApplication(),
            OnboardingCore(
                host,
                NoErrorDisplays::display,
                BugReports(),
                CallCore(::fakeSetupStatus, ::FakeBridgeCancellation, ::unfakedOpenProgress, { BridgeJoinControl(NoHandle) }),
            ),
            null,
            null,
        ) {}
    private val enterCode = OnboardingStep.EnterCode(CodeEntry.NewDevice)

    @After
    fun endCalls() {
        scope.cancel()
    }

    private fun scan(info: BridgeCodeInfo) {
        flow.advance(enterCode, CODE, info, CodeSource.SCANNED)
        shadowOf(Looper.getMainLooper()).idle()
    }

    private fun unanswered(attempt: OnboardingStep.AskedCode) =
        OnboardingStep.EnterCode(CodeEntry.NewDevice, OnboardingStep.UnansweredCode(CODE, attempt))

    @Test
    fun aRestoreThatGotNoAnswerKeepsItsCodeToTryAgain() {
        scan(BridgeCodeInfo.Restore(metadata))

        val step = unanswered(OnboardingStep.Restore(CODE, metadata, CodeEntry.NewDevice))
        assertEquals(step, flow.step)
        assertNull("the notice says it, so no error does", flow.error)

        flow.tryAgain(checkNotNull(step.unanswered))
        shadowOf(Looper.getMainLooper()).idle()

        assertEquals(listOf(CODE, CODE), host.asked)
        assertEquals(step, flow.step)
    }

    @Test
    fun aPairingThatGotNoAnswerKeepsItsCodeToTryAgain() {
        scan(BridgeCodeInfo.Pairing(metadata))

        val step = unanswered(OnboardingStep.Pair(CODE, metadata, CodeEntry.NewDevice))
        assertEquals(step, flow.step)

        flow.leaveUnanswered(step)
        assertEquals(enterCode, flow.step)
    }

    @Test
    fun anotherFailureShowsOnTheForm() {
        host.failure = BridgeException.Diagnostic(BridgeErrorCategory.Network, "offline")

        scan(BridgeCodeInfo.Restore(metadata))

        assertEquals(OnboardingStep.Restore(CODE, metadata, CodeEntry.NewDevice), flow.step)
        assertEquals(NoErrorDisplays.display(host.failure), flow.error)
    }

    private companion object {
        const val CODE = "CVR1-CODE"

        fun storage(failure: BridgeStorageFailure): BridgeException =
            BridgeException.Diagnostic(BridgeErrorCategory.Storage(failure), "no address of the computer answered")
    }
}
