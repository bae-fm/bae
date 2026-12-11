package fm.bae.app.uitest

import uniffi.bae_bridge.AppHandle
import uniffi.bae_bridge.BridgeHost
import uniffi.bae_bridge.BridgeLibraryListing
import uniffi.bae_bridge.BridgeLibraryOpening
import uniffi.bae_bridge.initApp

/** A release build makes no launch for an interaction test, so nothing makes one. */
class UiTestLaunch private constructor()

/** The libraries on this device. */
@Suppress("UnusedParameter")
internal suspend fun initialLibraries(
    host: BridgeHost,
    launch: UiTestLaunch?,
): BridgeLibraryListing = host.listLibraries()

/** Open [libraryId]. */
@Suppress("UnusedParameter")
internal fun openLibraryHandle(
    libraryId: String,
    restorePlayback: Boolean,
    host: BridgeHost,
    opening: BridgeLibraryOpening,
    launch: UiTestLaunch?,
): AppHandle = initApp(libraryId, restorePlayback, host, opening)
