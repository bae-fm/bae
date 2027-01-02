package fm.bae.app.fakecore

import fm.bae.app.BridgeFixtures
import uniffi.bae_bridge.BridgeBeforeRemoval
import uniffi.bae_bridge.BridgeBootstrapResult
import uniffi.bae_bridge.BridgeDeviceReset
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryClosing
import uniffi.bae_bridge.BridgeLibraryListing
import uniffi.bae_bridge.BridgeLibraryLoading
import uniffi.bae_bridge.BridgeLibraryOpening
import uniffi.bae_bridge.BridgeLibraryRemoval
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge.BridgeOpened
import uniffi.bae_bridge.BridgeStartWork
import uniffi.bae_bridge.BridgeUnfinishedRemoval
import uniffi.bae_bridge.NoHandle
import uniffi.bae_bridge_shared.BridgeCancellation
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeLibraryStanding
import uniffi.bae_bridge_shared.BridgeOpenException
import uniffi.bae_bridge_shared.BridgeStandingState
import uniffi.bae_bridge_shared.BridgeStoredAt
import uniffi.bae_bridge_shared.BridgeSyncTone
import java.time.Instant
import java.util.concurrent.ConcurrentLinkedQueue

internal sealed interface LifecycleCall {
    data class Open(
        val id: String,
        val restorePlayback: Boolean,
    ) : LifecycleCall

    data class Close(
        val id: String,
    ) : LifecycleCall

    data class Standing(
        val id: String,
    ) : LifecycleCall

    data class BeforeRemoval(
        val id: String,
    ) : LifecycleCall

    data class Remove(
        val id: String,
    ) : LifecycleCall

    data class RemoveUnopenable(
        val id: String,
    ) : LifecycleCall

    data class FinishDeletion(
        val id: String,
    ) : LifecycleCall

    data object FinishRemovals : LifecycleCall

    data class PrepareReset(
        val id: String,
        val device: String,
    ) : LifecycleCall

    data class ConfirmReset(
        val id: String,
    ) : LifecycleCall

    data class ConfirmResetSignedIn(
        val id: String,
    ) : LifecycleCall

    data class FinishResetSignedIn(
        val id: String,
        val restorePlayback: Boolean,
    ) : LifecycleCall
}

internal data object StartApp : LifecycleCall, WelcomeCall

internal data object ListLibraries : LifecycleCall, WelcomeCall

internal data class OpenPrepared(
    val id: String,
    val restorePlayback: Boolean,
) : LifecycleCall,
    WelcomeCall

/** Bridge answers for listing, opening, recovering and removing libraries on this device. */
internal class FakeLibraryLifecycle(
    libraries: List<BridgeLibrary>,
    private val line: AnswerLine,
) : FakeBridgeHost(libraries) {
    private val recorded = ConcurrentLinkedQueue<LifecycleCall>()
    val calls: List<LifecycleCall> get() = recorded.toList()

    private val releasedIds = ConcurrentLinkedQueue<String>()

    /** The libraries whose handles the app released, in order. */
    val released: List<String> get() = releasedIds.toList()

    /** Runs while a library opens. */
    @Volatile
    var onOpen: () -> Unit = {}

    /** Runs as a library closes, on the closing thread; what it throws is the close's failure. */
    @Volatile
    var onClose: (libraryId: String) -> Unit = {}

    var listingFailure: BridgeException? = null

    @Volatile
    var openFailures: Map<String, BridgeOpenException> = emptyMap()

    var standingResult: Result<BridgeLibraryStanding>? = null
    var librariesWithUnsentChanges = emptySet<String>()

    /** The computer that keeps the libraries here, while it does not answer. */
    var computerAway: String? = null
    var removalFailure: BridgeException? = null
    var remainingFilesError: BridgeException? = null
    var prepareResetFailure: BridgeException? = null
    var confirmResetFailure: BridgeException? = null
    var confirmResetSignedInFailure: BridgeException? = null

    /** The removal that stopped partway, which a start finds. */
    var removalUnfinished: BridgeUnfinishedRemoval? = null

    override suspend fun listLibraries(): BridgeLibraryListing {
        recorded += ListLibraries
        return super.listLibraries()
    }

    override fun listing(): BridgeLibraryListing {
        listingFailure?.let { throw it }
        return super.listing()
    }

    /** This device has no library. */
    fun removeAll() {
        super.listing().libraries.forEach { unregister(it.id) }
    }

    /** Waits until the test hands on "findLibraries", so a test sets the device up before the start looks at it. */
    override suspend fun started() {
        recorded += StartApp
        line.answerCall("findLibraries", emptyList()) {}
    }

    override fun opening(
        libraryId: String,
        restorePlayback: Boolean,
    ) {
        recorded += LifecycleCall.Open(libraryId, restorePlayback)
        onOpen()
        openFailures[libraryId]?.let { throw it }
    }

    override fun recordPrepared(call: OpenPrepared) {
        recorded += call
    }

    override fun closed(libraryId: String) {
        recorded += LifecycleCall.Close(libraryId)
        onClose(libraryId)
    }

    override fun released(libraryId: String) {
        releasedIds += libraryId
    }

    override suspend fun libraryStanding(libraryId: String): BridgeLibraryStanding {
        recorded += LifecycleCall.Standing(libraryId)
        standingResult?.let { return it.getOrThrow() }
        val synced = BridgeFixtures.syncStatus("core.sync.synced", BridgeSyncTone.SUCCESS)
        return BridgeLibraryStanding(BridgeStandingState.Sync(synced.shown), Instant.ofEpochMilli(FakeCoreState.NOW_MS))
    }

    override suspend fun beforeRemoval(
        libraryId: String,
        opening: BridgeLibraryOpening,
    ): BridgeBeforeRemoval {
        recorded += LifecycleCall.BeforeRemoval(libraryId)
        return BridgeBeforeRemoval(holdsUnsent = libraryId in librariesWithUnsentChanges, computerAway = computerAway)
    }

    override suspend fun removeClosedLibrary(
        libraryId: String,
        opening: BridgeLibraryOpening,
        closing: BridgeLibraryClosing,
    ): BridgeLibraryRemoval {
        recorded += LifecycleCall.Remove(libraryId)
        return remove(libraryId)
    }

    override suspend fun removeUnopenableLibrary(
        libraryId: String,
        closing: BridgeLibraryClosing?,
    ): BridgeLibraryRemoval {
        recorded += LifecycleCall.RemoveUnopenable(libraryId)
        return remove(libraryId)
    }

    private fun remove(libraryId: String): BridgeLibraryRemoval {
        removalFailure?.let { throw it }
        unregister(libraryId)
        val error = remainingFilesError ?: return BridgeLibraryRemoval.Removed
        val unfinished = BridgeUnfinishedRemoval(error, filesRemain = true, canRetry = true)
        removalUnfinished = unfinished
        return BridgeLibraryRemoval.Unfinished(unfinished)
    }

    override fun unfinishedRemoval(): BridgeUnfinishedRemoval? = removalUnfinished

    override suspend fun finishDeletion(
        libraryId: String,
        closing: BridgeLibraryClosing?,
    ): BridgeLibraryRemoval {
        recorded += LifecycleCall.FinishDeletion(libraryId)
        unregister(libraryId)
        openFailures = openFailures - libraryId
        return BridgeLibraryRemoval.Removed
    }

    override suspend fun finishRemovals(setup: BridgeLibrarySetup): BridgeLibraryRemoval {
        recorded += LifecycleCall.FinishRemovals
        removalUnfinished = null
        return BridgeLibraryRemoval.Removed
    }

    override fun prepareDeviceReset(
        libraryId: String,
        deviceName: String,
    ): BridgeDeviceReset {
        recorded += LifecycleCall.PrepareReset(libraryId, deviceName)
        prepareResetFailure?.let { throw it }
        return object : BridgeDeviceReset(NoHandle) {
            override suspend fun confirm(setup: BridgeLibrarySetup): BridgeBootstrapResult =
                line.answerCall("confirm", listOf(libraryId)) {
                    recorded += LifecycleCall.ConfirmReset(libraryId)
                    confirmResetFailure?.let { throw it }
                    recovered(libraryId)
                }

            override suspend fun confirmSignedIn(
                setup: BridgeLibrarySetup,
                cancellation: BridgeCancellation,
            ): BridgeBootstrapResult =
                line.answerCall("confirmSignedIn", listOf(libraryId)) {
                    recorded += LifecycleCall.ConfirmResetSignedIn(libraryId)
                    confirmResetSignedInFailure?.let { throw it }
                    recovered(libraryId)
                }
        }
    }

    override suspend fun finishResetSignedIn(
        libraryId: String,
        restorePlayback: Boolean,
        loading: BridgeLibraryLoading,
        cancellation: BridgeCancellation,
    ): BridgeOpened {
        recorded += LifecycleCall.FinishResetSignedIn(libraryId, restorePlayback)
        (loading as FakeLibraryLoading).say(BridgeStartWork.FinishingReset(BridgeStoredAt.Cloud))
        openFailures = openFailures - libraryId
        return BridgeOpened(FakeOpenedHandle(libraryId), warning = null)
    }

    private fun recovered(libraryId: String): BridgeBootstrapResult {
        openFailures = openFailures - libraryId
        return BridgeBootstrapResult.Opened(FakeOpenedLibrary(libraryId))
    }
}
