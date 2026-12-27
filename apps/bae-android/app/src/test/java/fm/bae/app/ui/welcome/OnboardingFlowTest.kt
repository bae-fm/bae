package fm.bae.app.ui.welcome

import android.app.Application
import android.os.Looper
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BugReports
import fm.bae.app.DisplayError
import fm.bae.app.NoErrorDisplays
import fm.bae.app.coreString
import fm.bae.app.data.LibrarySetupStatus
import fm.bae.app.fakecore.FakeBridgeCancellation
import fm.bae.app.fakecore.FakeLibrarySetup
import fm.bae.app.fakecore.NoJoinsHost
import fm.bae.fastvalues.LatestStream
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.awaitCancellation
import kotlinx.coroutines.cancel
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowLog
import uniffi.bae_bridge.BridgeBootstrapResult
import uniffi.bae_bridge.BridgeCodeInfo
import uniffi.bae_bridge.BridgeCodeMetadata
import uniffi.bae_bridge.BridgeCodeS3Key
import uniffi.bae_bridge.BridgeInviteInfo
import uniffi.bae_bridge.BridgeJoinControl
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge.BridgeS3Credentials
import uniffi.bae_bridge.BridgeUnfinishedJoin
import uniffi.bae_bridge.BridgeUnfinishedRestore
import uniffi.bae_bridge.BridgeUnfinishedSetup
import uniffi.bae_bridge.NoHandle
import uniffi.bae_bridge_shared.BridgeBootstrapState
import uniffi.bae_bridge_shared.BridgeBootstrapStatus
import uniffi.bae_bridge_shared.BridgeCancellation
import uniffi.bae_bridge_shared.BridgeCloudProvider
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeReplacedBy
import uniffi.bae_bridge_shared.BridgeStorageFailure
import uniffi.bae_bridge_shared.BridgeStorageLocation

/** A scanned code goes straight into adding this device; a typed one shows what it read first. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class OnboardingFlowTest {
    /**
     * A host whose restore from a code records the code and runs until the
     * test ends, whose finishing of a replacement records the library and
     * call, then fails with [finishFailure], or runs until the test ends
     * without one. It answers [setupFound] as the unfinished setup and records
     * in [setupLooks] the library that each look named, and records each
     * restore it finishes, which runs until the test ends. A restore from a
     * code answers [restoreAnswer] when a test sets one.
     */
    private class RestoreRecordingHost : NoJoinsHost() {
        val restoredCodes = mutableListOf<String>()
        val finished = mutableListOf<Pair<String, BridgeReplacedBy>>()
        var finishFailure: BridgeException? = null

        /** What core answers the unfinished setup is, and the library each look named. */
        var setupFound: BridgeUnfinishedSetup? = null
        val setupLooks = mutableListOf<String?>()
        val resumed = mutableListOf<BridgeUnfinishedRestore>()
        var restoreAnswer: BridgeBootstrapResult? = null
        var joinUnderWay: BridgeUnfinishedJoin? = null
        var joinAnswer: BridgeBootstrapResult? = null

        /** What a resumed join answers, in place of waiting on. */
        var resumeAnswer: BridgeBootstrapResult? = null
        val joined = mutableListOf<Pair<String, String>>()
        val resumedJoins = mutableListOf<BridgeUnfinishedJoin>()
        var pairAnswer: BridgeBootstrapResult? = null
        val paired = mutableListOf<Pair<String, BridgeS3Credentials?>>()

        /** What looking for what is under way fails with, until a discard clears it. */
        var joinsFailure: BridgeException? = null
        var discardFailure: BridgeException? = null
        val discarded = mutableListOf<String>()

        override suspend fun unfinishedSetup(libraryId: String?): BridgeUnfinishedSetup? {
            setupLooks += libraryId
            joinsFailure?.let { throw it }
            return setupFound
        }

        /** A join under way here is for the invite's library. */
        override suspend fun unfinishedJoinFor(libraryId: String): BridgeUnfinishedJoin? {
            joinsFailure?.let { throw it }
            return if (libraryId == "library-1") joinUnderWay else null
        }

        override suspend fun discardUnfinishedInstallation(libraryId: String) {
            discarded += libraryId
            discardFailure?.let { throw it }
            joinsFailure = null
        }

        override suspend fun joinWithInvite(
            code: String,
            name: String,
            deviceName: String,
            setup: BridgeLibrarySetup,
            control: BridgeJoinControl,
        ): BridgeBootstrapResult {
            joined += code to name
            joinAnswer?.let { return it }
            awaitCancellation()
        }

        override suspend fun joinWithPairing(
            code: String,
            credentials: BridgeS3Credentials?,
            deviceName: String,
            setup: BridgeLibrarySetup,
            control: BridgeJoinControl,
        ): BridgeBootstrapResult {
            paired += code to credentials
            pairAnswer?.let { return it }
            awaitCancellation()
        }

        override suspend fun resumeJoin(
            join: BridgeUnfinishedJoin,
            setup: BridgeLibrarySetup,
            control: BridgeJoinControl,
        ): BridgeBootstrapResult {
            resumedJoins += join
            resumeAnswer?.let { return it }
            awaitCancellation()
        }

        override suspend fun resumeRestore(
            restore: BridgeUnfinishedRestore,
            setup: BridgeLibrarySetup,
            cancellation: BridgeCancellation,
        ): BridgeBootstrapResult {
            resumed += restore
            awaitCancellation()
        }

        override suspend fun resumeReplacement(
            libraryId: String,
            by: BridgeReplacedBy,
            setup: BridgeLibrarySetup,
            cancellation: BridgeCancellation,
        ): BridgeBootstrapResult {
            finished += libraryId to by
            finishFailure?.let { throw it }
            awaitCancellation()
        }

        override suspend fun restoreFromCode(
            code: String,
            credentials: BridgeS3Credentials?,
            deviceName: String,
            setup: BridgeLibrarySetup,
            cancellation: BridgeCancellation,
        ): BridgeBootstrapResult {
            restoredCodes += code
            restoreAnswer?.let { return it }
            awaitCancellation()
        }
    }

    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private val host = RestoreRecordingHost()

    @After
    fun endRestores() {
        scope.cancel()
    }

    /** A restore code for an S3 library, holding the S3 key as the QR code the person's own device shows does, or not. */
    private fun restoreCode(s3Key: BridgeCodeS3Key) =
        BridgeCodeInfo.Restore(
            BridgeCodeMetadata(
                libraryId = "library-1",
                memberId = "member-1",
                provider = BridgeCloudProvider.S3,
                location =
                    BridgeStorageLocation.S3(
                        bucket = "music-library",
                        region = "us-east-1",
                        endpoint = null,
                        profile = null,
                    ),
                oauthAccess = null,
                s3Key = s3Key,
            ),
        )

    /**
     * Where each restore the flow runs stands, which a test says in place of
     * core: one subscription per setup, as core opens one for each, the
     * latest last.
     */
    private val said = mutableListOf<SaidStates>()

    private fun newFlow(
        restoreOver: RestoreOver? = null,
        decodeCode: (String) -> BridgeCodeInfo = { error("the test decodes no code") },
    ): OnboardingFlow {
        val flow =
            OnboardingFlow(
                scope,
                RuntimeEnvironment.getApplication(),
                OnboardingCore(
                    host,
                    NoErrorDisplays::display,
                    BugReports(),
                    CallCore(
                        {
                            LibrarySetupStatus.written(
                                FakeLibrarySetup(),
                                SaidStates().also { said += it },
                                LatestStream.written(),
                                scope,
                            )
                        },
                        ::FakeBridgeCancellation,
                        ::unfakedOpenProgress,
                        // A join under way here is for the invite's library.
                        { BridgeJoinControl(NoHandle) },
                    ),
                    decodeCode,
                ),
                null,
                restoreOver,
            ) {}
        shadowOf(Looper.getMainLooper()).idle()
        return flow
    }

    private val enterCode = OnboardingStep.EnterCode(CodeEntry.NewDevice)

    private fun unreadableInstallation(libraryId: String) =
        BridgeException.Diagnostic(
            BridgeErrorCategory.UnfinishedInstallationUnreadable(libraryId),
            "invalid store settings",
        )

    /** A listing of joins that fails on an installation this phone can't read offers to discard it, with no error line. */
    @Test
    fun aListingThatFailsOnAnUnreadableInstallationOffersToDiscardIt() {
        host.joinsFailure = unreadableInstallation("lib-9")

        val flow = newFlow()

        assertEquals("lib-9", flow.unreadable.libraryId)
        assertNull(flow.error)
        assertEquals(enterCode, flow.step)
    }

    /** A code for a provider that this build cannot use says so in core's words, on the code screen. */
    @Test
    fun aCodeForAProviderTheBuildCannotUseSaysSo() {
        val refused =
            BridgeException.Diagnostic(
                BridgeErrorCategory.Storage(BridgeStorageFailure.ProviderUnavailable),
                "this build cannot use the code's provider",
            )
        val flow = newFlow(decodeCode = { throw refused })

        flow.enter(enterCode, CODE, CodeSource.TYPED)

        assertEquals(NoErrorDisplays.display(refused), flow.error)
        assertEquals(enterCode, flow.step)
    }

    /** Any other failure of the listing is still an error line, and offers nothing to discard. */
    @Test
    fun anotherListingFailureStaysAnError() {
        host.joinsFailure = BridgeException.Diagnostic(BridgeErrorCategory.Network, "unreachable")

        val flow = newFlow()

        assertNull(flow.unreadable.libraryId)
        assertEquals(DisplayError("failed", "unreachable"), flow.error)
    }

    /** Discarding asks first; Cancel deletes nothing, and Discard deletes the installation and lists again. */
    @Test
    fun discardingAsksFirstThenDeletesAndListsAgain() {
        host.joinsFailure = unreadableInstallation("lib-9")
        val flow = newFlow()

        flow.unreadable.ask("lib-9")
        assertEquals("lib-9", flow.unreadable.asking)
        flow.unreadable.dismiss()
        assertNull(flow.unreadable.asking)
        assertEquals(emptyList<String>(), host.discarded)
        assertEquals("lib-9", flow.unreadable.libraryId)

        flow.unreadable.ask("lib-9")
        flow.unreadable.discard("lib-9")
        shadowOf(Looper.getMainLooper()).idle()

        assertEquals(listOf("lib-9"), host.discarded)
        assertNull(flow.unreadable.asking)
        assertNull(flow.unreadable.libraryId)
        assertNull(flow.error)
    }

    /** A discard that fails says so and keeps the row, so it can be tried again. */
    @Test
    fun aDiscardThatFailsSaysSoAndKeepsTheRow() {
        host.joinsFailure = unreadableInstallation("lib-9")
        val flow = newFlow()
        host.discardFailure = BridgeException.Diagnostic(BridgeErrorCategory.Config, "no unfinished installation")

        flow.unreadable.discard("lib-9")
        shadowOf(Looper.getMainLooper()).idle()

        assertEquals(DisplayError("failed", "no unfinished installation"), flow.error)
        assertEquals("lib-9", flow.unreadable.libraryId)
    }

    /** A pairing code for an S3 library, whose QR code holds the S3 key and whose code to type does not. */
    private fun pairingCode(s3Key: BridgeCodeS3Key) =
        BridgeCodeInfo.Pairing(
            (restoreCode(s3Key) as BridgeCodeInfo.Restore).metadata,
        )

    /** A scanned pairing code, which holds the S3 key, asks the other device to add this one at once. */
    @Test
    fun aScannedPairingCodeAsksTheOtherDeviceAtOnce() {
        val info = pairingCode(s3Key = BridgeCodeS3Key.HELD)
        val flow = newFlow()

        flow.advance(enterCode, CODE, info, CodeSource.SCANNED)
        shadowOf(Looper.getMainLooper()).idle()

        val running = flow.step as OnboardingStep.Running
        assertEquals(OnboardingStep.Pair(CODE, info.metadata, CodeEntry.NewDevice), running.from)
        assertEquals(listOf<Pair<String, BridgeS3Credentials?>>(CODE to null), host.paired)
        assertEquals(emptyList<String>(), host.restoredCodes)
    }

    /** The code to type holds no S3 key: it waits for the key, and a typed code shows what it read first. */
    @Test
    fun aTypedPairingCodeWaitsForTheKeyAndForThePerson() {
        val keyless = pairingCode(s3Key = BridgeCodeS3Key.TYPED)
        val flow = newFlow()
        flow.advance(enterCode, CODE, keyless, CodeSource.SCANNED)
        shadowOf(Looper.getMainLooper()).idle()
        assertEquals(OnboardingStep.Pair(CODE, keyless.metadata, CodeEntry.NewDevice), flow.step)

        val keyed = pairingCode(s3Key = BridgeCodeS3Key.HELD)
        flow.advance(enterCode, CODE, keyed, CodeSource.TYPED)
        shadowOf(Looper.getMainLooper()).idle()
        assertEquals(OnboardingStep.Pair(CODE, keyed.metadata, CodeEntry.NewDevice), flow.step)
        assertEquals(emptyList<Pair<String, BridgeS3Credentials?>>(), host.paired)

        val read = flow.step as OnboardingStep.Pair
        val credentials = BridgeS3Credentials("key", "secret")
        flow.add(read, credentials)
        shadowOf(Looper.getMainLooper()).idle()
        assertEquals(listOf<Pair<String, BridgeS3Credentials?>>(CODE to credentials), host.paired)
    }

    /** A pairing the other device declined or let expire ends on its own step, which goes back to the code screen. */
    @Test
    fun aPairingThatEndedWithNoDeviceSaysSo() {
        host.pairAnswer = BridgeBootstrapResult.Declined
        val flow = newFlow()

        flow.advance(enterCode, CODE, pairingCode(s3Key = BridgeCodeS3Key.HELD), CodeSource.SCANNED)
        shadowOf(Looper.getMainLooper()).idle()

        val ended = flow.step as OnboardingStep.PairingEnded
        assertEquals(OnboardingStep.PairingEnded(CodeEntry.NewDevice), ended)
        flow.back(ended)
        assertEquals(enterCode, flow.step)
    }

    @Test
    fun aScannedRestoreCodeAddsThisDeviceAtOnce() {
        val info = restoreCode(s3Key = BridgeCodeS3Key.HELD)
        val flow = newFlow()

        flow.advance(enterCode, CODE, info, CodeSource.SCANNED)
        shadowOf(Looper.getMainLooper()).idle()

        val running = flow.step as OnboardingStep.Running
        assertEquals(OnboardingStep.Restore(CODE, info.metadata, CodeEntry.NewDevice), running.from)
        assertNull(running.state.value)
        assertEquals(listOf(CODE), host.restoredCodes)
    }

    /** Where a running restore stands is each state core says, as it says it. */
    @Test
    fun aRunningRestoreShowsWhereCoreSaysItStands() {
        val info = restoreCode(s3Key = BridgeCodeS3Key.HELD)
        val flow = newFlow()
        flow.advance(enterCode, CODE, info, CodeSource.SCANNED)
        shadowOf(Looper.getMainLooper()).idle()

        val loading = BridgeBootstrapState(BridgeBootstrapStatus.Loading, cancellable = true)
        said.last().say(loading)
        shadowOf(Looper.getMainLooper()).idle()

        val running = flow.step as OnboardingStep.Running
        assertEquals(OnboardingStep.Restore(CODE, info.metadata, CodeEntry.NewDevice), running.from)
        assertEquals(loading, running.state.value)
    }

    @Test
    fun aScannedS3CodeWithoutItsKeyAsksForTheKey() {
        val info = restoreCode(s3Key = BridgeCodeS3Key.TYPED)
        val flow = newFlow()

        flow.advance(enterCode, CODE, info, CodeSource.SCANNED)
        shadowOf(Looper.getMainLooper()).idle()

        assertEquals(OnboardingStep.Restore(CODE, info.metadata, CodeEntry.NewDevice), flow.step)
        assertEquals(emptyList<String>(), host.restoredCodes)
    }

    @Test
    fun aTypedRestoreCodeShowsWhatItReadBeforeAdding() {
        val info = restoreCode(s3Key = BridgeCodeS3Key.HELD)
        val flow = newFlow()

        flow.advance(enterCode, CODE, info, CodeSource.TYPED)
        shadowOf(Looper.getMainLooper()).idle()

        assertEquals(OnboardingStep.Restore(CODE, info.metadata, CodeEntry.NewDevice), flow.step)
        assertEquals(emptyList<String>(), host.restoredCodes)
    }

    /** A restore over this device's copy that stopped partway, whose screen finishes it. */
    private val finishing =
        RestoreOver(
            libraryId = "library-1",
            title = "Finish restoring this library",
            message = "Restoring this library on this device did not finish.",
            onBack = {},
            start = RestoreOver.Start.FINISH,
        )

    /** A restore that stopped partway finishes from what core kept as soon as its screen opens, with no code. */
    @Test
    fun finishingARestoreBeginsAtOnceWithoutACode() {
        val flow = newFlow(finishing)

        val running = flow.step as OnboardingStep.Running
        assertEquals(OnboardingStep.FinishRestore(finishing), running.from)
        assertEquals(listOf("library-1" to BridgeReplacedBy.RESTORE), host.finished)
    }

    /** A finish that fails returns to the code screen, where the person's current code finishes it too. */
    @Test
    fun aFailedFinishReturnsToTheCodeToFinishWith() {
        host.finishFailure = BridgeException.Diagnostic(BridgeErrorCategory.Network, "offline")
        val flow = newFlow(finishing)

        assertEquals(listOf("library-1" to BridgeReplacedBy.RESTORE), host.finished)
        assertEquals(OnboardingStep.EnterCode(finishing), flow.step)
        assertEquals(DisplayError("failed", "offline"), flow.error)
    }

    /** A restore onto this phone that stopped after it recorded itself goes on finishing as the welcome opens. */
    @Test
    fun aStoppedRestoreGoesOnFinishingAtOnce() {
        val restore = BridgeUnfinishedRestore(NoHandle)
        host.setupFound = BridgeUnfinishedSetup.Restore(restore)
        val flow = newFlow()

        val running = flow.step as OnboardingStep.Running
        assertEquals(OnboardingStep.ResumeRestore(restore), running.from)
        assertEquals(listOf(restore), host.resumed)
    }

    /** An invite for the library [restoreCode]'s metadata names. */
    private fun invite() =
        BridgeInviteInfo(
            metadata = (restoreCode(s3Key = BridgeCodeS3Key.TYPED) as BridgeCodeInfo.Restore).metadata,
            libraryName = "Household",
            inviter = "Ana",
        )

    /** A code whose library has a join under way here goes on with that join, which asks for no name. */
    @Test
    fun aJoinUnderWayForTheInvitesLibraryAsksNoName() {
        val flow = newFlow()
        val underWay = BridgeUnfinishedJoin(NoHandle)
        host.joinUnderWay = underWay

        flow.advance(enterCode, INVITE_CODE, BridgeCodeInfo.Invite(invite()), CodeSource.SCANNED)
        shadowOf(Looper.getMainLooper()).idle()

        val running = flow.step as OnboardingStep.Running
        assertEquals(JoinStart.Unfinished(underWay), (running.from as OnboardingStep.Invite).start)
        assertEquals(listOf(underWay), host.resumedJoins)
        assertEquals(emptyList<Pair<String, String>>(), host.joined)
    }

    /** A join under way that ends is the same ended step. */
    @Test
    fun aDeclinedResumedJoinEndsOnTheEndedStep() {
        val flow = newFlow()
        val invite = invite()
        host.joinUnderWay = BridgeUnfinishedJoin(NoHandle)
        host.resumeAnswer = BridgeBootstrapResult.Declined

        flow.advance(enterCode, INVITE_CODE, BridgeCodeInfo.Invite(invite), CodeSource.SCANNED)
        shadowOf(Looper.getMainLooper()).idle()

        assertEquals(OnboardingStep.JoinEnded(invite, CodeEntry.NewDevice), flow.step)
    }

    /** A restore refused because another join or restore of the library is under way here goes on with that one. */
    @Test
    fun aRestoreRefusedForACallUnderWayGoesOnWithIt() {
        val restore = BridgeUnfinishedRestore(NoHandle)
        val flow = newFlow()
        host.setupFound = BridgeUnfinishedSetup.Restore(restore)
        host.restoreAnswer = BridgeBootstrapResult.CallUnderWay("library-1")

        flow.advance(enterCode, CODE, restoreCode(s3Key = BridgeCodeS3Key.HELD), CodeSource.SCANNED)
        shadowOf(Looper.getMainLooper()).idle()

        val running = flow.step as OnboardingStep.Running
        assertEquals(OnboardingStep.ResumeRestore(restore), running.from)
        assertEquals(listOf(restore), host.resumed)
        // Once as the flow opened, and then for the refused call's library.
        assertEquals(listOf(null, "library-1"), host.setupLooks)
    }

    /** A join whose request was sent, which core lists no join for, says so and goes on with no restore. */
    @Test
    fun aSentRequestThatLeftNoJoinSaysSomethingWentWrong() {
        val invite = invite()
        val flow = newFlow()
        host.setupFound = BridgeUnfinishedSetup.Restore(BridgeUnfinishedRestore(NoHandle))
        host.joinAnswer = BridgeBootstrapResult.JoinRequestSent
        flow.advance(enterCode, INVITE_CODE, BridgeCodeInfo.Invite(invite), CodeSource.SCANNED)
        shadowOf(Looper.getMainLooper()).idle()

        val nameStep = flow.step as OnboardingStep.JoinName
        flow.join(nameStep, "Ines")
        shadowOf(Looper.getMainLooper()).idle()

        assertSomethingWentWrong(flow, nameStep)
        assertEquals(emptyList<BridgeUnfinishedRestore>(), host.resumed)
    }

    /** A join whose request was sent goes on with the join of the invite's library. */
    @Test
    fun aSentRequestGoesOnWithTheJoinOfItsLibrary() {
        val flow = newFlow()
        val sent = invite()
        val underWay =
            object : BridgeUnfinishedJoin(NoHandle) {
                override fun info() = sent
            }
        host.joinAnswer = BridgeBootstrapResult.JoinRequestSent
        flow.advance(enterCode, INVITE_CODE, BridgeCodeInfo.Invite(sent), CodeSource.SCANNED)
        shadowOf(Looper.getMainLooper()).idle()
        val nameStep = flow.step as OnboardingStep.JoinName
        // Core lists the join once its request is sent.
        host.joinUnderWay = underWay

        flow.join(nameStep, "Ines")
        shadowOf(Looper.getMainLooper()).idle()

        assertEquals(listOf(underWay), host.resumedJoins)
    }

    /** A restore refused for another call, which core lists none of, says so on the restore's form. */
    @Test
    fun aCallUnderWayThatIsNotListedSaysSomethingWentWrong() {
        val flow = newFlow()
        host.restoreAnswer = BridgeBootstrapResult.CallUnderWay("library-1")

        flow.advance(enterCode, CODE, restoreCode(s3Key = BridgeCodeS3Key.HELD), CodeSource.SCANNED)
        shadowOf(Looper.getMainLooper()).idle()

        assertSomethingWentWrong(flow, scannedRestore())
    }

    /** A listing that fails after such an answer leaves the running step, which no work is behind. */
    @Test
    fun aListingThatFailsAfterACallUnderWayReturnsToTheForm() {
        val flow = newFlow()
        host.restoreAnswer = BridgeBootstrapResult.CallUnderWay("library-1")
        host.joinsFailure = BridgeException.Diagnostic(BridgeErrorCategory.Network, "offline")

        flow.advance(enterCode, CODE, restoreCode(s3Key = BridgeCodeS3Key.HELD), CodeSource.SCANNED)
        shadowOf(Looper.getMainLooper()).idle()

        assertEquals(scannedRestore(), flow.step)
        assertEquals(DisplayError("failed", "offline"), flow.error)
    }

    /** A form shows no row for an installation this phone can't read, so after an answer it says the error too. */
    @Test
    fun anUnreadableInstallationFoundAfterACallUnderWayIsSaidOnTheForm() {
        val flow = newFlow()
        host.restoreAnswer = BridgeBootstrapResult.CallUnderWay("library-1")
        host.joinsFailure = unreadableInstallation("lib-9")

        flow.advance(enterCode, CODE, restoreCode(s3Key = BridgeCodeS3Key.HELD), CodeSource.SCANNED)
        shadowOf(Looper.getMainLooper()).idle()

        assertEquals(scannedRestore(), flow.step)
        assertEquals(DisplayError("failed", "invalid store settings"), flow.error)
        assertEquals("lib-9", flow.unreadable.libraryId)
    }

    private fun scannedRestore() = OnboardingStep.Restore(CODE, restoreCode(s3Key = BridgeCodeS3Key.HELD).metadata, CodeEntry.NewDevice)

    private fun assertSomethingWentWrong(
        flow: OnboardingFlow,
        step: OnboardingStep,
    ) {
        assertEquals(step, flow.step)
        assertEquals(
            DisplayError(RuntimeEnvironment.getApplication().coreString("core.error.category.internal")),
            flow.error,
        )
        assertEquals(1, ShadowLog.getLogsForTag("bae.BugReports").size)
    }

    private companion object {
        const val CODE = "CVR1-RESTORE-CODE"
        const val INVITE_CODE = "CVI1-INVITE-CODE"
    }
}
