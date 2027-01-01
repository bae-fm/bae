package fm.bae.app.fakecore

import kotlinx.coroutines.CompletableDeferred
import uniffi.bae_bridge.BridgeBootstrapResult
import uniffi.bae_bridge.BridgeJoinControl
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryListing
import uniffi.bae_bridge.BridgeLibraryOpening
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge.BridgeS3Credentials
import uniffi.bae_bridge.BridgeSavedRestoreCode
import uniffi.bae_bridge.BridgeSavedRestoreCodeInfo
import uniffi.bae_bridge.BridgeSavedRestoreEntry
import uniffi.bae_bridge.BridgeSavedRestoreListing
import uniffi.bae_bridge.BridgeUnfinishedJoin
import uniffi.bae_bridge.NoHandle
import uniffi.bae_bridge_shared.BridgeBootstrapState
import uniffi.bae_bridge_shared.BridgeBootstrapStatus
import uniffi.bae_bridge_shared.BridgeCancellation
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeOpenException
import uniffi.bae_bridge_shared.BridgeReplacedBy
import uniffi.bae_bridge_shared.BridgeStorageFailure
import java.util.concurrent.ConcurrentLinkedQueue

internal sealed interface WelcomeCall {
    data class FindJoin(
        val id: String,
    ) : WelcomeCall

    data class Join(
        val code: String,
        val name: String,
        val device: String,
    ) : WelcomeCall

    data class Restore(
        val code: String,
        val credentials: BridgeS3Credentials?,
        val device: String,
    ) : WelcomeCall

    data class Replace(
        val id: String,
        val code: String,
        val credentials: BridgeS3Credentials?,
        val device: String,
    ) : WelcomeCall

    data class SetJoinScreenShown(
        val shown: Boolean,
    ) : WelcomeCall

    data object CancelJoin : WelcomeCall

    data object ListSavedCodes : WelcomeCall

    data class RestoreSaved(
        val id: String,
        val credentials: BridgeS3Credentials?,
        val device: String,
    ) : WelcomeCall

    data class ForgetSaved(
        val id: String,
    ) : WelcomeCall
}

internal enum class JoinOutcome { APPROVED, DECLINED }

/** A phone's bridge answers for joining, restoring and its saved restore codes. */
internal class FakeWelcomeHost(
    libraries: List<BridgeLibrary>,
    private val bootstrapped: BridgeLibrary,
    saved: List<BridgeSavedRestoreCodeInfo>,
    unfinishedRestore: BridgeException?,
) : FakeBridgeHost(libraries) {
    private val recorded = ConcurrentLinkedQueue<WelcomeCall>()
    val calls: List<WelcomeCall> get() = recorded.toList()

    override suspend fun listLibraries(): BridgeLibraryListing {
        recorded += ListLibraries
        return super.listLibraries()
    }

    /** The computer that keeps the library of each code does not answer. */
    @Volatile
    var computerAway = false

    private val savedCodes = saved.associateByTo(linkedMapOf(), BridgeSavedRestoreCodeInfo::libraryId)
    private val joinOutcome = CompletableDeferred<JoinOutcome>()

    @Volatile
    private var unfinishedRestore = unfinishedRestore

    fun finishJoin(outcome: JoinOutcome) {
        check(joinOutcome.complete(outcome)) { "the join already has an outcome" }
    }

    override fun opening(
        libraryId: String,
        restorePlayback: Boolean,
    ) {
        if (libraryId == bootstrapped.id && unfinishedRestore != null) {
            throw BridgeOpenException.ReplacementUnfinished(
                BridgeReplacedBy.RESTORE,
                BridgeException.Diagnostic(BridgeErrorCategory.ReplacementUnfinished(BridgeReplacedBy.RESTORE), "restore stopped"),
            )
        }
    }

    override fun newJoinControl(): BridgeJoinControl =
        object : BridgeJoinControl(NoHandle) {
            override fun setScreenShown(shown: Boolean) {
                recorded += WelcomeCall.SetJoinScreenShown(shown)
            }

            override fun cancel() {
                // This fake's join has already sent its request and waits for approval.
                recorded += WelcomeCall.CancelJoin
            }
        }

    override fun recordPrepared(call: OpenPrepared) {
        recorded += call
    }

    override suspend fun unfinishedJoinFor(libraryId: String): BridgeUnfinishedJoin? {
        recorded += WelcomeCall.FindJoin(libraryId)
        return null
    }

    override suspend fun joinWithInvite(
        code: String,
        name: String,
        deviceName: String,
        setup: BridgeLibrarySetup,
        control: BridgeJoinControl,
    ): BridgeBootstrapResult {
        recorded += WelcomeCall.Join(code, name, deviceName)
        if (computerAway) {
            throw BridgeException.Diagnostic(
                BridgeErrorCategory.Storage(BridgeStorageFailure.ComputerNotReached),
                "no address of the computer answered",
            )
        }
        (setup as FakeLibrarySetup).states.deliver(
            BridgeBootstrapState(BridgeBootstrapStatus.WaitingForApproval("041 778"), cancellable = false),
        )
        return when (joinOutcome.await()) {
            JoinOutcome.APPROVED -> publishLibrary()
            JoinOutcome.DECLINED -> BridgeBootstrapResult.Declined
        }
    }

    override suspend fun restoreFromCode(
        code: String,
        credentials: BridgeS3Credentials?,
        deviceName: String,
        setup: BridgeLibrarySetup,
        cancellation: BridgeCancellation,
    ): BridgeBootstrapResult {
        recorded += WelcomeCall.Restore(code, credentials, deviceName)
        return publishLibrary()
    }

    override suspend fun restoreReplacingDevice(
        libraryId: String,
        code: String,
        credentials: BridgeS3Credentials?,
        deviceName: String,
        setup: BridgeLibrarySetup,
        opening: BridgeLibraryOpening,
        cancellation: BridgeCancellation,
    ): BridgeBootstrapResult {
        recorded += WelcomeCall.Replace(libraryId, code, credentials, deviceName)
        return publishLibrary()
    }

    override suspend fun resumeReplacement(
        libraryId: String,
        by: BridgeReplacedBy,
        setup: BridgeLibrarySetup,
        cancellation: BridgeCancellation,
    ): BridgeBootstrapResult {
        recorded += ResumeReplacement(libraryId, by)
        throw checkNotNull(unfinishedRestore) { "the fake has no unfinished restore" }
    }

    override suspend fun savedRestoreCodes(): BridgeSavedRestoreListing {
        recorded += WelcomeCall.ListSavedCodes
        return fakeSavedCodeListing(savedCodes.values)
    }

    override suspend fun forgetSavedRestoreCode(libraryId: String) {
        recorded += WelcomeCall.ForgetSaved(libraryId)
        checkNotNull(savedCodes.remove(libraryId)) { "no restore code saved for $libraryId" }
    }

    override suspend fun restoreFromSavedCode(
        saved: BridgeSavedRestoreCode,
        credentials: BridgeS3Credentials?,
        deviceName: String,
        setup: BridgeLibrarySetup,
        cancellation: BridgeCancellation,
    ): BridgeBootstrapResult {
        recorded += WelcomeCall.RestoreSaved(saved.info().libraryId, credentials, deviceName)
        return publishLibrary()
    }

    private fun publishLibrary(): BridgeBootstrapResult {
        unfinishedRestore = null
        register(bootstrapped)
        return BridgeBootstrapResult.Opened(FakeOpenedLibrary(bootstrapped.id))
    }
}

/** A saved code that supplies its info without a native handle. */
internal class FakeSavedRestoreCode(
    private val fixture: BridgeSavedRestoreCodeInfo,
) : BridgeSavedRestoreCode(NoHandle) {
    override fun info(): BridgeSavedRestoreCodeInfo = fixture
}

internal fun fakeSavedCodeListing(
    readable: Collection<BridgeSavedRestoreCodeInfo>,
    unreadable: List<BridgeSavedRestoreEntry.Unreadable> = emptyList(),
): BridgeSavedRestoreListing {
    val entries = readable.map { BridgeSavedRestoreEntry.Readable(FakeSavedRestoreCode(it)) } + unreadable
    return BridgeSavedRestoreListing(entries, hasEntries = entries.isNotEmpty())
}
