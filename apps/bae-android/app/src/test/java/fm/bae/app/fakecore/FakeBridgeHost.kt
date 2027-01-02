package fm.bae.app.fakecore

import fm.bae.app.BridgeFixtures
import uniffi.bae_bridge.BridgeBeforeRemoval
import uniffi.bae_bridge.BridgeJoinControl
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryListing
import uniffi.bae_bridge.BridgeLibraryLoading
import uniffi.bae_bridge.BridgeLibraryOpening
import uniffi.bae_bridge.BridgeLibraryRemoval
import uniffi.bae_bridge.BridgeLibraryState
import uniffi.bae_bridge.BridgeOpened
import uniffi.bae_bridge.BridgeStartWork
import uniffi.bae_bridge.BridgeStartup
import uniffi.bae_bridge.BridgeStartupAnswer
import uniffi.bae_bridge.BridgeUnfinishedRemoval
import uniffi.bae_bridge_shared.BridgeCancellation
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeOpenException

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

    /** The app opens [libraryId]; what this throws is why it does not open. */
    open fun opening(
        libraryId: String,
        restorePlayback: Boolean,
    ) {}

    /** The app starts. Once this returns, the start finds [unfinishedRemoval] and the libraries of [listing]. */
    protected open suspend fun started() {}

    /** A removal that stopped partway, which a start finds. */
    protected open fun unfinishedRemoval(): BridgeUnfinishedRemoval? = null

    override suspend fun startApp(
        restorePlayback: Boolean,
        loading: BridgeLibraryLoading,
        cancellation: BridgeCancellation,
    ): BridgeStartup {
        started()
        val app = loading as FakeLibraryLoading
        app.say(BridgeStartWork.FindingLibraries)
        val removal = unfinishedRemoval()
        if (removal?.filesRemain == true) return BridgeStartup(BridgeStartupAnswer.RemovalUnfinished(removal), notRemoved = null)
        val first =
            try {
                listing().libraries.firstOrNull()
            } catch (e: BridgeException) {
                return BridgeStartup(BridgeStartupAnswer.LibrariesNotFound(e), removal)
            }
        val state = first?.state
        val answer =
            when {
                first == null -> {
                    BridgeStartupAnswer.NoLibrary
                }

                state is BridgeLibraryState.Unreadable -> {
                    BridgeStartupAnswer.Unreadable(first.id, state.error)
                }

                else -> {
                    try {
                        BridgeStartupAnswer.Opened(first.id, open(first.id, restorePlayback, app))
                    } catch (e: BridgeOpenException) {
                        BridgeStartupAnswer.NotOpened(first.id, e)
                    }
                }
            }
        return BridgeStartup(answer, removal)
    }

    override suspend fun openLibrary(
        libraryId: String,
        restorePlayback: Boolean,
        loading: BridgeLibraryLoading,
        cancellation: BridgeCancellation,
    ): BridgeOpened = open(libraryId, restorePlayback, loading as FakeLibraryLoading)

    /**
     * Open [libraryId], finishing the reset or the restore that its listing says stopped partway, or saying the
     * finishing that stopped when [opening] fails with one.
     */
    private fun open(
        libraryId: String,
        restorePlayback: Boolean,
        loading: FakeLibraryLoading,
    ): BridgeOpened {
        loading.say(BridgeStartWork.Opening)
        try {
            opening(libraryId, restorePlayback)
        } catch (e: BridgeOpenException.ResetUnfinished) {
            loading.say(BridgeStartWork.FinishingReset(e.from))
            throw e
        } catch (e: BridgeOpenException.RestoreUnfinished) {
            loading.say(BridgeStartWork.FinishingRestore(libraryId))
            throw e
        }
        when (val state = stateOf(libraryId)) {
            is BridgeLibraryState.ResetUnfinished -> finish(libraryId, BridgeStartWork.FinishingReset(state.from), loading)
            is BridgeLibraryState.RestoreUnfinished -> finish(libraryId, BridgeStartWork.FinishingRestore(libraryId), loading)
            else -> Unit
        }
        return BridgeOpened(FakeOpenedHandle(libraryId), warning = null)
    }

    @Synchronized
    private fun stateOf(libraryId: String): BridgeLibraryState? = registered[libraryId]?.state

    /** Run [work], which finishes the reset or the restore of [libraryId], and open the library it made. */
    private fun finish(
        libraryId: String,
        work: BridgeStartWork,
        loading: FakeLibraryLoading,
    ) {
        loading.say(work)
        list(libraryId, BridgeFixtures.library(libraryId).state)
        loading.say(BridgeStartWork.Opening)
    }

    /** List [libraryId] as [state] says. */
    @Synchronized
    fun list(
        libraryId: String,
        state: BridgeLibraryState,
    ) {
        registered[libraryId] = registered.getValue(libraryId).copy(state = state)
    }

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

    override suspend fun listLibraries(): BridgeLibraryListing = listing()

    /** The libraries on the device, as core lists them for the app and for a start. */
    protected open fun listing(): BridgeLibraryListing =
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
}
