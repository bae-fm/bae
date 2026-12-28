package fm.bae.app.data

import android.content.Context
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import fm.bae.app.DisplayError
import fm.bae.app.ErrorDisplays
import fm.bae.app.R
import fm.bae.app.diagnosticDetail
import kotlinx.coroutines.CoroutineScope
import uniffi.bae_bridge.BridgeHistoryPlay
import uniffi.bae_bridge_albums.BridgeArtistSortCriterion
import uniffi.bae_bridge_albums.BridgeComposerSortCriterion
import uniffi.bae_bridge_people.BridgeMergeCandidate
import uniffi.bae_bridge_people.BridgePersonSectionKind
import uniffi.bae_bridge_shared.BridgeAlbumAppearance
import uniffi.bae_bridge_shared.BridgeArtistSummary
import uniffi.bae_bridge_shared.BridgeComposerSummary
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeSortCriterion
import uniffi.bae_bridge_transfers.BridgeDownloadOp
import uniffi.bae_bridge_transfers.BridgePhoneReleaseFilter
import uniffi.bae_bridge_transfers.BridgePhoneReleaseRow

class PageError(
    val error: DisplayError,
    val onRetry: () -> Unit,
) {
    /**
     * The error for a list read that failed with [failure]. This app writes [headline], and the notice
     * shows core's diagnostic under Details. The notice offers Retry, which calls [onRetry], unless core
     * says reading again cannot fix the failure. A read that answered another list's is worded as
     * [failedReadShown] says.
     */
    constructor(
        headline: String,
        failure: BridgeException,
        errors: ErrorDisplays,
        onRetry: () -> Unit,
    ) : this(failedReadShown(headline, failure, errors), onRetry)
}

/**
 * What a failed list read's notice says. A read that answered another list's is a bug, so it says core's line for one
 * in place of [headline], and it offers Retry, which opens the list's reads again, though core offers none for a bug.
 */
private fun failedReadShown(
    headline: String,
    failure: BridgeException,
    errors: ErrorDisplays,
): DisplayError {
    val core = errors.display(failure)
    if (failure.isOtherListsAnswer) {
        return checkNotNull(core) { "core words every diagnostic" }.copy(offersRetry = true)
    }
    // Core shows nothing for a cancellation, so the notice still offers Retry.
    return DisplayError(headline, failure.diagnosticDetail, core?.offersRetry != false)
}

/** What a library list's body draws, from its reads' latest answers. */
sealed interface ListPageState {
    /** The list's reads have not said yet whether it is empty. */
    data object Waiting : ListPageState

    /** A read failed, and its failure stands in the rows' place until the read answers again. */
    data class Failed(
        val error: PageError,
    ) : ListPageState

    /** The list's reads answered: the body draws the list's rows, or what stands in their place when it [isEmpty]. */
    data class Listed(
        val isEmpty: Boolean,
    ) : ListPageState
}

/** A library list whose body draws its [state]. */
interface BrowserPageState {
    val state: ListPageState
}

data class AlbumBrowseParameters(
    val criterion: BridgeSortCriterion,
    val groupByArtist: Boolean,
)

class AlbumPageStore(
    private val library: Library,
    appContext: Context,
    errors: ErrorDisplays,
    scope: CoroutineScope,
) : ListBrowserPageStore<AlbumBrowseParameters, BridgeAlbumAppearance>(
        appContext,
        errors,
        scope,
    ) {
    fun activate(
        criterion: BridgeSortCriterion,
        groupByArtist: Boolean = false,
    ) {
        activate(AlbumBrowseParameters(criterion, groupByArtist))
    }

    override fun open(parameter: AlbumBrowseParameters): ListReads<BridgeAlbumAppearance> =
        library.albumList(listOf(parameter.criterion), parameter.groupByArtist)
}

class ArtistPageStore(
    private val library: Library,
    appContext: Context,
    errors: ErrorDisplays,
    scope: CoroutineScope,
) : ListBrowserPageStore<BridgeArtistSortCriterion, BridgeArtistSummary>(
        appContext,
        errors,
        scope,
    ) {
    override fun open(parameter: BridgeArtistSortCriterion) = library.artistList(parameter)
}

class ComposerPageStore(
    private val library: Library,
    appContext: Context,
    errors: ErrorDisplays,
    scope: CoroutineScope,
) : ListBrowserPageStore<BridgeComposerSortCriterion, BridgeComposerSummary>(
        appContext,
        errors,
        scope,
    ) {
    override fun open(parameter: BridgeComposerSortCriterion) = library.composerList(parameter)
}

/** The download queue as the Downloads screen draws it: its entries in the order queued. */
class DownloadPageStore(
    private val library: Library,
    appContext: Context,
    errors: ErrorDisplays,
    scope: CoroutineScope,
) : ListBrowserPageStore<Unit, BridgeDownloadOp>(
        appContext,
        errors,
        scope,
        loadFailed = R.string.pinning_load_failed,
    ) {
    override fun open(parameter: Unit): ListReads<BridgeDownloadOp> = library.downloadList()
}

/** The phones' Releases page: the library's releases under one filter, by album title. */
class PhoneReleasePageStore(
    private val library: Library,
    appContext: Context,
    errors: ErrorDisplays,
    scope: CoroutineScope,
) : ListBrowserPageStore<BridgePhoneReleaseFilter, BridgePhoneReleaseRow>(
        appContext,
        errors,
        scope,
        loadFailed = R.string.releases_load_failed,
    ) {
    override fun open(parameter: BridgePhoneReleaseFilter) = library.phoneReleaseList(parameter)
}

/** Whose plays History lists: everyone's with a null [person], else those of the person with that member id. */
data class HistoryOf(
    val person: String?,
)

/** History's plays, newest first, under the days they were played. */
class HistoryPageStore(
    private val library: Library,
    appContext: Context,
    errors: ErrorDisplays,
    scope: CoroutineScope,
) : ListBrowserPageStore<HistoryOf, BridgeHistoryPlay>(
        appContext,
        errors,
        scope,
    ) {
    override fun open(parameter: HistoryOf): ListReads<BridgeHistoryPlay> = library.historyList(parameter.person)
}

/** What a merge's finder searches: the people [text] finds, everyone but [personId]. */
data class PersonMergeSearch(
    val personId: String,
    val text: String,
)

/** The people a merge's finder finds; this store opens a new read for each text. */
class PersonMergePageStore(
    private val library: Library,
    appContext: Context,
    errors: ErrorDisplays,
    scope: CoroutineScope,
) : ListBrowserPageStore<PersonMergeSearch, BridgeMergeCandidate>(
        appContext,
        errors,
        scope,
    ) {
    override fun open(parameter: PersonMergeSearch) = library.personMergeList(parameter.personId, parameter.text)
}

/** Which section of whose page a [PersonSectionPageStore] lists. */
data class PersonSectionRequest(
    val personId: String,
    val section: BridgePersonSectionKind,
)

/** The rows of one section of a person's page; each section of a page has a store of its own. */
class PersonSectionPageStore(
    private val library: Library,
    appContext: Context,
    errors: ErrorDisplays,
    scope: CoroutineScope,
) : ListBrowserPageStore<PersonSectionRequest, PersonRow>(
        appContext,
        errors,
        scope,
        loadFailed = R.string.person_load_failed,
    ) {
    /**
     * Where the view's latest answer ends the section; null until the view answers. A section's read takes the end
     * from the rows' own variant and refuses another list's rows.
     */
    val sectionEnd: PersonSectionEnd? by derivedStateOf { viewDelivery?.sectionEnd }

    override fun open(parameter: PersonSectionRequest): ListReads<PersonRow> =
        library.personSectionList(parameter.personId, parameter.section)
}

class BrowserPageStores(
    private val library: Library,
    private val appContext: Context,
    private val errors: ErrorDisplays,
    private val scope: CoroutineScope,
) {
    /** A store for one section of a person's page, which its page deactivates when it leaves. */
    fun personSection() = PersonSectionPageStore(library, appContext, errors, scope)

    val albums = AlbumPageStore(library, appContext, errors, scope)
    val artists = ArtistPageStore(library, appContext, errors, scope)
    val personMerge = PersonMergePageStore(library, appContext, errors, scope)
    val composers = ComposerPageStore(library, appContext, errors, scope)
    val downloads = DownloadPageStore(library, appContext, errors, scope)
    val history = HistoryPageStore(library, appContext, errors, scope)
    val phoneReleases = PhoneReleasePageStore(library, appContext, errors, scope)
    val playlists = PlaylistListingStore(library::playlists, library::playlistsEmpty, appContext, errors, scope)

    /** The person's own playlists, which Add to playlist's sheet reads while it shows. */
    val playlistAddTargets = LiveValueStore(library::playlistAddTargets, scope)

    /** Whether the person can make a playlist, which every view with a create control reads. */
    val canCreatePlaylist = LiveValueStore(library::canCreatePlaylist, scope)

    fun cancel() {
        albums.end()
        artists.end()
        personMerge.end()
        composers.end()
        downloads.end()
        history.end()
        phoneReleases.end()
        playlists.end()
        playlistAddTargets.end()
        canCreatePlaylist.end()
    }
}
