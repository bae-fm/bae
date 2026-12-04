package fm.bae.app.ui.settings

import android.content.Context
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import fm.bae.app.OpenLibrary
import fm.bae.app.R
import fm.bae.app.creditLineText
import fm.bae.app.data.ListPageState
import fm.bae.app.data.PhoneReleasePageStore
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
import fm.bae.app.ui.library.rememberScreenRows
import kotlinx.coroutines.flow.distinctUntilChanged
import uniffi.bae_bridge.BridgeListCountExtra
import uniffi.bae_bridge.BridgePhoneReleaseFilter
import uniffi.bae_bridge.BridgePhoneReleasePlace
import uniffi.bae_bridge.BridgePhoneReleaseRow

/** The filters of the Releases page, in the order its control lists them. */
private val releaseFilters =
    listOf(BridgePhoneReleaseFilter.ALL, BridgePhoneReleaseFilter.PINNED, BridgePhoneReleaseFilter.NOT_PINNED)

/**
 * The library's releases by album title, each with where this phone keeps its files, which the person only reads,
 * under a control that keeps all of them, the ones this phone keeps whole, or the rest. Core keeps one window of the
 * list around the rows on screen, and the page keeps the last rows on screen while a newly chosen filter reads.
 */
@Composable
internal fun StorageReleasesScreen(
    session: OpenLibrary,
    onBack: () -> Unit,
) {
    var selected by rememberSaveable { mutableIntStateOf(0) }
    val page = session.browserPages.phoneReleases
    val screenRows = rememberScreenRows()
    DisposableEffect(page) {
        page.screenRows = screenRows
        onDispose(page::deactivate)
    }
    LaunchedEffect(page, selected) { page.activate(releaseFilters[selected]) }
    AndroidStorageReleases(selected = selected, onSelect = { selected = it }, onBack = onBack) {
        ReleasesBody(page)
    }
}

/** The list, or why there is none: a failed read, an empty list; nothing until the list's count returns. */
@Composable
private fun BoxScope.ReleasesBody(page: PhoneReleasePageStore) {
    val shown = page.state
    when {
        shown is ListPageState.Failed -> {
            AndroidNotice(
                error = shown.error.error,
                look = NoticeLook.CENTERED,
                action = shown.error.error.retryAction(onClick = shown.error.onRetry),
                modifier = Modifier.align(Alignment.Center),
            )
        }

        shown == ListPageState.Waiting -> {}

        shown == ListPageState.Counted(0) -> {
            AndroidContentUnavailable(
                message = stringResource(R.string.releases_none),
                modifier = Modifier.align(Alignment.Center).padding(ThemeSpace.page),
            )
        }

        else -> {
            val listState = rememberLazyListState()
            ReportVisibleReleases(page, listState)
            val totalSize = (page.countExtra as? BridgeListCountExtra.Storage)?.totalSize
            AndroidReleaseList(
                count = page.totalCount,
                totalSize = totalSize,
                row = { index -> page.rowAt(index) },
                listState = listState,
            )
        }
    }
}

/** Tells [page] which rows show, so core reads the window around them. The summary line is row 0. */
@Composable
private fun ReportVisibleReleases(
    page: PhoneReleasePageStore,
    listState: LazyListState,
) {
    LaunchedEffect(page, listState) {
        snapshotFlow {
            val visible = listState.layoutInfo.visibleItemsInfo.mapNotNull { it.key as? Int }
            (visible.firstOrNull() ?: 0) to (visible.lastOrNull() ?: 0)
        }.distinctUntilChanged()
            .collect { (first, last) -> page.reportVisibleRange(first, last) }
    }
}

/** The Releases page's bar and filter control, over the [body], which fills the rest of the screen. */
@Composable
internal fun AndroidStorageReleases(
    selected: Int,
    onSelect: (Int) -> Unit,
    onBack: () -> Unit,
    body: @Composable BoxScope.() -> Unit,
) {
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
        Box(modifier = Modifier.weight(1f).fillMaxWidth(), content = body)
    }
}

/** The summary line, then the [count] releases, each drawn once [row] has read it. */
@Composable
internal fun AndroidReleaseList(
    count: Int,
    totalSize: ULong?,
    row: (Int) -> BridgePhoneReleaseRow?,
    listState: LazyListState,
) {
    val format = rememberByteFormat()
    val context = LocalContext.current
    val releases = pluralStringResource(R.plurals.releases_count, count, count)
    LazyColumn(state = listState, modifier = Modifier.fillMaxSize()) {
        item(key = "summary") {
            Text(
                text = context.factsLine(listOf(releases, totalSize?.let(format))),
                style = ThemeText.fine.style,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.inline),
            )
        }
        // Keyed by place in the list, which is what the windows read by.
        items(count, key = { index -> index }) { index ->
            val release = row(index) ?: return@items
            AndroidLibraryRow(
                title = release.title,
                subtitle = releaseFacts(context, release, format),
                trailing = release.place.words(),
                art = release.cover,
            )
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
