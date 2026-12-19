package fm.bae.app.fakecore

import uniffi.bae_bridge_search.BridgeSearch
import uniffi.bae_bridge_search.BridgeSearchResults
import uniffi.bae_bridge_search.BridgeTopPlayable
import uniffi.bae_bridge_search.LibrarySearchSubscription
import uniffi.bae_bridge_search.NoHandle
import uniffi.bae_bridge_shared.BridgeException

internal class FakeSearch(
    private val line: AnswerLine?,
    private val results: (String) -> BridgeSearchResults,
    private val topPlayable: (String) -> BridgeTopPlayable?,
    private val initialError: (String) -> BridgeException?,
    private val deliverImmediately: () -> Boolean,
    private val onSubscribe: (FakeLibrarySearchSubscription) -> Unit,
) : BridgeSearch(NoHandle) {
    override fun subscribeLibrarySearch(): LibrarySearchSubscription =
        FakeLibrarySearchSubscription(line) { query ->
            if (!deliverImmediately()) {
                null
            } else {
                initialError(query)?.let { Result.failure(it) } ?: Result.success(results(query))
            }
        }.also {
            line?.openReads?.opened("subscribeLibrarySearch", emptyList(), it)
            onSubscribe(it)
        }

    override suspend fun readSearchTopPlayable(query: String): BridgeTopPlayable? = topPlayable(query)
}
