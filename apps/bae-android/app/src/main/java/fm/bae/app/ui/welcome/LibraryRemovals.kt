package fm.bae.app.ui.welcome

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import fm.bae.app.BaeLogger
import fm.bae.app.BugReports
import fm.bae.app.CoreWaits
import fm.bae.app.DisplayError
import fm.bae.app.awaitHostCall
import fm.bae.app.data.LibraryClosingSteps
import fm.bae.app.data.LibraryOpenProgress
import fm.bae.app.data.LibrarySetupProgress
import fm.bae.app.failure
import fm.bae.app.session.LibraryOpener
import fm.bae.app.ui.components.RemovalLoss
import fm.bae.fastvalues.LatestSource
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch
import uniffi.bae_bridge.BridgeBeforeRemoval
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryRemoval
import uniffi.bae_bridge.BridgeLibraryState
import uniffi.bae_bridge.BridgeUnfinishedRemoval
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeLibraryStanding
import uniffi.bae_bridge_shared.BridgeOpenException
import uniffi.bae_bridge_shared.BridgeOpenProgress

private val logger = BaeLogger("bae.LibraryRemovals")

/** What [LibraryRemovals] calls on to read how a library stands and remove it. */
class LibraryRemovalsCore(
    /**
     * How the library stands with its storage. The library the host has open
     * answers from its live sync status; any other is read as it last stood,
     * without opening it.
     */
    val libraryStanding: suspend (String) -> BridgeLibraryStanding,
    /**
     * Whether removing the library would discard changes this device hasn't
     * sent, and whether the computer that keeps it is away. Asking opens it;
     * the open's steps go to the callback.
     */
    val beforeRemoval: suspend (String, (LatestSource<BridgeOpenProgress>) -> Unit) -> BridgeBeforeRemoval,
    /**
     * Open the library and remove it, closing the handle it opened. An open that fails throws its
     * `BridgeOpenException`, and a removal that fails its `BridgeException`.
     */
    val removeOpened: suspend (String, RemovalSteps) -> BridgeLibraryRemoval,
    /** Remove a library that can't open, without opening it. */
    val removeUnopenable: suspend (String, RemovalSteps) -> BridgeLibraryRemoval,
    /** Finish deleting the files of libraries that already left their stores, and answer how it ended. */
    val finishRemovals: suspend () -> BridgeLibraryRemoval,
) {
    companion object {
        /** The core over the process's host, following each call's steps in [scope]. */
        fun live(
            libraries: LibraryOpener,
            scope: CoroutineScope,
            bugs: BugReports,
            waits: CoreWaits?,
        ) = LibraryRemovalsCore(
            libraryStanding = { waits.awaitHostCall("libraryStanding") { libraries.host.libraryStanding(it) } },
            beforeRemoval = { libraryId, onOpening ->
                waits.awaitHostCall("beforeRemoval") {
                    LibraryOpenProgress(libraries.newOpening(), scope, bugs).use { progress ->
                        onOpening(progress.steps)
                        libraries.host.beforeRemoval(libraryId, progress.opening)
                    }
                }
            },
            removeOpened = { libraryId, steps ->
                waits.awaitHostCall("removeOpened") {
                    LibraryClosingSteps(libraries.newClosing(), scope, bugs).use { closing ->
                        LibraryOpenProgress(libraries.newOpening(), scope, bugs).use { progress ->
                            steps.show(progress.steps, closing.steps)
                            libraries.removeClosedLibrary(
                                libraryId,
                                progress.opening,
                                closing.closing,
                            )
                        }
                    }
                }
            },
            removeUnopenable = { libraryId, steps ->
                waits.awaitHostCall("removeUnopenable") {
                    LibraryClosingSteps(libraries.newClosing(), scope, bugs).use { closing ->
                        steps.show(null, closing.steps)
                        libraries.host.removeUnopenableLibrary(libraryId, closing.closing)
                    }
                }
            },
            finishRemovals = {
                waits.awaitHostCall("finishRemovals") {
                    LibrarySetupProgress(libraries.newSetup(), scope, bugs).use { finishing ->
                        libraries.host.finishRemovals(finishing.setup)
                    }
                }
            },
        )
    }
}

/**
 * The details and removal of the libraries on this device, offered on the
 * welcome and on the Libraries screen: Details shows a library's details in a
 * sheet, and Remove, or Delete for one that was never synced, asks first. A
 * library that opens is opened to count what removing it loses and again to
 * leave its store, and one that can't open is removed without opening.
 * [onRemoved] runs once a library is removed; a removal that left the store
 * but not this device's files for it goes to [onFilesRemain].
 */
class LibraryRemovals(
    private val scope: CoroutineScope,
    private val core: LibraryRemovalsCore,
    private val errorDisplay: (BridgeException) -> DisplayError?,
    private val onRemoved: suspend () -> Unit,
    private val onFilesRemain: (BridgeUnfinishedRemoval) -> Unit,
) {
    /** The library the person is asked to remove. */
    var pending by mutableStateOf<PendingRemoval?>(null)
        private set

    var running by mutableStateOf<RunningRemoval?>(null)
        private set

    var failed by mutableStateOf<FailedRemoval?>(null)
        private set

    /** The library whose details show in a sheet. */
    var details by mutableStateOf<LibraryDetails?>(null)
        private set

    private var standingRead: Job? = null

    /**
     * Show [library]'s details, reading how it stands with its storage as the
     * sheet opens. A failed read shows in the sheet.
     */
    fun showDetails(library: BridgeLibrary) {
        details = LibraryDetails(library, StandingRead.Loading)
        standingRead =
            scope.launch {
                val read =
                    try {
                        StandingRead.Loaded(core.libraryStanding(library.id))
                    } catch (e: CancellationException) {
                        throw e
                    } catch (e: BridgeException) {
                        logger.error("reading how ${library.id} stands failed", e)
                        // Nothing to show means core reported a cancellation, so there is nothing to put in the sheet.
                        val shown = errorDisplay(e)
                        if (shown == null) {
                            details = null
                            return@launch
                        }
                        StandingRead.Failed(shown)
                    }
                details = LibraryDetails(library, read)
            }
    }

    /** Close the details sheet, abandoning a read it still waits on. */
    fun closeDetails() {
        standingRead?.cancel()
        standingRead = null
        details = null
    }

    /**
     * Read what removing [library] would lose, then ask. A library that
     * opens is opened to count and closed again; one that can't open loses
     * what it hasn't sent, uncounted.
     */
    fun askToRemove(library: BridgeLibrary) {
        check(running == null) { "one library removal at a time" }
        failed = null
        if (library.state !is BridgeLibraryState.Openable) {
            pending = PendingRemoval(library, RemovalLoss.Uncounted)
            return
        }
        scope.launch {
            try {
                val before =
                    core.beforeRemoval(library.id) { opening ->
                        running = RunningRemoval(library.id, removing = false, opening = opening, closing = null)
                    }
                pending = PendingRemoval(library, RemovalLoss.Counted(before.holdsUnsent, before.computerAway))
            } catch (e: CancellationException) {
                throw e
            } catch (e: BridgeException) {
                logger.error("reading what removing ${library.id} loses failed", e)
                fail(library, e, confirmed = null)
            } finally {
                running = null
            }
        }
    }

    /** Close the confirmation without removing. */
    fun dismiss() {
        pending = null
    }

    /**
     * Remove the library once the person confirmed what it loses, then read
     * the list again. A failure shows in a dialog naming the library, with Retry.
     */
    fun remove(confirmed: PendingRemoval) {
        check(running == null) { "one library removal at a time" }
        pending = null
        failed = null
        val library = confirmed.library
        scope.launch {
            val removal =
                try {
                    removeNow(confirmed)
                } catch (e: CancellationException) {
                    throw e
                } catch (e: BridgeOpenException) {
                    logger.error("opening ${library.id} to remove it failed", e)
                    fail(library, e.failure, confirmed)
                    return@launch
                } catch (e: BridgeException) {
                    logger.error("removing ${library.id} failed", e)
                    fail(library, e, confirmed)
                    return@launch
                } finally {
                    running = null
                }
            when (removal) {
                BridgeLibraryRemoval.Removed -> {
                    onRemoved()
                }

                is BridgeLibraryRemoval.Unfinished -> {
                    logger.error("library ${library.id} left its store but its files remain", removal.removal.error)
                    onFilesRemain(removal.removal)
                }
            }
        }
    }

    /**
     * Finish deleting the files a removal left on this device, then read the
     * list again; files that still remain go to [onFilesRemain] once more.
     */
    fun finishRemovals() {
        scope.launch {
            when (val finished = core.finishRemovals()) {
                BridgeLibraryRemoval.Removed -> {
                    onRemoved()
                }

                is BridgeLibraryRemoval.Unfinished -> {
                    logger.error("finishing the library removal failed", finished.removal.error)
                    onFilesRemain(finished.removal)
                }
            }
        }
    }

    /** Run the removal [failure] stopped, from what the person confirmed, or ask again if they hadn't. */
    fun retry(failure: FailedRemoval) {
        val confirmed = failure.confirmed
        if (confirmed == null) askToRemove(failure.library) else remove(confirmed)
    }

    /** Close the dialog that shows a failed removal, leaving the library as it was. */
    fun dismissFailure() {
        failed = null
    }

    private suspend fun removeNow(confirmed: PendingRemoval): BridgeLibraryRemoval {
        val libraryId = confirmed.library.id
        val steps =
            RemovalSteps { opening, closing ->
                running = RunningRemoval(libraryId, removing = true, opening = opening, closing = closing)
            }
        return when (confirmed.loss) {
            is RemovalLoss.Counted -> core.removeOpened(libraryId, steps)
            RemovalLoss.Uncounted -> core.removeUnopenable(libraryId, steps)
        }
    }

    private fun fail(
        library: BridgeLibrary,
        error: BridgeException,
        confirmed: PendingRemoval?,
    ) {
        val shown = errorDisplay(error) ?: return
        failed = FailedRemoval(library, shown, confirmed)
    }
}
