package fm.bae.app.shots

import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import fm.bae.app.BridgeFixtures
import fm.bae.app.data.LibraryHome
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.albumpage.AlbumPage
import fm.bae.app.ui.albumpage.AndroidAlbumMenu
import fm.bae.app.ui.albumpage.AndroidPinControl
import fm.bae.app.ui.albumpage.unpinParts
import fm.bae.app.ui.storage.AndroidStoragePinning
import fm.bae.app.ui.storage.DownloadsEmpty
import fm.bae.app.ui.storage.DownloadsList
import fm.bae.app.ui.storage.queueSummaryText
import org.junit.Test
import uniffi.bae_bridge_albums.BridgeReleaseDownloadStatus
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeQueueWait
import uniffi.bae_bridge_transfers.BridgeDownloadOp
import uniffi.bae_bridge_transfers.BridgeDownloadState

/** Why a pin failed on a board that shows a failed one. */
internal val networkUnreachable = BridgeException.Diagnostic(BridgeErrorCategory.Network, "Network unreachable")

/** The shots of the android.storage.pinning.* boards: the Pinning screen with a queue, with a failure, and empty. */
class PinningBoardShots : BaeBoardShot() {
    @Test
    fun androidAlbumPagePinFailed() =
        shot("android.album.page.pin-failed") {
            AlbumPinning(BridgeReleaseDownloadStatus.Failed(networkUnreachable))
        }

    @Test
    fun androidAlbumPagePinQueued() = shot("android.album.page.pin-queued") { AlbumPinning(BridgeReleaseDownloadStatus.Queued) }

    /** A pin that waits for a file that is missing on the computer that keeps the library. */
    @Test
    fun androidAlbumPagePinWaitingOriginalMissing() =
        shot(
            "android.album.page.pin-waiting-original-missing",
        ) { AlbumPinning(BridgeReleaseDownloadStatus.Waiting(KeptLibrary.missingOriginal)) }

    @Test
    fun androidAlbumPageTwoReleasesPinning() =
        shot("android.album.page.two-releases-pinning") { AlbumPinning(BridgeReleaseDownloadStatus.Downloading, twoReleases(boardAlbum())) }

    @Test
    fun androidAlbumUnpin() =
        shot("android.album.unpin") {
            InPlaceDialogScene(behind = { AlbumPageContent(boardAlbum(), playingLowTideHours) { AndroidAlbumMenu(boardMenu) } }) {
                unpinParts(LibraryHome.Cloud, dontShowAgain = { false }, onDontShowAgainChange = {}, onConfirm = {}, onDismiss = {})
            }
        }

    @Test
    fun androidStoragePinning() =
        shot("android.storage.pinning") {
            ScreenScene {
                Pinning(
                    failed = false,
                    summary = "1 pinning · 2 queued to pin",
                    ops =
                        listOf(
                            op("rel-1", "Late Arrivals", 10UL, 344_000_000UL, BridgeDownloadState.Active),
                            op("rel-2", "Winter Kitchen", 10UL, 331_000_000UL, BridgeDownloadState.Queued),
                            op("rel-3", "Glass Harbor", 9UL, 356_000_000UL, BridgeDownloadState.Queued),
                        ),
                )
            }
        }

    /** A failed pin beside a queued one whose release the library no longer has, so it has no title. */
    @Test
    fun androidStoragePinningFailed() =
        shot("android.storage.pinning.failed") {
            ScreenScene {
                Pinning(
                    failed = true,
                    summary = "1 failed · 1 queued to pin",
                    ops =
                        listOf(
                            op("rel-1", "Late Arrivals", 10UL, 344_000_000UL, BridgeDownloadState.Failed(networkUnreachable)),
                            op("rel-2", null, 4UL, 120_000_000UL, BridgeDownloadState.Queued),
                        ),
                )
            }
        }

    /** Three queued pins while Ana’s Mac, which keeps the library, does not answer. */
    @Test
    fun androidStoragePinningKeptOnNoAnswer() =
        shot("android.storage.pinning.kept-on-no-answer") {
            ScreenScene {
                val counts = BridgeFixtures.downloadCounts(queued = 3u, wait = BridgeQueueWait.Computer(KeptLibrary.COMPUTER))
                Pinning(
                    failed = false,
                    summary = queueSummaryText(LocalContext.current, counts),
                    ops =
                        listOf(
                            op("rel-1", "Late Arrivals", 10UL, 344_000_000UL, BridgeDownloadState.Queued),
                            op("rel-2", "Winter Kitchen", 10UL, 331_000_000UL, BridgeDownloadState.Queued),
                            op("rel-3", "Glass Harbor", 9UL, 356_000_000UL, BridgeDownloadState.Queued),
                        ),
                )
            }
        }

    @Test
    fun androidStoragePinningNone() =
        shot("android.storage.pinning.none") {
            ScreenScene { Pinning(failed = false, summary = "", ops = emptyList()) }
        }
}

/** The album page whose pin control shows [status], for [detail]. */
@Composable
private fun AlbumPinning(
    status: BridgeReleaseDownloadStatus,
    detail: AlbumPage = boardAlbum(),
) = ScreenScene {
    AlbumPageContent(
        detail = detail,
        bar = playingLowTideHours,
        storage = BridgeFixtures.releaseStorage(showsTransferLines = true),
        downloadControl = {
            AndroidPinControl(
                status = status,
                progress = PreviewData.downloadStore(downloadingReleaseId = "rel-1").latestProgress("rel-1"),
                onCancel = {},
                onRetry = {},
            )
        },
    ) { AndroidAlbumMenu(boardMenu) }
}

private fun op(
    releaseId: String,
    title: String?,
    files: ULong,
    bytes: ULong,
    state: BridgeDownloadState,
) = PreviewData.downloadOp(releaseId = releaseId, state = state, title = title, fileCount = files, totalSize = bytes)

@Composable
private fun Pinning(
    failed: Boolean,
    summary: String,
    ops: List<BridgeDownloadOp>,
) {
    val downloads =
        PreviewData.downloadStore(
            downloadingReleaseId = "rel-1",
            transfer = PreviewData.downloadTransferProgress(bytesDone = 120_000_000UL, bytesTotal = 344_000_000UL, fraction = 0.35),
        )
    AndroidStoragePinning(
        paused = mutableStateOf(false),
        hasDownloads = mutableStateOf(ops.isNotEmpty()),
        hasFailures = mutableStateOf(failed),
        concurrency = mutableStateOf(3u),
        concurrencyLimit = mutableStateOf(6u),
        onBack = {},
        onPauseToggle = {},
        onRetry = {},
        onSelectConcurrency = {},
    ) {
        if (ops.isEmpty()) {
            DownloadsEmpty(modifier = Modifier.align(Alignment.Center))
        } else {
            DownloadsList(
                summary = mutableStateOf(summary),
                count = ops::size,
                row = { ops[it] },
                downloads = downloads,
                listState = rememberLazyListState(),
                onCancel = {},
                onRetry = {},
            )
        }
    }
}
