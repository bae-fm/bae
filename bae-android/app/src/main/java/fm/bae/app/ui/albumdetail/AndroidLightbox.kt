package fm.bae.app.ui.albumdetail

import android.os.Build
import android.view.WindowManager
import androidx.compose.animation.core.animate
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.traversalIndex
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.compose.ui.window.DialogWindowProvider
import androidx.core.view.WindowCompat
import fm.bae.app.BaeLogger
import fm.bae.app.LocalBugReports
import fm.bae.app.LocalErrorDisplays
import fm.bae.app.R
import fm.bae.app.data.DecodeSize
import fm.bae.app.data.ImageContent
import fm.bae.app.data.ImageTurn
import fm.bae.app.data.LiveValue
import fm.bae.app.data.LocalImageStore
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidIconButton
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidSpinner
import fm.bae.app.ui.components.ErrorAction
import fm.bae.app.ui.components.IconTone
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.launch
import uniffi.bae_bridge.BridgePictureTurn
import uniffi.bae_bridge_shared.BridgeCoverImageType
import uniffi.bae_bridge_shared.BridgeCoverKey
import uniffi.bae_bridge_shared.BridgeGallerySource
import uniffi.bae_bridge_shared.BridgeImageRef
import uniffi.bae_bridge_shared.BridgePictureName
import uniffi.bae_bridge_shared.BridgeReleaseShown
import uniffi.bae_bridge_shared.bridgeCoverImageTypeKey

private const val DISMISS_THRESHOLD_DP = 150f
private const val DRAG_FADE_DISTANCE_MULTIPLIER = 2f
private const val DRAG_BACKDROP_FADE = 0.7f
private const val TAG = "bae.AndroidLightbox"
private val logger = BaeLogger(TAG)

/**
 * Full-screen viewer over a release's pictures, which [read] gives grouped by source: swipe between them or tap a
 * thumbnail, pinch or double-tap to zoom, swipe down or tap off the picture to close. It opens on the release's
 * cover, which is drawn from bae's own copy of [cover] until [read] has the pictures.
 */
@Composable
fun AndroidLightbox(
    releaseId: String,
    cover: BridgeImageRef?,
    gallery: GalleryAccess,
    onDismiss: () -> Unit,
    typeKey: (BridgeCoverImageType) -> String = ::bridgeCoverImageTypeKey,
) {
    Dialog(
        onDismissRequest = onDismiss,
        // Without this the content gets no inset values and the caption renders
        // under the navigation bar.
        properties =
            DialogProperties(
                usePlatformDefaultWidth = false,
                decorFitsSystemWindows = false,
            ),
    ) {
        FullDisplayDialogWindow()
        GalleryViewer(releaseId, cover, gallery, onDismiss, typeKey, Modifier.countsLayout("AndroidLightbox"))
    }
}

/**
 * The viewer inside the lightbox's window: the gallery's pictures on the dark backdrop, Close at the top end and the
 * caption and strip at the foot. It holds no window, so a shot can draw it.
 */
@Composable
fun GalleryViewer(
    releaseId: String,
    cover: BridgeImageRef?,
    gallery: GalleryAccess,
    onDismiss: () -> Unit,
    typeKey: (BridgeCoverImageType) -> String,
    modifier: Modifier = Modifier,
) {
    val scope = rememberScreenScope()
    var offsetY by remember { mutableFloatStateOf(0f) }
    val dismissThresholdPx = with(LocalDensity.current) { DISMISS_THRESHOLD_DP.dp.toPx() }
    val backdrop = BaeTheme.colors.backdrop
    Surface(
        // The backdrop fades as the viewer is dragged down toward dismissal. The drag is read where the backdrop
        // draws, so each move of the finger redraws it and composes nothing.
        modifier =
            modifier
                .fillMaxSize()
                .drawBehind {
                    val dragProgress = (offsetY / (dismissThresholdPx * DRAG_FADE_DISTANCE_MULTIPLIER)).coerceIn(0f, 1f)
                    drawRect(backdrop.copy(alpha = backdrop.alpha * (1f - dragProgress * DRAG_BACKDROP_FADE)))
                }.countsLayout("GalleryViewer"),
        color = Color.Transparent,
    ) {
        // The outer box handles tapping off the picture and swiping down, and only the inner box moves, so the
        // gestures' coordinates stay fixed. What takes a tap itself, the picture, a thumbnail and Close, closes
        // nothing.
        Box(
            modifier =
                Modifier
                    .fillMaxSize()
                    .pointerInput(Unit) { detectTapGestures(onTap = { onDismiss() }) }
                    .pointerInput(Unit) {
                        detectVerticalDragGestures(
                            onVerticalDrag = { change, dragAmount ->
                                offsetY = (offsetY + dragAmount).coerceAtLeast(0f)
                                change.consume()
                            },
                            onDragEnd = {
                                if (offsetY > dismissThresholdPx) {
                                    onDismiss()
                                } else {
                                    scope.launch { animate(offsetY, 0f) { value, _ -> offsetY = value } }
                                }
                            },
                            onDragCancel = {
                                scope.launch { animate(offsetY, 0f) { value, _ -> offsetY = value } }
                            },
                        )
                    },
        ) {
            Box(modifier = Modifier.fillMaxSize().graphicsLayer { translationY = offsetY }) {
                GalleryContent(releaseId, cover, gallery, onDismiss, typeKey)
                GalleryCloseButton(onDismiss = onDismiss)
            }
        }
    }
}

/** What the viewer shows for what [gallery] reads: the pictures once core has them, until then the cover's own copy,
 *  and the failure when core could not read them. */
@Composable
private fun BoxScope.GalleryContent(
    releaseId: String,
    cover: BridgeImageRef?,
    gallery: GalleryAccess,
    onDismiss: () -> Unit,
    typeKey: (BridgeCoverImageType) -> String,
) {
    val context = LocalContext.current
    // Read here, where the pictures are drawn, so a new gallery redraws no more than this.
    val read = gallery.read()
    val value = (read as? LiveValue.Current)?.value
    val bugs = LocalBugReports.current
    val pictures = remember(value) { value?.let { context.galleryPictures(it, typeKey, bugs) } }
    val shown = value?.shown
    when {
        read is LiveValue.Failed -> {
            AndroidNotice(
                title = stringResource(R.string.image_load_failed),
                advice = null,
                error = read.error,
                look = NoticeLook.STAGE,
                action = null,
            )
        }

        value != null && shown != null && pictures != null -> {
            GalleryPager(value.showsStrip, shown, pictures, typeKey, onFocus = gallery.focus)
        }

        read is LiveValue.Current -> {
            // The library holds no such release, or it has nothing to show: there is nothing to look at.
            LaunchedEffect(Unit) { onDismiss() }
        }

        cover != null -> {
            // The cover opens at once, from the copy bae keeps, while core reads the release's pictures.
            val content =
                remember(releaseId, cover) { ImageContent.ReleaseImage(releaseId, BridgeGallerySource.Cover(cover)) }
            GalleryImage(
                content = content,
                label = context.pictureNameText(BridgePictureName.Cover, typeKey),
                turn = BridgePictureTurn.FOCUSED,
            )
        }
    }
}

/**
 * The pictures one page each, opening on the picture core shows (the release's cover), with that picture's caption
 * and the strip of every picture at the foot. The page the person turns to is the one core is told to show.
 */
@Composable
private fun BoxScope.GalleryPager(
    showsStrip: Boolean,
    shown: BridgeReleaseShown,
    pictures: GalleryPictures,
    typeKey: (BridgeCoverImageType) -> String,
    onFocus: (BridgeCoverKey) -> Unit,
) {
    val scope = rememberScreenScope()
    val pagerState =
        rememberPagerState(initialPage = shown.position.toInt(), pageCount = { pictures.pictures.size })
    val current by rememberUpdatedState(pictures)
    LaunchedEffect(pagerState) {
        snapshotFlow { pagerState.settledPage }.drop(1).collect { onFocus(current.pictures[it].key) }
    }
    // The viewer and the picture in it are named for what the picture shows: its type, file name or place.
    val shownName = LocalContext.current.pictureNameText(shown.picture.name, typeKey)
    Box(modifier = Modifier.fillMaxSize().semantics { contentDescription = shownName }) {
        HorizontalPager(state = pagerState, modifier = Modifier.fillMaxSize()) { page ->
            // The page shown is the picture the person looks at, ahead of one a swipe brings in.
            val turn = if (page == pagerState.currentPage) BridgePictureTurn.FOCUSED else BridgePictureTurn.VISIBLE
            val picture = pictures.pictures[page]
            val content = picture.content
            if (content == null) {
                // The bug is reported where the pictures are made; the page says it did not load.
                AndroidNotice(
                    title = stringResource(R.string.image_load_failed),
                    advice = null,
                    error = null,
                    look = NoticeLook.STAGE,
                    action = null,
                )
            } else {
                GalleryImage(content = content, label = picture.name, turn = turn)
            }
        }
    }
    GalleryFoot(
        pictures = pictures,
        shown = shown.picture.key,
        caption = shownName,
        showsStrip = showsStrip,
        onShow = { page -> scope.launch { pagerState.animateScrollToPage(page) } },
    )
}

/**
 * Stretch the dialog's window over the whole display, cutout included, so its
 * bottom doesn't hang off screen and Compose gets real inset values.
 */
@Composable
private fun FullDisplayDialogWindow() {
    val window = (LocalView.current.parent as DialogWindowProvider).window
    SideEffect {
        WindowCompat.setDecorFitsSystemWindows(window, false)
        window.attributes =
            window.attributes.apply {
                width = WindowManager.LayoutParams.MATCH_PARENT
                height = WindowManager.LayoutParams.MATCH_PARENT
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
                    layoutInDisplayCutoutMode =
                        WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
                }
                // Fit no system bars, so they arrive as insets instead.
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                    fitInsetsTypes = 0
                } else {
                    @Suppress("DEPRECATION")
                    flags = flags or
                        WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN or
                        WindowManager.LayoutParams.FLAG_LAYOUT_INSET_DECOR
                }
            }
    }
}

/** Close button, inset out of the status bar and any display cutout. */
@Composable
private fun BoxScope.GalleryCloseButton(onDismiss: () -> Unit) {
    AndroidIconButton(
        icon = SymbolIcons.Close,
        contentDescription = stringResource(R.string.close),
        onClick = onDismiss,
        modifier =
            Modifier
                .align(Alignment.TopEnd)
                // Close is read before the picture, as the board lists it, though it is drawn over it.
                .semantics { traversalIndex = -1f }
                .windowInsetsPadding(
                    WindowInsets.safeDrawing.only(WindowInsetsSides.Top + WindowInsetsSides.Horizontal),
                ).padding(ThemeSpace.inline)
                .countsLayout("GalleryCloseButton"),
        tone = IconTone.ON_FILL,
    )
}

/**
 * The gallery's foot at the bottom centre: the shown picture's [caption] over the strip of every picture, when core
 * says the gallery shows its strip.
 */
@Composable
private fun BoxScope.GalleryFoot(
    pictures: GalleryPictures,
    shown: BridgeCoverKey,
    caption: String,
    showsStrip: Boolean,
    onShow: (Int) -> Unit,
) {
    Column(
        modifier =
            Modifier
                .align(Alignment.BottomCenter)
                .windowInsetsPadding(
                    WindowInsets.safeDrawing.only(WindowInsetsSides.Bottom + WindowInsetsSides.Horizontal),
                ).padding(bottom = ThemeSpace.section)
                .countsLayout("GalleryFoot"),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        AndroidGalleryCaption(label = caption)
        if (showsStrip) {
            AndroidGalleryStrip(
                groups = pictures.groups,
                shown = shown,
                onShow = onShow,
                modifier = Modifier.fillMaxWidth(),
            )
        }
    }
}

/**
 * A gallery image decoded to the page bounds, which zooms from core's tiles; a
 * spinner naming the load while it runs, a failure message if it fails.
 */
@Composable
private fun GalleryImage(
    content: ImageContent,
    label: String,
    turn: BridgePictureTurn,
) {
    val store = LocalImageStore.current
    val imageTurn = rememberImageTurn(content, turn)
    BoxWithConstraints(Modifier.fillMaxSize().countsLayout("GalleryImage"), contentAlignment = Alignment.Center) {
        val fitSize = DecodeSize.FitTo(maxOf(constraints.maxWidth, constraints.maxHeight))
        var fitted by remember(content, fitSize) { mutableStateOf(store.cachedImage(content, fitSize)) }
        var attempt by remember(content) { mutableIntStateOf(0) }
        var failure by remember(content, attempt) { mutableStateOf<GalleryFailure?>(null) }
        val unloaded = stringResource(R.string.image_load_failed)
        val bugs = LocalBugReports.current
        val errors = LocalErrorDisplays.current

        LaunchedEffect(content, fitSize, attempt) {
            if (fitted != null) return@LaunchedEffect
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
            }
        }

        val shown = fitted
        val failed = failure
        when {
            failed != null -> {
                // A picture that did not load, or whose tiles core could not give, which the person may try again.
                AndroidNotice(
                    title = unloaded,
                    advice = null,
                    error = failed.error,
                    look = NoticeLook.STAGE,
                    action =
                        if (failed.offersRetry) {
                            ErrorAction(stringResource(R.string.retry)) { attempt++ }
                        } else {
                            null
                        },
                )
            }

            shown != null -> {
                ZoomableGalleryImage(
                    bitmap = shown,
                    content = content,
                    contentDescription = label,
                    onFailure = { failure = it },
                )
            }

            else -> {
                GalleryImageLoading()
            }
        }
    }
}

/** What the load of [content] asks, which follows [turn] while it runs. */
@Composable
private fun rememberImageTurn(
    content: ImageContent,
    turn: BridgePictureTurn,
): ImageTurn {
    val imageTurn = remember(content) { ImageTurn(turn) }
    SideEffect { imageTurn.asked = turn }
    return imageTurn
}

/** The spinner naming the load of a gallery image, on the gallery's backdrop. */
@Composable
private fun GalleryImageLoading() {
    Column(
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.group),
        modifier = Modifier.countsLayout("GalleryImageLoading"),
    ) {
        AndroidSpinner(color = BaeTheme.colors.onFill)
        Text(
            text = stringResource(R.string.gallery_loading_image),
            style = ThemeText.body.style,
            color = BaeTheme.colors.onFillSecondary,
        )
    }
}
