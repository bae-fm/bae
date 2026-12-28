package fm.bae.app.data

import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.remember
import fm.bae.app.BaeLogger
import fm.bae.screensubscription.ReadAnswerWait
import fm.bae.screensubscription.ScreenSubscription
import fm.bae.screensubscription.UnansweredReads
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import uniffi.bae_bridge_albums.BridgeAlbumDetailRequest
import uniffi.bae_bridge_albums.BridgeAlbumHead
import uniffi.bae_bridge_albums.BridgeAlbumReleaseChoices
import uniffi.bae_bridge_albums.BridgeAlbumTrackList
import uniffi.bae_bridge_albums.BridgeLackedAlbum
import uniffi.bae_bridge_albums.BridgeRelease
import uniffi.bae_bridge_albums.BridgeReleaseDetails
import uniffi.bae_bridge_albums.BridgeReleaseStorageBand
import uniffi.bae_bridge_albums.BridgeTrackCredits
import uniffi.bae_bridge_people.BridgeLackedWork
import uniffi.bae_bridge_people.BridgePersonEditText
import uniffi.bae_bridge_people.BridgePersonEditTextRequest
import uniffi.bae_bridge_people.BridgePersonHead
import uniffi.bae_bridge_people.BridgeWorkReleaseSummary
import uniffi.bae_bridge_people.BridgeWorkSections
import uniffi.bae_bridge_playlists.BridgePlaylistEntryRow
import uniffi.bae_bridge_playlists.BridgePlaylistHead
import uniffi.bae_bridge_search.BridgeLibrarySearchSnapshot
import uniffi.bae_bridge_search.BridgeSearchResults
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeTrackRow
import uniffi.bae_bridge_shared.BridgeWorkSummary

private val logger = BaeLogger("bae.LibraryQueryStores")

const val SEARCH_DEBOUNCE_MS = 300L

/**
 * A live read's latest answer for what a screen shows now: nothing yet, the value it last delivered, or that its
 * last read failed. A failure replaces the value, so nothing shows a value that is no longer known to be current;
 * the read goes on, and its next value replaces the failure.
 */
sealed interface LiveQueryState<out Value> {
    /** The read has not answered what the screen shows now. */
    data object Waiting : LiveQueryState<Nothing>

    data class Answered<Value>(
        val value: Value,
    ) : LiveQueryState<Value>

    data class Failed(
        val error: BridgeException,
    ) : LiveQueryState<Nothing>
}

/** The value the read last answered with, or null while it waits or after it failed. */
val <Value> LiveQueryState<Value>.answer: Value?
    get() = (this as? LiveQueryState.Answered)?.value

/** Whether the read answered that the library holds no such item. */
val LiveQueryState<Any?>.answeredMissing: Boolean
    get() = this is LiveQueryState.Answered && value == null

/**
 * Where a detail read stands: the item it reads, none while it is closed, and that item's answer. Only [shownFor]
 * gives the answer, so a screen names the item it draws and gets no other item's.
 */
data class DetailReading<Id, Value>(
    private val item: Id?,
    private val answer: LiveQueryState<Value?>,
    private val sameItem: (Id, Id) -> Boolean,
) {
    /**
     * The read's answer for [wanted]: its detail, or null once no such item exists; waiting while the read is closed
     * or reads another item.
     */
    fun shownFor(wanted: Id): LiveQueryState<Value?> {
        val named = item != null && sameItem(item, wanted)
        return if (named) answer else LiveQueryState.Waiting
    }
}

/**
 * What this read answers for [item], a state that changes only when that answer does; waiting while there is no item.
 * Inline, so that the read is part of the composable that calls it, as `collectAsState` there would be.
 */
@Composable
inline fun <Id : Any, Value> DetailQueryStore<Id, Value>.collectShownFor(item: Id?): State<LiveQueryState<Value?>> {
    val reading = state.collectAsState()
    return remember(reading, item) {
        derivedStateOf { item?.let { reading.value.shownFor(it) } ?: LiveQueryState.Waiting }
    }
}

/**
 * One detail pane's live read, open while the pane shows an item: [activate] opens it or moves it to
 * the request the pane shows, [deactivate] ends it when the pane stops showing that item, and only a
 * value answering the request shown now reaches [state]. Two requests name the same item when
 * [sameItem] says so; moving between them keeps the last value until the new request's arrives.
 * The [UnansweredReads] of [scope] counts each request until its value or a failure arrives, or
 * the read ends.
 */
class DetailQueryStore<Id, Value>(
    private val scope: CoroutineScope,
    private val open: () -> DetailRead<Id, Value>,
    private val sameItem: (Id, Id) -> Boolean = { a, b -> a == b },
) {
    private var parameter: Id? = null
    private val mutableState =
        MutableStateFlow(DetailReading<Id, Value>(null, LiveQueryState.Waiting, sameItem))

    /** The item the read reads now, with its answer. */
    val state: StateFlow<DetailReading<Id, Value>> = mutableState.asStateFlow()
    private var read: DetailRead<Id, Value>? = null
    private var deliveries: ScreenSubscription<DetailDelivery<Id, Value>>? = null
    private val answer = ReadAnswerWait(scope.coroutineContext[UnansweredReads])

    fun activate(value: Id) {
        val shown = parameter
        if (shown == value && read != null) return
        parameter = value
        if (shown == null || !sameItem(shown, value)) {
            show(LiveQueryState.Waiting)
        }
        request(value)
    }

    /** Read the item shown now again on a fresh read, after one failed. */
    fun retry() {
        val current = parameter ?: return
        closeRead()
        show(LiveQueryState.Waiting)
        request(current)
    }

    /** End the read when it still shows the item [value] names, and keep its answer for the next read of that item. */
    fun deactivate(value: Id) {
        val shown = parameter ?: return
        if (!sameItem(shown, value)) return
        closeRead()
    }

    fun cancel() {
        parameter = null
        closeRead()
        show(LiveQueryState.Waiting)
    }

    private fun show(answer: LiveQueryState<Value?>) {
        mutableState.value = DetailReading(parameter, answer, sameItem)
    }

    private fun request(value: Id) {
        val current = read ?: openRead()
        answer.ask()
        try {
            current.setId(value)
        } catch (error: BridgeException) {
            answer.answer()
            show(LiveQueryState.Failed(error))
        }
    }

    private fun openRead(): DetailRead<Id, Value> {
        val opened = open()
        read = opened
        deliveries = ScreenSubscription.answering(opened, scope, answer, ::deliver, ::report)
        return opened
    }

    /** Only a value answering the item shown now reaches [state]. */
    private fun deliver(delivery: DetailDelivery<Id, Value>) {
        val shown = parameter
        if (shown != null && delivery.id == shown) {
            answer.answer()
            show(LiveQueryState.Answered(delivery.value))
        }
    }

    private fun report(error: BridgeException) {
        if (parameter != null) {
            answer.answer()
            show(LiveQueryState.Failed(error))
        } else {
            // Nothing is shown to report it on; the read goes on.
            logger.warning("detail read failed while showing nothing", error)
        }
    }

    private fun closeRead() {
        answer.answer()
        deliveries?.stop()
        deliveries = null
        read = null
    }
}

/** One search's results, with the text they answer. */
data class SearchAnswer(
    val query: String,
    val results: BridgeSearchResults,
)

/**
 * The search screen's one live search. [activate] moves it to the field's text once typing pauses,
 * so a run of keystrokes is one query change on one subscription; [deactivate] closes it when the
 * screen goes. Only a value answering the query standing now replaces [state], so the last text's
 * results stay until the new text's query answers.
 */
class SearchQueryStore(
    private val library: Library,
    private val scope: CoroutineScope,
) {
    private val mutableState = MutableStateFlow<LiveQueryState<SearchAnswer>>(LiveQueryState.Waiting)
    val state: StateFlow<LiveQueryState<SearchAnswer>> = mutableState.asStateFlow()
    private var query: String? = null
    private var search: LibrarySearch? = null
    private var deliveries: ScreenSubscription<BridgeLibrarySearchSnapshot>? = null
    private var debounce: Job? = null

    fun activate(value: String) {
        val trimmed = value.trim()
        if (query == trimmed) return
        query = trimmed
        // The last text's failure goes. Its results stay until the new text's query answers, but the results of a
        // closed search show again only for the text they answer.
        val last = mutableState.value
        if (last is LiveQueryState.Failed || (search == null && last.answer?.query != trimmed)) {
            mutableState.value = LiveQueryState.Waiting
        }
        debounce?.cancel()
        if (trimmed.isEmpty()) {
            search?.let { setQuery(it, null) }
            return
        }
        val live = open()
        debounce =
            scope.launch {
                delay(SEARCH_DEBOUNCE_MS)
                if (query == trimmed) setQuery(live, trimmed)
            }
    }

    /** End the search and keep its results, which show when the same text is searched again. */
    fun deactivate() {
        debounce?.cancel()
        debounce = null
        deliveries?.stop()
        deliveries = null
        query = null
        search = null
    }

    /** Open the standing query again, on a new search, after it failed. */
    fun retry() {
        val standing = query
        deactivate()
        standing?.let(::activate)
    }

    fun cancel() {
        deactivate()
        mutableState.value = LiveQueryState.Waiting
    }

    private fun open(): LibrarySearch {
        search?.let { return it }
        val live = library.librarySearch()
        search = live
        deliveries =
            ScreenSubscription(
                live,
                scope,
                onValue = { snapshot ->
                    // Only a value answering the query standing now is shown.
                    val answered = snapshot.query
                    if (answered != null && answered == query) {
                        mutableState.value = LiveQueryState.Answered(SearchAnswer(answered, snapshot.results))
                    }
                },
                onError = { error -> mutableState.value = LiveQueryState.Failed(error) },
            )
        return live
    }

    private fun setQuery(
        live: LibrarySearch,
        text: String?,
    ) {
        runCatching { live.setQuery(text) }
            .onFailure { error ->
                if (error !is BridgeException) throw error
                mutableState.value = LiveQueryState.Failed(error)
            }
    }
}

class LibraryQueryStores(
    library: Library,
    scope: CoroutineScope,
) {
    /** The album page's head, which the page opens for the album it shows. */
    val albumHead = DetailQueryStore<String, BridgeAlbumHead>(scope, library::albumHead)

    /**
     * The album page's release choices. When the page moves to another release of the same album,
     * this store keeps the last choices until the new release's arrive.
     */
    val albumChoices =
        DetailQueryStore<BridgeAlbumDetailRequest, Shown<BridgeAlbumDetailRequest, BridgeAlbumReleaseChoices?>>(
            scope,
            library::albumReleaseChoices,
        ) { a, b -> a.albumId == b.albumId }

    /** The album page's track list, kept as [albumChoices] is while the page moves to another release. */
    val albumTrackList =
        DetailQueryStore<BridgeAlbumDetailRequest, Shown<BridgeAlbumDetailRequest, BridgeAlbumTrackList?>>(
            scope,
            library::albumTrackList,
        ) { a, b -> a.albumId == b.albumId }

    /** The shown release's detail, kept as [albumChoices] is while the page moves to another release. */
    val albumRelease =
        DetailQueryStore<BridgeAlbumDetailRequest, Shown<BridgeAlbumDetailRequest, BridgeRelease?>>(
            scope,
            library::albumRelease,
        ) { a, b -> a.albumId == b.albumId }

    /** The storage of the release the album page shows: its transfer lines and its menu's Pin or Unpin. */
    val releaseStorage =
        DetailQueryStore<String, Shown<String, BridgeReleaseStorageBand?>>(scope, library::releaseStorage)

    /** The Details page's read, for the release the album page shows. */
    val releaseDetails = DetailQueryStore<String, BridgeReleaseDetails>(scope, library::releaseDetails)

    /** The track Credits sheet's read, for the track whose menu opened it. */
    val trackCredits = DetailQueryStore<String, BridgeTrackCredits>(scope, library::trackCredits)

    /** A person's page header, which the person page opens for the person it shows. */
    val person = DetailQueryStore<String, BridgePersonHead>(scope, library::personHead)

    /** The text the person editor's fields show, which the editor opens for the person and language it shows. */
    val personEditText =
        DetailQueryStore<BridgePersonEditTextRequest, BridgePersonEditText>(
            scope,
            library::personEditText,
            sameItem = { a, b -> a.personId == b.personId },
        )

    /** The page of an album the library lacks, for the item id of the lists that name the album. */
    val lackedAlbum = DetailQueryStore<String, BridgeLackedAlbum>(scope, library::lackedAlbum)

    /** The page of a work the library lacks, for the work's MusicBrainz id. */
    val lackedWork = DetailQueryStore<String, BridgeLackedWork>(scope, library::lackedWork)

    /** A work page's five reads, each for the work the page shows. */
    val workHead = DetailQueryStore<String, BridgeWorkSummary>(scope, library::workHead)
    val workParts = DetailQueryStore<String, List<BridgeWorkSummary>>(scope, library::workParts)
    val workReleases = DetailQueryStore<String, List<BridgeWorkReleaseSummary>>(scope, library::workReleases)
    val workTracks = DetailQueryStore<String, List<BridgeTrackRow>>(scope, library::workTracks)
    val workSections = DetailQueryStore<String, BridgeWorkSections>(scope, library::workSections)
    val playlistHead = DetailQueryStore<String, BridgePlaylistHead>(scope, library::playlistHead)
    val playlistEntries = DetailQueryStore<String, List<BridgePlaylistEntryRow>>(scope, library::playlistEntries)
    val search = SearchQueryStore(library, scope)

    /** Show the playlist [id]'s page: its head and its entries each follow it on a read of their own. */
    fun showPlaylist(id: String) {
        playlistHead.activate(id)
        playlistEntries.activate(id)
    }

    /** End the reads of the playlist [id]'s page when they still show it. */
    fun hidePlaylist(id: String) {
        playlistHead.deactivate(id)
        playlistEntries.deactivate(id)
    }

    /** Read the playlist page's head and entries again on fresh reads, after one failed. */
    fun retryPlaylist() {
        playlistHead.retry()
        playlistEntries.retry()
    }

    /** Show the work [id]'s page: each of its reads follows it. */
    fun showWork(id: String) {
        workHead.activate(id)
        workParts.activate(id)
        workReleases.activate(id)
        workTracks.activate(id)
        workSections.activate(id)
    }

    /** End the reads of the work [id]'s page when they still show it. */
    fun hideWork(id: String) {
        workHead.deactivate(id)
        workParts.deactivate(id)
        workReleases.deactivate(id)
        workTracks.deactivate(id)
        workSections.deactivate(id)
    }

    /** Read the work page again on fresh reads, after one failed. */
    fun retryWork() {
        workHead.retry()
        workParts.retry()
        workReleases.retry()
        workTracks.retry()
        workSections.retry()
    }

    /** Read the album page again on fresh reads, after one failed. */
    fun retryAlbumPage() {
        albumHead.retry()
        albumChoices.retry()
        albumRelease.retry()
        albumTrackList.retry()
    }

    fun cancel() {
        albumHead.cancel()
        albumChoices.cancel()
        albumTrackList.cancel()
        albumRelease.cancel()
        releaseStorage.cancel()
        releaseDetails.cancel()
        trackCredits.cancel()
        person.cancel()
        lackedAlbum.cancel()
        lackedWork.cancel()
        workHead.cancel()
        workParts.cancel()
        workReleases.cancel()
        workTracks.cancel()
        workSections.cancel()
        playlistHead.cancel()
        playlistEntries.cancel()
        search.cancel()
    }
}
