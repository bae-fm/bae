package fm.bae.app.ui.albumpage

import androidx.compose.foundation.Image
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.positionInRoot
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.hideFromAccessibility
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import fm.bae.app.LocalBugReports
import fm.bae.app.R
import fm.bae.app.data.DecodeSize
import fm.bae.app.data.LocalImageStore
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.ThemeIcon
import fm.bae.app.ui.appearance.ThemeRadius
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidSpinner
import fm.bae.app.ui.components.LoopingVectorView
import fm.bae.app.ui.components.SlotState
import fm.bae.app.ui.components.firstFrameState
import fm.bae.app.ui.components.loadedState
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.work.countsLayout
import fm.bae.app.ui.work.countsOnGloballyPositioned
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import uniffi.bae_bridge_shared.BridgePictureFit
import kotlin.math.roundToInt

private val THUMBNAIL_HEIGHT = 44.dp
private val RING_WIDTH = 2.dp
private val RING_GAP = 2.dp
private val OUTLINE_WIDTH = 1.dp
private const val TILE_SHARE = 0.16f

/**
 * The thumbnails of a lightbox's pictures, under its caption: each source's name over its
 * thumbnails, the sources apart and the thumbnails close, each thumbnail a button named by its picture and as tall as
 * [THUMBNAIL_HEIGHT] in the picture's own shape. The one [shown] has the accent ring, and the strip scrolls to put it
 * at the centre. A source that has not answered is its name with the spinner in place of thumbnails.
 */
@Composable
fun <Key : Any> AndroidThumbnailStrip(
    groups: List<GalleryGroup<Key>>,
    shown: Key?,
    onShow: (Int) -> Unit,
    modifier: Modifier = Modifier,
) {
    val scroll = rememberScrollState()
    val scope = rememberScreenScope()
    // Where the strip's left edge is in the window, and what the strip last put at its centre (with its place along
    // the strip then), so a scroll by hand is left where the person put it.
    val strip = remember(scroll, scope) { StripPlace<Key>(scroll, scope) }
    BoxWithConstraints(
        modifier =
            modifier
                .countsOnGloballyPositioned("AndroidThumbnailStrip") { strip.left = it.positionInRoot().x }
                .countsLayout("AndroidThumbnailStrip"),
    ) {
        val viewport = with(LocalDensity.current) { maxWidth.toPx() }
        Row(
            modifier =
                Modifier
                    .horizontalScroll(scroll)
                    .padding(horizontal = maxWidth / 2, vertical = ThemeSpace.compact),
            horizontalArrangement = Arrangement.spacedBy(ThemeSpace.section),
        ) {
            var index = 0
            groups.forEach { group ->
                // Its own traversal group, so a screen reader reads a source's name before its thumbnails and both
                // before the next source.
                Column(
                    modifier = Modifier.semantics { isTraversalGroup = true },
                    verticalArrangement = Arrangement.spacedBy(ThemeSpace.compact),
                ) {
                    Text(
                        text = group.name,
                        style = ThemeText.detail.style,
                        color = BaeTheme.colors.onFillSecondary,
                        maxLines = 1,
                    )
                    Row(
                        modifier = Modifier.height(THUMBNAIL_HEIGHT),
                        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.compact),
                    ) {
                        if (group.waiting) {
                            Box(modifier = Modifier.size(THUMBNAIL_HEIGHT), contentAlignment = Alignment.Center) {
                                AndroidSpinner(size = ThemeIcon.medium, color = BaeTheme.colors.onFill)
                            }
                        }
                        group.pictures.forEach { picture ->
                            val on = picture.key == shown
                            val page = index++
                            GalleryThumbnail(
                                picture = picture,
                                on = on,
                                onClick = { onShow(page) },
                                modifier =
                                    Modifier.countsOnGloballyPositioned("AndroidThumbnailStrip") { placed ->
                                        if (on) strip.centre(picture.key, placed, viewport)
                                    },
                            )
                        }
                    }
                }
            }
        }
    }
}

private class StripPlace<Key : Any>(
    private val scroll: ScrollState,
    private val scope: CoroutineScope,
) {
    var left = 0f
    private var centred: Pair<Key, Int>? = null

    /**
     * Scrolls the strip to put the thumbnail of [key] at the centre of its [viewport], unless it last put this one
     * there: with an animation when another picture was there before.
     */
    fun centre(
        key: Key,
        placed: LayoutCoordinates,
        viewport: Float,
    ) {
        val (target, moved) = newTarget(key, placed, viewport) ?: return
        scope.launch {
            if (moved) scroll.animateScrollTo(target) else scroll.scrollTo(target)
        }
    }

    /**
     * Where the strip scrolls to put the thumbnail of [key] at the centre of its [viewport], and whether another
     * picture was there before, or null when it last put this one there.
     */
    private fun newTarget(
        key: Key,
        placed: LayoutCoordinates,
        viewport: Float,
    ): Pair<Int, Boolean>? {
        // The thumbnail's centre along the strip, whatever the strip is scrolled to now. A picture that loads before
        // it changes this and not its width.
        val centre = (placed.positionInRoot().x - left + scroll.value + placed.size.width / 2f).roundToInt()
        if (centred == key to centre) return null
        val moved = centred?.let { it.first != key } ?: false
        centred = key to centre
        return (centre - viewport / 2).roundToInt() to moved
    }
}

/** One thumbnail: [picture] decoded to the strip's height in its own shape, a pulsing grey tile while it loads. */
@Composable
private fun GalleryThumbnail(
    picture: GalleryPicture<*>,
    on: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val store = LocalImageStore.current
    // The thumbnail takes its picture's shape, so it shows the whole picture.
    val decodeSize =
        DecodeSize.Slot(with(LocalDensity.current) { (THUMBNAIL_HEIGHT * 2).roundToPx() }, BridgePictureFit.CONTAIN)
    var state by remember(picture.content, decodeSize) {
        mutableStateOf(store.firstFrameState(picture.content, decodeSize))
    }
    LaunchedEffect(picture.content, decodeSize) {
        val content = picture.content
        if (content != null && state !is SlotState.Loaded) state = store.loadedState(content, decodeSize)
    }
    val shape = RoundedCornerShape(ThemeRadius.artwork)
    val shown = (state as? SlotState.Loaded)?.bitmap
    val loading = state is SlotState.Loading
    val ring = MaterialTheme.colorScheme.primary
    val outline = BaeTheme.colors.onFillSecondary
    val ringWidth = RING_WIDTH
    Box(
        modifier =
            modifier
                .height(THUMBNAIL_HEIGHT)
                .aspectRatio(shown?.let { it.width.toFloat() / it.height } ?: 1f)
                .drawWithContent {
                    drawContent()
                    // The ring is outside the picture, so it shows on a white scan; the others have a hairline,
                    // except a tile that is still loading.
                    if (!on && loading) return@drawWithContent
                    val reach = if (on) (RING_GAP + ringWidth / 2).toPx() else (OUTLINE_WIDTH / 2).toPx()
                    drawRoundRect(
                        color = if (on) ring else outline,
                        topLeft = Offset(-reach, -reach),
                        size = Size(size.width + reach * 2, size.height + reach * 2),
                        cornerRadius = CornerRadius(ThemeRadius.artwork.toPx() + reach),
                        style = Stroke(width = (if (on) ringWidth else OUTLINE_WIDTH).toPx()),
                    )
                }.clip(shape)
                .semantics {
                    role = Role.Button
                    contentDescription = picture.name
                    selected = on
                }.clickable(onClick = onClick)
                .countsLayout("GalleryThumbnail"),
    ) {
        if (shown != null) {
            Image(
                bitmap = shown.asImageBitmap(),
                contentDescription = null,
                contentScale = ContentScale.Crop,
                modifier = Modifier.fillMaxSize(),
            )
        } else {
            LoadingTile(pulses = loading)
        }
    }
}

/**
 * The grey tile standing in for a picture, pulsing while the picture downloads: its alpha goes to 45% and back, 650ms
 * each way, as Android's render thread plays it, unless the system's animations are off.
 */
@Composable
private fun LoadingTile(pulses: Boolean) {
    val colour =
        BaeTheme.colors.onFill
            .copy(alpha = TILE_SHARE)
            .toArgb()
    if (pulses) {
        val bugs = LocalBugReports.current
        // The tile is decoration, so its view is no stop for a screen reader.
        AndroidView(
            modifier = Modifier.fillMaxSize().semantics { hideFromAccessibility() }.countsLayout("LoadingTile"),
            factory = { context -> LoopingVectorView(context, R.drawable.gallery_tile_pulse, bugs, fill = true) },
            update = { tile -> tile.setLayers(listOf(LoopingVectorView.Layer(tint = colour))) },
        )
    } else {
        Box(modifier = Modifier.fillMaxSize().background(Color(colour)).countsLayout("LoadingTile"))
    }
}
