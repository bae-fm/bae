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

    /** The fake has no unsent changes in any library it lists. */
    override suspend fun unsentBeforeRemoval(
        libraryId: String,
        opening: BridgeLibraryOpening,
    ): Boolean = false

    override suspend fun unfinishedRemoval(): BridgeUnfinishedRemoval? = null
}
