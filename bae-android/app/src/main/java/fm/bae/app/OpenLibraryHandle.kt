package fm.bae.app

import uniffi.bae_bridge.AppHandle
import uniffi.bae_bridge.AppHandleInterface
import uniffi.bae_bridge_people.BridgePeopleInterface

/**
 * The bridge handle of one open library: every call the app makes on it, and
 * closing it, which only the open library that owns it does.
 */
interface OpenLibraryHandle :
    AppHandleInterface,
    AutoCloseable {
    val peopleArea: BridgePeopleInterface get() = people()
}

/** The session's people calls, or the bridge's when a caller uses its handle directly. */
val AppHandleInterface.peopleArea: BridgePeopleInterface
    get() = (this as? OpenLibraryHandle)?.peopleArea ?: people()

/** The bridge's own [AppHandle] as the [OpenLibraryHandle] an open library owns. */
class BridgeLibraryHandle(
    handle: AppHandle,
) : OpenLibraryHandle,
    AppHandleInterface by handle,
    AutoCloseable by handle
