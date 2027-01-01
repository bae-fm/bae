package fm.bae.app.fakecore

import uniffi.bae_bridge.BridgeBeforeRemoval
import uniffi.bae_bridge.BridgeJoinControl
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
    private val registered = libraries.associateByTo(linkedMapOf(), BridgeLibrary::id)

    private var lastOpenedId: String? = libraries.singleOrNull { it.isActive }?.id

    /** How often the app told core that it came to the front. */
    @Volatile
    var timesInFront = 0
        private set

    override fun cameToFront() {
        timesInFront += 1
    }

    open fun newJoinControl(): BridgeJoinControl = unfaked("newJoinControl")

    open fun opening(
        libraryId: String,
        restorePlayback: Boolean,
    ) {}

    fun openingPrepared(
        libraryId: String,
        restorePlayback: Boolean,
    ) = recordPrepared(OpenPrepared(libraryId, restorePlayback))

    protected open fun recordPrepared(call: OpenPrepared) {}

    @Synchronized
    fun opened(libraryId: String) {
        lastOpenedId = libraryId
    }

    @Synchronized
    protected fun register(library: BridgeLibrary) {
        registered[library.id] = library
    }

    @Synchronized
    protected fun unregister(libraryId: String) {
        registered.remove(libraryId)
        if (lastOpenedId == libraryId) lastOpenedId = null
    }

    open fun closed(libraryId: String) {}

    /** The app released [libraryId]'s handle. */
    open fun released(libraryId: String) {}

    open suspend fun removeOpenedLibrary(libraryId: String): BridgeLibraryRemoval = unfaked("removeLibrary for $libraryId")

    override suspend fun listLibraries(): BridgeLibraryListing =
        synchronized(this) {
            val listed =
                registered.values
                    .map { it.copy(isActive = it.id == lastOpenedId) }
                    .sortedWith(
                        compareByDescending<BridgeLibrary> { it.isActive }.thenBy { it.name == null }.thenBy { it.name },
                    )
            BridgeLibraryListing(libraries = listed, hasLibraries = listed.isNotEmpty(), activeNeighbors = null)
        }

    /** The fake has no unsent changes in any library it lists. */
    override suspend fun beforeRemoval(
        libraryId: String,
        opening: BridgeLibraryOpening,
    ): BridgeBeforeRemoval = BridgeBeforeRemoval(holdsUnsent = false, computerAway = null)

    override suspend fun unfinishedRemoval(): BridgeUnfinishedRemoval? = null
}
