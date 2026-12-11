package fm.bae.app.session

import fm.bae.app.DisplayError
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import uniffi.bae_bridge.BridgeLibraryListing

/** The local libraries on this device as the last listing found them. */
sealed interface LibraryListing {
    /** No listing has run yet. */
    data object Unlisted : LibraryListing

    data class Listed(
        val listing: BridgeLibraryListing,
    ) : LibraryListing

    /** The last listing failed, so which libraries there are isn't known. */
    data class Failed(
        val error: DisplayError,
    ) : LibraryListing
}

/**
 * Local libraries on this device, for the Libraries screen.
 * Replaced by each listing, including one that failed, so the screen never
 * shows an earlier list as current.
 */
internal class DiscoveredLibraries {
    private val state = MutableStateFlow<LibraryListing>(LibraryListing.Unlisted)
    val libraries: StateFlow<LibraryListing> = state.asStateFlow()

    fun replaceAll(listing: BridgeLibraryListing) {
        state.value = LibraryListing.Listed(listing)
    }

    fun fail(error: DisplayError) {
        state.value = LibraryListing.Failed(error)
    }
}
