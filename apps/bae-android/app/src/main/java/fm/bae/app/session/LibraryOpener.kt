package fm.bae.app.session

import fm.bae.app.BridgeLibraryHandle
import fm.bae.app.CoreWaits
import fm.bae.app.OpenLibraryHandle
import fm.bae.app.counting
import fm.bae.app.uitest.UiTestLaunch
import fm.bae.app.uitest.initialLibraries
import fm.bae.app.uitest.openLibraryHandle
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.withContext
import uniffi.bae_bridge.AppHandle
import uniffi.bae_bridge.AppHandleInterface
import uniffi.bae_bridge.BridgeHost
import uniffi.bae_bridge.BridgeHostInterface
import uniffi.bae_bridge.BridgeJoinControl
import uniffi.bae_bridge.BridgeLibraryClosing
import uniffi.bae_bridge.BridgeLibraryListing
import uniffi.bae_bridge.BridgeLibraryOpening
import uniffi.bae_bridge.BridgeLibraryRemoval
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge.OpenedLibrary
import uniffi.bae_bridge.initApp
import uniffi.bae_bridge_shared.BridgeCancellation

/** A library that has just opened, which [AppSessionHolder] makes the open session. */
interface OpenedApp {
    /** The library's handle as core gave it, with nothing counted on it. */
    val raw: AppHandleInterface

    /** The handle as the open session holds it: a debug build counts its calls in the app's [CoreWaits]. */
    fun forSession(): OpenLibraryHandle
}

/**
 * What the app opens its libraries with, on the host it runs: the app makes one at launch
 * ([BaeApp.libraries]) and [AppSessionHolder] opens every library through it. The app's own is
 * [CoreLibraryOpener], over core; an interaction test makes its own over a fake core.
 */
interface LibraryOpener {
    /** The host the app lists, restores, joins and removes libraries on. */
    val host: BridgeHostInterface

    /** The object an open writes its steps to. */
    fun newOpening(): BridgeLibraryOpening

    /** The object a close or a removal writes its steps to. */
    fun newClosing(): BridgeLibraryClosing

    /** The object a restore, join or reset writes its steps to. */
    fun newSetup(): BridgeLibrarySetup

    /** Creates the stop for a cancellable bridge call. */
    fun newCancellation(): BridgeCancellation

    /** Creates the control for a running join. */
    fun newJoinControl(): BridgeJoinControl

    /** The libraries on this device when the app starts; an interaction test's launch creates the first one here. */
    suspend fun initialLibraries(): BridgeLibraryListing

    /** Open [libraryId] on the calling thread, which is not the main thread, writing its steps to [opening]. */
    fun open(
        libraryId: String,
        restorePlayback: Boolean,
        opening: BridgeLibraryOpening,
    ): OpenedApp

    /** Open and remove a library that has no open session, and close the handle. */
    suspend fun removeClosedLibrary(
        libraryId: String,
        opening: BridgeLibraryOpening,
        closing: BridgeLibraryClosing,
    ): BridgeLibraryRemoval

    /** Open the library that a restore, a join or a device reset produced, on the calling thread. */
    fun open(
        library: OpenedLibrary,
        restorePlayback: Boolean,
    ): OpenedApp
}

/**
 * Run [open] off the main thread, and return its library to a caller cancelled meanwhile too, which then closes it:
 * [open] blocks until core has opened the library, and only the returned handle can close it. The switch of threads is
 * inside [NonCancellable], not part of it: a `withContext` that switches threads checks its caller's cancel as it
 * returns, and would drop the library.
 */
internal suspend fun openOffMain(open: () -> OpenedApp): OpenedApp =
    withContext(NonCancellable) { withContext(Dispatchers.IO) { open() } }

/** The app's own opener: libraries open over core, on [bridgeHost]. */
class CoreLibraryOpener(
    val bridgeHost: BridgeHost,
    private val waits: CoreWaits?,
    private val launch: UiTestLaunch?,
) : LibraryOpener {
    override val host: BridgeHostInterface get() = bridgeHost

    override fun newOpening() = BridgeLibraryOpening(bridgeHost)

    override fun newClosing() = BridgeLibraryClosing(bridgeHost)

    override fun newSetup() = BridgeLibrarySetup(bridgeHost)

    override fun newCancellation() = BridgeCancellation()

    override fun newJoinControl() = BridgeJoinControl()

    override suspend fun initialLibraries(): BridgeLibraryListing = initialLibraries(bridgeHost, launch)

    override fun open(
        libraryId: String,
        restorePlayback: Boolean,
        opening: BridgeLibraryOpening,
    ): OpenedApp = CoreOpenedApp(openLibraryHandle(libraryId, restorePlayback, bridgeHost, opening, launch), waits)

    override suspend fun removeClosedLibrary(
        libraryId: String,
        opening: BridgeLibraryOpening,
        closing: BridgeLibraryClosing,
    ): BridgeLibraryRemoval {
        var opened: AppHandle? = null
        try {
            val handle =
                withContext(Dispatchers.IO) {
                    initApp(libraryId, false, bridgeHost, opening).also { opened = it }
                }
            return handle.removeLibrary(closing)
        } finally {
            opened?.let { handle -> withContext(NonCancellable + Dispatchers.IO) { handle.close() } }
        }
    }

    override fun open(
        library: OpenedLibrary,
        restorePlayback: Boolean,
    ): OpenedApp = CoreOpenedApp(library.open(restorePlayback), waits)
}

private class CoreOpenedApp(
    private val handle: AppHandle,
    private val waits: CoreWaits?,
) : OpenedApp {
    override val raw: AppHandleInterface get() = handle

    override fun forSession(): OpenLibraryHandle = waits?.counting(handle) ?: BridgeLibraryHandle(handle)
}
