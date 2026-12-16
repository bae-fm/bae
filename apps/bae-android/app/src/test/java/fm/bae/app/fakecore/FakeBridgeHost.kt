package fm.bae.app.fakecore

import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryListing
import uniffi.bae_bridge.BridgeLibraryOpening
import uniffi.bae_bridge.BridgeLibraryRemoval
import uniffi.bae_bridge.BridgeUnfinishedRemoval

/**
 * The device as the fake core answers for it: the libraries it lists, and no removal that stopped partway. The host
 * calls no test fakes fail naming the call ([unfaked]).
 */
internal open class FakeBridgeHost(
    libraries: List<BridgeLibrary>,
) : NoJoinsHost() {
    protected val registered = libraries.associateByTo(linkedMapOf(), BridgeLibrary::id)

    /** The id of the library the device has open, which its listing marks active; null while none is open. */
    @Volatile
    private var openLibraryId: String? = null

    open fun opening(
        libraryId: String,
        restorePlayback: Boolean,
    ) {}

    fun opened(libraryId: String) {
        openLibraryId = libraryId
    }

    open fun closed(libraryId: String) {
        if (openLibraryId == libraryId) openLibraryId = null
    }

    open suspend fun removeOpenedLibrary(libraryId: String): BridgeLibraryRemoval = unfaked("removeLibrary for $libraryId")

    override suspend fun listLibraries(): BridgeLibraryListing {
        val listed = registered.values.map { it.copy(isActive = it.id == openLibraryId) }
        return BridgeLibraryListing(libraries = listed, hasLibraries = listed.isNotEmpty(), activeNeighbors = null)
    }

    /** The fake has no unsent changes in any library it lists. */
    override suspend fun unsentBeforeRemoval(
        libraryId: String,
        opening: BridgeLibraryOpening,
    ): Boolean = false

    override suspend fun unfinishedRemoval(): BridgeUnfinishedRemoval? = null
}
