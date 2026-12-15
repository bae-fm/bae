package fm.bae.app.ui.onboarding

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import fm.bae.app.BaeLogger
import fm.bae.app.DisplayError
import fm.bae.app.ui.components.RemovalLoss
import fm.bae.fastvalues.LatestSource
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.channels.ReceiveChannel
import uniffi.bae_bridge.BridgeClosingProgress
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryListing
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeLibraryStanding
import uniffi.bae_bridge_shared.BridgeOpenProgress

private val logger = BaeLogger("bae.WelcomeLibraries")

/** The libraries on this device as the welcome last read them, or why they couldn't be read. */
sealed interface WelcomeLibrariesList {
    data object Loading : WelcomeLibrariesList

    data class Loaded(
        val libraries: List<BridgeLibrary>,
        val hasLibraries: Boolean,
    ) : WelcomeLibrariesList

    data class Failed(
        val error: DisplayError,
    ) : WelcomeLibrariesList
}

/** Whether the welcome has a library or an unreadable installation to list. */
internal fun WelcomeLibrariesList.Loaded.listsAnything(unreadableInstallation: String?): Boolean =
    hasLibraries || unreadableInstallation != null

/** How a library stands with its storage, as the details sheet last read it. */
sealed interface StandingRead {
    data object Loading : StandingRead

    data class Loaded(
        val standing: BridgeLibraryStanding,
    ) : StandingRead

    data class Failed(
        val error: DisplayError,
    ) : StandingRead
}

/** The library whose details the person asked for, with how it stands with its storage. */
data class LibraryDetails(
    val library: BridgeLibrary,
    val standing: StandingRead,
)

/** A library the person is asked to remove, with what removing it loses. */
data class PendingRemoval(
    val library: BridgeLibrary,
    val loss: RemovalLoss,
)

/**
 * The open that counts or removes a library, and the removal itself, running
 * from the welcome, with the steps each reports. [removing] is false while the
 * library is only being opened to count what removing it loses.
 */
data class RunningRemoval(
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
data class FailedRemoval(
    val library: BridgeLibrary,
    val error: DisplayError,
    val confirmed: PendingRemoval?,
)

/**
 * What the welcome does with a listed library beyond removing it: [onOpen]
 * opens it, and [onFilesRemain] goes on to delete the files of one that left
 * its store but not this device. [removalAsks] carries each library the
 * Libraries screen closed to remove.
 */
class WelcomeLibraryActions(
    val onOpen: (BridgeLibrary) -> Unit,
    val onFilesRemain: (DisplayError?) -> Unit,
    val removalAsks: ReceiveChannel<BridgeLibrary>,
)

/** Where a removal reports its steps: the open's, when it opens the library, and the removal's own. */
fun interface RemovalSteps {
    fun show(
        opening: LatestSource<BridgeOpenProgress>?,
        closing: LatestSource<BridgeClosingProgress>,
    )
}

/** What the welcome calls on to list the libraries on this device, and to read and remove one. */
class WelcomeLibrariesCore(
    val listLibraries: suspend () -> BridgeLibraryListing,
    val removals: LibraryRemovalsCore,
)

/**
 * The libraries on this device, listed on the welcome, each with Details and
 * Remove through [removals]. None is open on the welcome. A removal that
 * left the store but not this device's files for it goes to the screen that
 * finishes deleting them. [removalAsks] carries each library the Libraries
 * screen closed to remove, which the welcome asks about.
 */
class WelcomeLibraries(
    scope: CoroutineScope,
    private val core: WelcomeLibrariesCore,
    private val errorDisplay: (BridgeException) -> DisplayError?,
    onFilesRemain: (DisplayError?) -> Unit,
    private val removalAsks: ReceiveChannel<BridgeLibrary>,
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

    /** Ask to remove each library the Libraries screen closes for it, until the caller stops. */
    suspend fun askRequested() {
        for (library in removalAsks) removals.askToRemove(library)
    }

    /** Read the libraries on this device. */
    suspend fun load() {
        list =
            try {
                val listing = core.listLibraries()
                WelcomeLibrariesList.Loaded(listing.libraries, listing.hasLibraries)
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
