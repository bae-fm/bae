package fm.bae.app.ui.onboarding

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import fm.bae.app.AppSessionHolder
import fm.bae.app.BaeLogger
import fm.bae.app.BugReports
import fm.bae.app.DisplayError
import fm.bae.app.data.LibraryClosingSteps
import fm.bae.app.data.LibraryOpenProgress
import fm.bae.app.ui.components.RemovalLoss
import fm.bae.fastvalues.LatestSource
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import uniffi.bae_bridge.BridgeClosingProgress
import uniffi.bae_bridge.BridgeException
import uniffi.bae_bridge.BridgeHost
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryRemoval
import uniffi.bae_bridge.BridgeLibraryStanding
import uniffi.bae_bridge.BridgeOpenProgress

private val logger = BaeLogger("bae.WelcomeLibraries")

/** The libraries on this device as the welcome last read them, or why they couldn't be read. */
internal sealed interface WelcomeLibrariesList {
    data object Loading : WelcomeLibrariesList

    data class Loaded(
        val libraries: List<BridgeLibrary>,
    ) : WelcomeLibrariesList

    data class Failed(
        val error: DisplayError,
    ) : WelcomeLibrariesList
}

/** How a library stands with its storage, as the details sheet last read it. */
internal sealed interface StandingRead {
    data object Loading : StandingRead

    data class Loaded(
        val standing: BridgeLibraryStanding,
    ) : StandingRead

    data class Failed(
        val error: DisplayError,
    ) : StandingRead
}

/** The library whose details the person asked for, with how it stands with its storage. */
internal data class LibraryDetails(
    val library: BridgeLibrary,
    val standing: StandingRead,
)

/** A library the person is asked to remove, with what removing it loses. */
internal data class PendingRemoval(
    val library: BridgeLibrary,
    val loss: RemovalLoss,
)

/**
 * The open that counts or removes a library, and the removal itself, running
 * from the welcome, with the steps each reports. [removing] is false while the
 * library is only being opened to count what removing it loses.
 */
internal data class RunningRemoval(
    val libraryId: String,
    val removing: Boolean,
    val opening: LatestSource<BridgeOpenProgress>?,
    val closing: LatestSource<BridgeClosingProgress>?,
)

/**
 * A removal that failed, shown in a dialog naming [library], with what the
 * person confirmed, when they had: Retry runs it again from there, and asks
 * again when the failure came before they were asked.
 */
internal data class FailedRemoval(
    val library: BridgeLibrary,
    val error: DisplayError,
    val confirmed: PendingRemoval?,
)

/**
 * What the welcome does with a listed library beyond removing it: [onOpen]
 * opens it, and [onFilesRemain] goes on to delete the files of one that left
 * its store but not this device.
 */
internal class WelcomeLibraryActions(
    val onOpen: (BridgeLibrary) -> Unit,
    val onFilesRemain: (DisplayError?) -> Unit,
)

/** Where a removal reports its steps: the open's, when it opens the library, and the removal's own. */
internal fun interface RemovalSteps {
    fun show(
        opening: LatestSource<BridgeOpenProgress>?,
        closing: LatestSource<BridgeClosingProgress>,
    )
}

/** What the welcome calls on to list the libraries on this device, and to read and remove one. */
internal class WelcomeLibrariesCore(
    val listLibraries: suspend () -> List<BridgeLibrary>,
    val removals: LibraryRemovalsCore,
)

/** What [LibraryRemovals] calls on to read how a library stands and remove it. */
internal class LibraryRemovalsCore(
    /**
     * How the library stands with its storage. The library the host has open
     * answers from its live sync status; any other is read as it last stood,
     * without opening it.
     */
    val libraryStanding: suspend (String) -> BridgeLibraryStanding,
    /**
     * Whether removing the library would discard changes this device hasn't
     * sent. Asking opens it; the open's steps go to the callback.
     */
    val unsentBeforeRemoval: suspend (String, (LatestSource<BridgeOpenProgress>) -> Unit) -> Boolean,
    /**
     * Open the library and remove it, closing the handle it opened. An open that fails throws its
     * `BridgeOpenException`, and a removal that fails its `BridgeException`.
     */
    val removeOpened: suspend (String, RemovalSteps) -> BridgeLibraryRemoval,
    /** Remove a library that can't open, without opening it. */
    val removeUnopenable: suspend (String, RemovalSteps) -> BridgeLibraryRemoval,
) {
    companion object {
        /** The core over the process's [host], following each call's steps in [scope]. */
        fun live(
            host: BridgeHost,
            scope: CoroutineScope,
            bugs: BugReports,
        ) = LibraryRemovalsCore(
            libraryStanding = { host.libraryStanding(it) },
            unsentBeforeRemoval = { libraryId, onOpening ->
                LibraryOpenProgress(host, scope, bugs).use { progress ->
                    onOpening(progress.steps)
                    host.unsentBeforeRemoval(libraryId, progress.opening)
                }
            },
            removeOpened = { libraryId, steps ->
                LibraryClosingSteps(host, scope, bugs).use { closing ->
                    LibraryOpenProgress(host, scope, bugs).use { progress ->
                        steps.show(progress.steps, closing.steps)
                        AppSessionHolder.removeClosedLibrary(host, libraryId, progress.opening, closing.closing)
                    }
                }
            },
            removeUnopenable = { libraryId, steps ->
                LibraryClosingSteps(host, scope, bugs).use { closing ->
                    steps.show(null, closing.steps)
                    host.removeUnopenableLibrary(libraryId, closing.closing)
                }
            },
        )
    }
}

/**
 * The libraries on this device, listed on the welcome, each with Details and
 * Remove through [removals]. None is open on the welcome. A removal that
 * left the store but not this device's files for it goes to the screen that
 * finishes deleting them. [askToRemove] names the library the open library
 * closed to remove, which the welcome asks about once the list holds it.
 */
internal class WelcomeLibraries(
    scope: CoroutineScope,
    private val core: WelcomeLibrariesCore,
    private val errorDisplay: (BridgeException) -> DisplayError?,
    onFilesRemain: (DisplayError?) -> Unit,
    private var askToRemove: String?,
    private val bugs: BugReports,
) {
    var list by mutableStateOf<WelcomeLibrariesList>(WelcomeLibrariesList.Loading)
        private set

    val removals =
        LibraryRemovals(
            scope,
            core.removals,
            errorDisplay,
            onRemoved = ::load,
            onFilesRemain = onFilesRemain,
        )

    /**
     * Ask to remove the library the open library closed for, once the list
     * holds it. A list that failed says so already, and the ask waits for a
     * list; a list that lacks the library that just closed is a bug.
     */
    fun askRequested() {
        val requested = askToRemove
        val libraries = (list as? WelcomeLibrariesList.Loaded)?.libraries
        if (requested == null || libraries == null) return
        askToRemove = null
        libraries.firstOrNull { it.id == requested }?.let(removals::askToRemove) ?: bugs.report(
            "WelcomeLibraries.askRequested",
            IllegalStateException("the library $requested closed for removal, and the welcome doesn't list it"),
        )
    }

    /** Read the libraries on this device. */
    suspend fun load() {
        list =
            try {
                WelcomeLibrariesList.Loaded(core.listLibraries())
            } catch (e: CancellationException) {
                throw e
            } catch (e: BridgeException) {
                // A refused listing isn't the same as no libraries, so it shows as a failure. Nothing to show
                // means core reported a cancellation, and the last list stands.
                val shown = errorDisplay(e)
                if (shown == null) {
                    logger.debug("listing the libraries was cancelled", e)
                    return
                }
                logger.error("listing the libraries failed", e)
                WelcomeLibrariesList.Failed(shown)
            }
    }
}
