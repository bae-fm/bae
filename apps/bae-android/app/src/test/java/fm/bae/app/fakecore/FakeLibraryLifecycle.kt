package fm.bae.app.fakecore

import fm.bae.app.BridgeFixtures
import uniffi.bae_bridge.BridgeBootstrapResult
import uniffi.bae_bridge.BridgeDeviceReset
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryClosing
import uniffi.bae_bridge.BridgeLibraryListing
import uniffi.bae_bridge.BridgeLibraryOpening
import uniffi.bae_bridge.BridgeLibraryRemoval
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge.BridgeUnfinishedRemoval
import uniffi.bae_bridge.NoHandle
import uniffi.bae_bridge_shared.BridgeCancellation
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeLibraryStanding
import uniffi.bae_bridge_shared.BridgeOpenException
import uniffi.bae_bridge_shared.BridgeReplacedBy
import uniffi.bae_bridge_shared.BridgeStandingState
import uniffi.bae_bridge_shared.BridgeSyncStatusWord
import uniffi.bae_bridge_shared.BridgeSyncTone
import java.time.Instant
import java.util.concurrent.ConcurrentLinkedQueue
import kotlin.coroutines.suspendCoroutine

internal sealed interface LifecycleCall {
    data object UnfinishedRemoval : LifecycleCall

    data object ListLibraries : LifecycleCall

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

    data class UnsentBeforeRemoval(
        val id: String,
    ) : LifecycleCall

    data class Remove(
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
}

internal data class ResumeReplacement(
    val id: String,
    val by: BridgeReplacedBy,
) : LifecycleCall,
    WelcomeCall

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

    var listingFailure: BridgeException? = null

    @Volatile
    var openFailures: Map<String, BridgeOpenException> = emptyMap()

    var remainingFilesError: BridgeException? = null
    var confirmResetFailure: BridgeException? = null
    var resumeReplacementFailure: BridgeException? = null
    private var remainingFiles: BridgeUnfinishedRemoval? = null

    override suspend fun listLibraries(): BridgeLibraryListing {
        recorded += LifecycleCall.ListLibraries
        listingFailure?.let { throw it }
        return super.listLibraries()
    }

    override fun opening(
        libraryId: String,
        restorePlayback: Boolean,
    ) {
        recorded += LifecycleCall.Open(libraryId, restorePlayback)
        openFailures[libraryId]?.let { throw it }
    }

    override fun openingPrepared(
        libraryId: String,
        restorePlayback: Boolean,
    ) {
        recorded += OpenPrepared(libraryId, restorePlayback)
    }

    override fun closed(libraryId: String) {
        recorded += LifecycleCall.Close(libraryId)
    }

    override suspend fun libraryStanding(libraryId: String): BridgeLibraryStanding {
        recorded += LifecycleCall.Standing(libraryId)
        val synced = BridgeFixtures.syncStatus(BridgeSyncStatusWord.SYNCED, "core.sync.synced", BridgeSyncTone.SUCCESS)
        return BridgeLibraryStanding(BridgeStandingState.Sync(synced.shown), Instant.ofEpochMilli(FakeCoreState.NOW_MS))
    }

    override suspend fun unsentBeforeRemoval(
        libraryId: String,
        opening: BridgeLibraryOpening,
    ): Boolean {
        recorded += LifecycleCall.UnsentBeforeRemoval(libraryId)
        return false
    }

    override suspend fun removeOpenedLibrary(libraryId: String): BridgeLibraryRemoval {
        recorded += LifecycleCall.Remove(libraryId)
        registered.remove(libraryId)
        val error = remainingFilesError ?: return BridgeLibraryRemoval.Removed
        val unfinished = BridgeUnfinishedRemoval(error, filesRemain = true)
        remainingFiles = unfinished
        return BridgeLibraryRemoval.Unfinished(unfinished)
    }

    override suspend fun unfinishedRemoval(): BridgeUnfinishedRemoval? {
        recorded += LifecycleCall.UnfinishedRemoval
        return remainingFiles
    }

    override suspend fun finishDeletion(
        libraryId: String,
        closing: BridgeLibraryClosing?,
    ): BridgeLibraryRemoval {
        recorded += LifecycleCall.FinishDeletion(libraryId)
        registered.remove(libraryId)
        openFailures = openFailures - libraryId
        return BridgeLibraryRemoval.Removed
    }

    override suspend fun finishRemovals(setup: BridgeLibrarySetup) {
        recorded += LifecycleCall.FinishRemovals
        remainingFiles = null
    }

    override fun prepareDeviceReset(
        libraryId: String,
        deviceName: String,
    ): BridgeDeviceReset {
        recorded += LifecycleCall.PrepareReset(libraryId, deviceName)
        return object : BridgeDeviceReset(NoHandle) {
            override suspend fun confirm(setup: BridgeLibrarySetup): BridgeBootstrapResult =
                suspendCoroutine { caller ->
                    recorded += LifecycleCall.ConfirmReset(libraryId)
                    val answer =
                        runCatching {
                            confirmResetFailure?.let { throw it }
                            recovered(libraryId)
                        }
                    line.owedByCall("confirm", listOf(libraryId)) { caller.resumeWith(answer) }
                }
        }
    }

    override suspend fun resumeReplacement(
        libraryId: String,
        by: BridgeReplacedBy,
        setup: BridgeLibrarySetup,
        cancellation: BridgeCancellation,
    ): BridgeBootstrapResult {
        recorded += ResumeReplacement(libraryId, by)
        resumeReplacementFailure?.let { throw it }
        return recovered(libraryId)
    }

    private fun recovered(libraryId: String): BridgeBootstrapResult {
        openFailures = openFailures - libraryId
        return BridgeBootstrapResult.Opened(FakeOpenedLibrary(libraryId))
    }
}
