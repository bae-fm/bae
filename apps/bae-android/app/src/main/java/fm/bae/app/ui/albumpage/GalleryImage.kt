package fm.bae.app.ui.albumpage

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.BaeLogger
import fm.bae.app.LocalBugReports
import fm.bae.app.LocalErrorDisplays
import fm.bae.app.R
import fm.bae.app.data.DecodeSize
import fm.bae.app.data.ImageContent
import fm.bae.app.data.ImageTurn
import fm.bae.app.data.LocalImageStore
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.ThemeIcon
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidProgressRing
import fm.bae.app.ui.components.ErrorAction
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.RingShare
import fm.bae.app.ui.work.countsLayout
import fm.bae.fastvalues.LatestSource
import fm.bae.fastvalues.LatestStream
import fm.bae.fastvalues.only
import kotlinx.coroutines.CancellationException
import uniffi.bae_bridge_shared.BridgePictureFit
import uniffi.bae_bridge_shared.BridgePictureTurn

private const val TAG = "bae.GalleryImage"
private val logger = BaeLogger(TAG)

/**
 * A gallery image decoded to the page bounds, which zooms from core's tiles where core
 * cuts them; the progress ring naming the load while it runs, a failure message if it fails.
 */
@Composable
internal fun GalleryImage(
    content: ImageContent,
    label: String,
    turn: () -> BridgePictureTurn,
) {
    val store = LocalImageStore.current
    val imageTurn = rememberImageTurn(content, turn)
    BoxWithConstraints(Modifier.fillMaxSize().countsLayout("GalleryImage"), contentAlignment = Alignment.Center) {
        val fitSize = DecodeSize.Slot(maxOf(constraints.maxWidth, constraints.maxHeight), BridgePictureFit.CONTAIN)
        var fitted by remember(content, fitSize) { mutableStateOf(store.cachedImage(content, fitSize)) }
        var attempt by remember(content) { mutableIntStateOf(0) }
        var failure by remember(content, attempt) { mutableStateOf<GalleryFailure?>(null) }
        val bugs = LocalBugReports.current
        val errors = LocalErrorDisplays.current
        // How far core's read of the picture has got: a stream for each load, so a Retry starts with none.
        val readShare = remember(content, fitSize, attempt) { LatestStream.pictureReadShare() }

        LaunchedEffect(content, fitSize, attempt) {
            if (fitted != null) return@LaunchedEffect
            val feed =
                store.followRead(content, fitSize, readShare, this) {
                    bugs.report("read how far a picture's read has got", it)
                }
            try {
                val loaded = store.image(content, fitSize, imageTurn)
                if (loaded == null) {
                    logger.warning("no bytes for gallery image $label")
                    failure = GalleryFailure.NoBytes
                } else {
                    fitted = loaded
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                logger.error("Failed to load gallery image $label", e)
                failure = galleryFailure(errors, bugs, "load a gallery image", e)
            } finally {
                feed?.cancel()
            }
        }

        val shown = fitted
        val failed = failure
        when {
            failed != null -> {
                GalleryImageFailed(failed) { attempt++ }
            }

            shown != null -> {
                val tiled = content.tiledSource
                if (tiled == null) {
                    FittedGalleryImage(bitmap = shown, contentDescription = label)
                } else {
                    ZoomableGalleryImage(
                        bitmap = shown,
                        source = tiled,
                        contentDescription = label,
                        onFailure = { failure = it },
                    )
                }
            }

            else -> {
                GalleryImageLoading(readShare.only)
            }
        }
    }
}

/**
 * What the load of [content] asks, which follows [turn] while it runs. [turn] is read beside composition, so turning
 * the page composes neither picture again.
 */
@Composable
private fun rememberImageTurn(
    content: ImageContent,
    turn: () -> BridgePictureTurn,
): ImageTurn {
    val imageTurn = remember(content) { ImageTurn(Snapshot.withoutReadObservation { turn() }) }
    val latest by rememberUpdatedState(turn)
    LaunchedEffect(imageTurn) { snapshotFlow { latest() }.collect { imageTurn.asked = it } }
    return imageTurn
}

/**
 * The ring naming the load of a gallery image, on the gallery's backdrop: it fills as far as core's read of the
 * picture's file has come, and turns while core counts nothing.
 */
@Composable
private fun GalleryImageLoading(share: LatestSource<Double>) {
    Column(
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.group),
        modifier = Modifier.countsLayout("GalleryImageLoading"),
    ) {
        AndroidProgressRing(
            RingShare.Followed(share, turnsWithoutShare = true),
            modifier = Modifier.size(ThemeIcon.large),
            onStage = true,
        )
        Text(
            text = stringResource(R.string.gallery_loading_image),
            style = ThemeText.body.style,
            color = BaeTheme.colors.onFillSecondary,
        )
    }
}

/** The notice of a picture that did not load, or whose tiles core could not give, which [onRetry] tries again. */
@Composable
private fun GalleryImageFailed(
    failure: GalleryFailure,
    onRetry: () -> Unit,
) {
    AndroidNotice(
        title = stringResource(R.string.image_load_failed),
        advice = null,
        error = failure.error,
        modifier = Modifier.countsLayout("GalleryImageFailed"),
        look = NoticeLook.STAGE,
        action =
            if (failure.offersRetry) {
                ErrorAction(stringResource(R.string.retry), onClick = onRetry)
            } else {
                null
            },
    )
}
