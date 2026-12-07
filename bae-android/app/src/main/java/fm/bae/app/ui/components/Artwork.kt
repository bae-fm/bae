package fm.bae.app.ui.components

import android.graphics.Bitmap
import androidx.compose.foundation.Image
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Dp
import fm.bae.app.BaeLogger
import fm.bae.app.R
import fm.bae.app.data.DecodeSize
import fm.bae.app.data.ImageContent
import fm.bae.app.data.ImageStore
import fm.bae.app.data.LocalImageStore
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeOpacity
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.CancellationException
import uniffi.bae_bridge.BridgeImageRef

private const val TAG = "bae.Artwork"
private val logger = BaeLogger(TAG)

internal sealed interface SlotState {
    data object Loading : SlotState

    /** There is no image: no cover at all, or core has no file for the one named. */
    data object Absent : SlotState

    /** The image exists but its read or decode failed; a tap reads it again. */
    data object Failed : SlotState

    data class Loaded(
        val bitmap: Bitmap,
    ) : SlotState
}

/**
 * Album cover clipped to a rounded square, a plain tile when there is none, or a
 * broken-image tile to tap to retry when it couldn't be loaded; [modifier] sets
 * the size. [dimmed] fades the cover for an unavailable album.
 */
@Composable
fun Artwork(
    cover: BridgeImageRef?,
    cornerRadius: Dp,
    iconPadding: Dp,
    modifier: Modifier = Modifier,
    contentDescription: String? = null,
    dimmed: Boolean = false,
) {
    ImageSlot(
        content = cover?.let { ImageContent.LibraryImage(it) },
        cornerRadius = cornerRadius,
        iconPadding = iconPadding,
        modifier = modifier.countsLayout("Artwork"),
        contentDescription = contentDescription,
        dimmed = dimmed,
    )
}

/**
 * Draws what [ImageStore] resolves [content] to at the slot's laid-out pixel size,
 * starting from the store's cache so a remounted row shows its art immediately.
 */
@Composable
fun ImageSlot(
    content: ImageContent?,
    cornerRadius: Dp,
    iconPadding: Dp,
    modifier: Modifier = Modifier,
    contentDescription: String? = null,
    dimmed: Boolean = false,
) {
    val store = LocalImageStore.current
    BoxWithConstraints(
        modifier =
            modifier
                .clip(RoundedCornerShape(cornerRadius))
                .alpha(if (dimmed) ThemeOpacity.dimmed else 1f)
                .countsLayout("ImageSlot"),
        contentAlignment = Alignment.Center,
    ) {
        val size = DecodeSize.FitTo(boundedPixelSize(constraints))
        var state by remember(content, size) { mutableStateOf(store.firstFrameState(content, size)) }
        // Each retry of a failed load is a new attempt the load below runs for.
        var attempt by remember(content, size) { mutableIntStateOf(0) }
        LaunchedEffect(content, size, attempt) {
            if (content != null && state !is SlotState.Loaded) {
                state = store.loadedState(content, size)
            }
        }
        SlotContent(
            state = state,
            iconPadding = iconPadding,
            contentDescription = contentDescription,
            onRetry = {
                state = SlotState.Loading
                attempt += 1
            },
        )
    }
}

/** What the slot draws before any load runs: the decode the store already holds. */
internal fun ImageStore.firstFrameState(
    content: ImageContent?,
    size: DecodeSize.FitTo,
): SlotState =
    when (content) {
        null -> SlotState.Absent
        else -> cachedImage(content, size)?.let { SlotState.Loaded(it) } ?: SlotState.Loading
    }

/** [content] decoded at [size], Absent when core has no such image, or Failed
 *  when reading or decoding it failed (logged here). */
internal suspend fun ImageStore.loadedState(
    content: ImageContent,
    size: DecodeSize.FitTo,
): SlotState {
    if (size.pixels <= 0) {
        // Unbounded slots decode the source whole; the layout needs fixing.
        logger.warning("image slot for ${content.description} has unbounded constraints")
    }
    return try {
        image(content, size)?.let { SlotState.Loaded(it) } ?: SlotState.Absent
    } catch (e: CancellationException) {
        throw e
    } catch (e: Exception) {
        logger.error("Failed to load ${content.description}", e)
        SlotState.Failed
    }
}

/** The decoded art, or the placeholder tile standing in for it. */
@Composable
private fun SlotContent(
    state: SlotState,
    iconPadding: Dp,
    contentDescription: String?,
    onRetry: () -> Unit,
) {
    when (state) {
        is SlotState.Loaded -> {
            Image(
                bitmap = state.bitmap.asImageBitmap(),
                contentDescription = contentDescription,
                contentScale = ContentScale.Crop,
                modifier = Modifier.fillMaxSize().countsLayout("SlotContent"),
            )
        }

        // Bytes not in yet, or no image to show: the tile alone.
        SlotState.Loading, SlotState.Absent -> {
            CoverTile(modifier = Modifier.countsLayout("SlotContent"))
        }

        SlotState.Failed -> {
            val retry = stringResource(R.string.retry)
            CoverTile(
                modifier =
                    Modifier
                        .clickable(
                            onClickLabel = retry,
                            onClick = onRetry,
                        ).countsLayout("SlotContent"),
            ) {
                Icon(
                    imageVector = SymbolIcons.BrokenImage,
                    contentDescription = stringResource(R.string.image_load_failed),
                    tint = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.padding(iconPadding),
                )
            }
        }
    }
}

/** The longer bounded edge of [constraints] in pixels, or 0 when neither is bounded. */
private fun boundedPixelSize(constraints: Constraints): Int {
    val width = if (constraints.hasBoundedWidth) constraints.maxWidth else 0
    val height = if (constraints.hasBoundedHeight) constraints.maxHeight else 0
    return maxOf(width, height)
}

/** The placeholder surface standing in for art, holding [content]: nothing, or the failed load's mark. */
@Composable
private fun CoverTile(
    modifier: Modifier = Modifier,
    content: @Composable () -> Unit = {},
) {
    Surface(
        color = BaeTheme.surfaces.missingArt,
        modifier = modifier.fillMaxSize().countsLayout("CoverTile"),
        content = content,
    )
}
