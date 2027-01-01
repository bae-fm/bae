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
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.creditLineText
import fm.bae.app.data.ConfigStore
import fm.bae.app.data.LibraryHome
import fm.bae.app.data.ListPageState
import fm.bae.app.data.PhoneReleasePageStore
import fm.bae.app.data.libraryHome
import fm.bae.app.factsLine
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.FollowPageRows
import fm.bae.app.ui.RowsFollowed
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidContentUnavailable
import fm.bae.app.ui.components.AndroidLibraryRow
import fm.bae.app.ui.components.AndroidLibraryRowPlaceholder
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.components.AndroidSegmentedControl
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.retryAction
import fm.bae.app.ui.rememberScreenRows
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_shared.bridgeOtherDeviceLine
import uniffi.bae_bridge_transfers.BridgePhoneReleaseFilter
import uniffi.bae_bridge_transfers.BridgePhoneReleasePlace
import uniffi.bae_bridge_transfers.BridgePhoneReleaseRow
import uniffi.bae_bridge_transfers.BridgeTransfersListCountExtra

/** The filters of the Releases page, in the order its control lists them. */
private val releaseFilters =
    listOf(BridgePhoneReleaseFilter.ALL, BridgePhoneReleaseFilter.PINNED, BridgePhoneReleaseFilter.NOT_PINNED)

/**
 * The library's releases by album title, each with where this phone keeps its files, which the person only reads,
 * under a control that keeps all of them, the ones this phone keeps whole, or the rest. Core keeps one window of the
 * list around the rows on screen, and the page keeps the last rows on screen while a newly chosen filter reads.
 */
@Composable
fun AndroidStorageReleasesContainer(
    session: OpenLibrary,
    modifier: Modifier = Modifier,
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
    AndroidStorageReleases(selected = selected, onSelect = {
        selected = it
    }, onBack = onBack, modifier = modifier.countsLayout("AndroidStorageReleasesContainer")) {
        ReleasesBody(page, session.configStore)
    }
}

/** The list, or why there is none: a failed read, an empty list; nothing until the list's count returns. */
@Composable
private fun BoxScope.ReleasesBody(
    page: PhoneReleasePageStore,
    config: ConfigStore,
) {
    val shown = page.state
    when {
        shown is ListPageState.Failed -> {
            AndroidNotice(
                error = shown.error.error,
                look = NoticeLook.CENTERED,
                action = shown.error.error.retryAction(onClick = shown.error.onRetry),
                modifier = Modifier.align(Alignment.Center).countsLayout("ReleasesBody"),
            )
        }

        shown == ListPageState.Waiting -> {}

        else -> {
            val listState = rememberLazyListState()
            // The summary line is above the releases.
            val followed = remember { RowsFollowed() }
            FollowPageRows(page, listState, followed, itemsAbove = 1)
            // The page lists releases once the count answered, and the count's read refuses one without the total.
            val storage = page.transfersCountExtra as? BridgeTransfersListCountExtra.Storage
            storage?.let {
                AndroidReleaseList(
                    home = config.libraryHome(),
                    count = page.totalCount,
                    positions = { page.positionCount },
                    totalSize = it.totalSize,
                    row = { index -> page.rowAt(index) },
                    listState = listState,
                    modifier = followed.modifier.countsLayout("ReleasesBody"),
                )
            }
        }
    }
}

/** The Releases page's bar and filter control, over the [body], which fills the rest of the screen. */
@Composable
fun AndroidStorageReleases(
    selected: Int,
    onSelect: (Int) -> Unit,
    onBack: () -> Unit,
    modifier: Modifier = Modifier,
    body: @Composable BoxScope.() -> Unit,
) {
    AndroidScreen(
        title = stringResource(R.string.storage_releases),
        onBack = onBack,
        modifier = modifier.fillMaxSize().countsLayout("AndroidStorageReleases"),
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

/** The summary line, then the [count] releases of the library at [home], each drawn once [row] has read it. */
@Composable
fun AndroidReleaseList(
    home: LibraryHome,
    count: Int,
    positions: () -> Int,
    totalSize: ULong,
    row: (Int) -> BridgePhoneReleaseRow?,
    listState: LazyListState,
    modifier: Modifier = Modifier,
) {
    val format = rememberByteFormat()
    val context = LocalContext.current
    val releases = pluralStringResource(R.plurals.releases_count, count, count)
    LazyColumn(state = listState, modifier = modifier.fillMaxSize().countsLayout("AndroidReleaseList")) {
        item(key = "summary") {
            Text(
                text = context.factsLine(listOf(releases, format(totalSize))),
                style = ThemeText.fine.style,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.inline),
            )
        }
        if (count == 0) {
            item(key = "none") {
                AndroidContentUnavailable(
                    message = stringResource(R.string.releases_none),
                    modifier = Modifier.fillMaxWidth().padding(ThemeSpace.page),
                )
            }
        }
        // Keyed by release, so that a release stays on screen as others come and go above it.
        items(positions(), key = { index -> row(index)?.releaseId ?: "release-slot-$index" }) { index ->
            val release = row(index)
            if (release == null) {
                AndroidLibraryRowPlaceholder()
            } else {
                AndroidLibraryRow(
                    title = release.title,
                    subtitle = releaseFacts(context, release, format),
                    trailing = release.place.words(home),
                    art = release.cover,
                )
            }
        }
    }
}

/** Where the release's files are, in words: on this phone, at the library's [home] or on another device. */
@Composable
private fun BridgePhoneReleasePlace.words(home: LibraryHome): String =
    when (this) {
        BridgePhoneReleasePlace.Pinned -> {
            stringResource(R.string.release_place_pinned)
        }

        BridgePhoneReleasePlace.Pinning -> {
            stringResource(R.string.pinning)
        }

        BridgePhoneReleasePlace.InCloud -> {
            when (home) {
                LibraryHome.Cloud -> stringResource(R.string.release_place_in_cloud)
                is LibraryHome.Computer -> stringResource(R.string.release_place_on_computer, home.name)
            }
        }

        is BridgePhoneReleasePlace.OnAnotherDevice -> {
            LocalContext.current.coreString(bridgeOtherDeviceLine(device))
        }
    }

/** The line under a release's title: its credits, then its files' size. */
private fun releaseFacts(
    context: Context,
    release: BridgePhoneReleaseRow,
    format: (ULong) -> String,
): String = context.factsLine(listOf(context.creditLineText(release.artistLine), format(release.totalSize)))
