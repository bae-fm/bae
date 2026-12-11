package fm.bae.app.uitest

import uniffi.bae_bridge.AppHandle
import uniffi.bae_bridge.BridgeHost
import uniffi.bae_bridge.BridgeLibraryListing
import uniffi.bae_bridge.BridgeLibraryOpening
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge.initApp
import uniffi.bae_bridge.initAppOnFixture
import java.util.concurrent.atomic.AtomicReference

/**
 * A debug build's launch for an interaction test ([fm.bae.app.session.BaeApp.uiTestLaunch]): the launch stands for
 * [device], and the first library it opens is written from the `LibraryFixture` JSON at [fixturePath]
 * (bae-app-base), so a later open finds the library already holding it.
 */
class UiTestLaunch(
    fixturePath: String,
    private val device: String,
) {
    private val fixture = AtomicReference<String?>(fixturePath)

    /**
     * The libraries on this device of [host]. When there are none, the launch first creates one for [device] and
     * releases it unopened, so that opening it by id writes the fixture into it.
     */
    internal suspend fun initialLibraries(host: BridgeHost): BridgeLibraryListing {
        val listing = host.listLibraries()
        if (listing.libraries.isNotEmpty()) return listing
        host.createLibrary(null, "UI Test", device, BridgeLibrarySetup(host)).close()
        return host.listLibraries()
    }

    /** The fixture's path the first time a launch asks for it, then null. */
    internal fun takeFixture(): String? = fixture.getAndSet(null)
}

/** The libraries on this device, with the library [launch] creates when there are none. */
internal suspend fun initialLibraries(
    host: BridgeHost,
    launch: UiTestLaunch?,
): BridgeLibraryListing = launch?.initialLibraries(host) ?: host.listLibraries()

/** Open [libraryId], written from [launch]'s fixture when this is the first library the launch opens. */
internal fun openLibraryHandle(
    libraryId: String,
    restorePlayback: Boolean,
    host: BridgeHost,
    opening: BridgeLibraryOpening,
    launch: UiTestLaunch?,
): AppHandle {
    val fixture = launch?.takeFixture() ?: return initApp(libraryId, restorePlayback, host, opening)
    return initAppOnFixture(libraryId, restorePlayback, fixture, host, opening)
}
