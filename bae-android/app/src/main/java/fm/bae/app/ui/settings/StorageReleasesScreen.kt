package fm.bae.app.ui.settings

import android.content.Context
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import fm.bae.app.DisplayError
import fm.bae.app.OpenLibrary
import fm.bae.app.R
import fm.bae.app.creditLineText
import fm.bae.app.factsLine
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidContentUnavailable
import fm.bae.app.ui.components.AndroidLibraryRow
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.components.AndroidSegmentedControl
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.retryAction
import fm.bae.app.ui.rememberScreenScope
import fm.bae.screensubscription.pulled
import kotlinx.coroutines.CoroutineScope
import uniffi.bae_bridge.BridgePhoneReleaseCounts
import uniffi.bae_bridge.BridgePhoneReleaseFilter
import uniffi.bae_bridge.BridgePhoneReleasePlace
import uniffi.bae_bridge.BridgePhoneReleaseRow

/** The filters of the Releases page, in the order its control lists them. */
private val releaseFilters =
    listOf(BridgePhoneReleaseFilter.ALL, BridgePhoneReleaseFilter.PINNED, BridgePhoneReleaseFilter.NOT_PINNED)

/** What the Releases page shows of its two reads. */
internal sealed interface ReleasesShown {
    /** Neither read has returned yet: the page shows nothing under its control. */
    data object Loading : ReleasesShown

    /** A read failed: the page shows why in place of its list, with Retry when reading again can help. */
    data class Failed(
        val error: DisplayError,
        val onRetry: () -> Unit,
    ) : ReleasesShown

    /** The rows under the filter, and how many there are with their files' total size. */
    data class Loaded(
        val rows: List<BridgePhoneReleaseRow>,
        val counts: BridgePhoneReleaseCounts,
    ) : ReleasesShown
}

/**
 * The library's releases by album title, each with where this phone keeps its files, which the person only reads,
 * under a control that keeps all of them, the ones this phone keeps whole, or the rest. It follows core's two reads
 * while it shows.
 */
@Composable
internal fun StorageReleasesScreen(
    session: OpenLibrary,
    onBack: () -> Unit,
) {
    var selected by rememberSaveable { mutableIntStateOf(0) }
    val filter = releaseFilters[selected]
    val scope = rememberScreenScope()
    val reads = remember(session, scope) { PhoneReleaseReads(session, scope) }
    DisposableEffect(reads) { onDispose(reads::stop) }
    LaunchedEffect(reads, filter) { reads.show(filter) }
    AndroidStorageReleases(
        selected = selected,
        onSelect = { selected = it },
        onBack = onBack,
        shown = reads.shown(filter),
    )
}

/** The two reads of the Releases page, the rows and their count, each asked for by the filter. */
private class PhoneReleaseReads(
    session: OpenLibrary,
    scope: CoroutineScope,
) {
    private var rowsFailure by mutableStateOf<DisplayError?>(null)
    private var countsFailure by mutableStateOf<DisplayError?>(null)
    private val rows =
        KeyedRead<BridgePhoneReleaseFilter, List<BridgePhoneReleaseRow>>(
            scope,
            "the releases",
            { filter -> session.appHandle.subscribePhoneReleases(filter).let { pulled(it::next, it::cancel) } },
            { error -> session.errors.display(error)?.let { rowsFailure = it } },
            onValue = { rowsFailure = null },
        )
    private val counts =
        KeyedRead<BridgePhoneReleaseFilter, BridgePhoneReleaseCounts>(
            scope,
            "the releases' count",
            { filter -> session.appHandle.subscribePhoneReleaseCounts(filter).let { pulled(it::next, it::cancel) } },
            { error -> session.errors.display(error)?.let { countsFailure = it } },
            onValue = { countsFailure = null },
        )
    private var asked by mutableStateOf<BridgePhoneReleaseFilter?>(null)

    fun show(filter: BridgePhoneReleaseFilter) {
        asked = filter
        rows.show(filter)
        counts.show(filter)
    }

    fun stop() {
        rows.hide()
        counts.hide()
        rowsFailure = null
        countsFailure = null
    }

    /** The last rows and count that both reads returned for one filter, shown while the reads of another one start. */
    private var lastLoaded: ReleasesShown.Loaded? = null

    /**
     * What the page shows: the failure of either read, else the rows and count both reads returned for [filter], else
     * the last pair they returned for one filter, so the page never pairs one filter's rows with another's count and
     * never empties while a newly chosen filter reads.
     */
    fun shown(filter: BridgePhoneReleaseFilter): ReleasesShown {
        (rowsFailure ?: countsFailure)?.let { error ->
            return ReleasesShown.Failed(error) {
                asked?.let {
                    stop()
                    show(it)
                }
            }
        }
        val listed = rows.shown.at(filter)
        val total = counts.shown.at(filter)
        if (listed != null && total != null) lastLoaded = ReleasesShown.Loaded(listed, total)
        return lastLoaded ?: ReleasesShown.Loading
    }
}

/** The Releases page over what core read: its [selected] filter, and the list or why there is none. */
@Composable
internal fun AndroidStorageReleases(
    selected: Int,
    onSelect: (Int) -> Unit,
    onBack: () -> Unit,
    shown: ReleasesShown,
) {
    val format = rememberByteFormat()
    val context = LocalContext.current
    AndroidScreen(
        title = stringResource(R.string.storage_releases),
        onBack = onBack,
        modifier = Modifier.fillMaxSize(),
    ) {
        AndroidSegmentedControl(
            options =
                listOf(
                    stringResource(R.string.releases_filter_all),
                    stringResource(R.string.releases_filter_pinned),
                    stringResource(R.string.releases_filter_not_pinned),
                ),
            selected = selected,
            onSelect = onSelect,
            modifier = Modifier.padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.related),
        )
        when (shown) {
            ReleasesShown.Loading -> {}

            is ReleasesShown.Failed -> {
                Box(modifier = Modifier.fillMaxSize()) {
                    AndroidNotice(
                        error = shown.error,
                        look = NoticeLook.CENTERED,
                        action = shown.error.retryAction(onClick = shown.onRetry),
                        modifier = Modifier.align(Alignment.Center),
                    )
                }
            }

            is ReleasesShown.Loaded -> {
                ReleaseList(shown, format, context)
            }
        }
    }
}

@Composable
private fun ReleaseList(
    shown: ReleasesShown.Loaded,
    format: (ULong) -> String,
    context: Context,
) {
    val count = shown.counts.releases.toInt()
    val summary =
        context.factsLine(
            listOf(pluralStringResource(R.plurals.releases_count, count, count), format(shown.counts.totalSize)),
        )
    Column(modifier = Modifier.fillMaxSize()) {
        Text(
            text = summary,
            style = ThemeText.fine.style,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier = Modifier.padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.inline),
        )
        if (shown.counts.releases == 0uL) {
            Box(modifier = Modifier.fillMaxSize()) {
                AndroidContentUnavailable(
                    message = stringResource(R.string.releases_none),
                    modifier = Modifier.align(Alignment.Center),
                )
            }
        } else {
            LazyColumn(modifier = Modifier.fillMaxSize()) {
                items(shown.rows, key = { it.releaseId }) { release ->
                    AndroidLibraryRow(
                        title = release.title,
                        subtitle = releaseFacts(context, release, format),
                        trailing = release.place.words(),
                        art = release.cover,
                    )
                }
            }
        }
    }
}

/** Where the release's files are on this phone, in words. */
@Composable
private fun BridgePhoneReleasePlace.words(): String =
    stringResource(
        when (this) {
            BridgePhoneReleasePlace.PINNED -> R.string.release_place_pinned
            BridgePhoneReleasePlace.PINNING -> R.string.pinning
            BridgePhoneReleasePlace.IN_CLOUD -> R.string.release_place_in_cloud
            BridgePhoneReleasePlace.ON_ANOTHER_DEVICE -> R.string.release_place_on_another_device
        },
    )

/** The line under a release's title: its credits, then its files' size. */
private fun releaseFacts(
    context: Context,
    release: BridgePhoneReleaseRow,
    format: (ULong) -> String,
): String = context.factsLine(listOf(context.creditLineText(release.artistLine), format(release.totalSize)))
