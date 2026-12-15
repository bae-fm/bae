package fm.bae.app.fakecore

import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryListing
import uniffi.bae_bridge.BridgeLibraryOpening
import uniffi.bae_bridge.BridgeUnfinishedRemoval

/**
 * The device as the fake core answers for it: the libraries it lists, and no removal that stopped partway. The host
 * calls no test fakes fail naming the call ([unfaked]).
 */
internal open class FakeBridgeHost(
    private val libraries: List<BridgeLibrary>,
) : NoJoinsHost() {
    /** The id of the library the device has open, which its listing marks active; null while none is open. */
    @Volatile
    var openLibraryId: String? = null

    override suspend fun listLibraries(): BridgeLibraryListing {
        val listed = libraries.map { it.copy(isActive = it.id == openLibraryId) }
        return BridgeLibraryListing(libraries = listed, hasLibraries = listed.isNotEmpty(), activeNeighbors = null)
    }

    /** The libraries the app asked about unsent changes before it removed them, in order. The fake has none unsent. */
    val askedUnsent = mutableListOf<String>()

    override suspend fun unsentBeforeRemoval(
        libraryId: String,
        opening: BridgeLibraryOpening,
    ): Boolean {
        askedUnsent += libraryId
        return false
    }

    override suspend fun unfinishedRemoval(): BridgeUnfinishedRemoval? = null
}
