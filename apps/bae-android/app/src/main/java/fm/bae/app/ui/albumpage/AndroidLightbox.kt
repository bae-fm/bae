package fm.bae.app.ui.albumpage

import android.os.Build
import android.view.WindowManager
import androidx.compose.animation.core.animate
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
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
import androidx.compose.foundation.pager.PagerState
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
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
import fm.bae.app.LocalBugReports
import fm.bae.app.R
import fm.bae.app.data.ImageContent
import fm.bae.app.data.LiveValue
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidIconButton
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.IconTone
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.launch
import uniffi.bae_bridge_albums.BridgePictureName
import uniffi.bae_bridge_shared.BridgeGallerySource
import uniffi.bae_bridge_shared.BridgeImageRef
import uniffi.bae_bridge_shared.BridgePictureTurn
import uniffi.bae_bridge_shared.bridgeDiscogsDataNotice

private const val DISMISS_THRESHOLD_DP = 150f
private const val DRAG_FADE_DISTANCE_MULTIPLIER = 2f
private const val DRAG_BACKDROP_FADE = 0.7f

/** Presents the release gallery over the album page. */
@Composable
fun AndroidAlbumLightbox(
    releaseId: String,
    cover: BridgeImageRef?,
    gallery: GalleryAccess,
    onDismiss: () -> Unit,
) = LightboxDialog(onDismiss) { AndroidLightbox(releaseId, cover, gallery, onDismiss) }

/** The dialog over a page that a lightbox fills, from edge to edge of the display. */
@Composable
fun LightboxDialog(
    onDismiss: () -> Unit,
    content: @Composable () -> Unit,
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
        content()
    }
}

/**
 * The release's pictures on the dark backdrop, with Close at the top end and the caption and strip at the foot.
 * While [gallery] waits for the pictures, the viewer opens on the release's copy of [cover].
 */
@Composable
fun AndroidLightbox(
    releaseId: String,
    cover: BridgeImageRef?,
    gallery: GalleryAccess,
    onDismiss: () -> Unit,
) = LightboxStage(onDismiss, modifier = Modifier.countsLayout("AndroidLightbox")) {
    GalleryContent(releaseId, cover, gallery, onDismiss)
}

/**
 * The dark backdrop of a lightbox with [content] on it. A swipe down closes the lightbox, and so does a tap that
 * nothing on the backdrop takes.
 */
@Composable
fun LightboxStage(
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier,
    content: @Composable BoxScope.() -> Unit,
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
                }.countsLayout("LightboxStage"),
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
            Box(modifier = Modifier.fillMaxSize().graphicsLayer { translationY = offsetY }, content = content)
        }
    }
}

/**
 * What a lightbox shows on its stage, with Close over it at the top end. [label] names the lightbox for a screen
 * reader, which says the name before Close: the shown picture's caption, or null while it shows no picture.
 */
@Composable
fun LightboxFace(
    label: String?,
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier,
    content: @Composable BoxScope.() -> Unit,
) {
    val named = label?.let { Modifier.semantics { contentDescription = it } } ?: Modifier
    // A notice on the stage is as tall as its words, so the box centres it.
    Box(
        modifier = modifier.fillMaxSize().then(named).countsLayout("LightboxFace"),
        contentAlignment = Alignment.Center,
    ) {
        content()
        GalleryCloseButton(onDismiss = onDismiss)
    }
}

/** What the viewer shows for what [gallery] returns: the pictures once core has them, until then the cover's own copy,
 *  and the failure when core could not read them, each with Close over it. The viewer is named for what the shown
 *  picture shows, its type, file name or place, so a screen reader says the name before Close. */
@Composable
private fun GalleryContent(
    releaseId: String,
    cover: BridgeImageRef?,
    gallery: GalleryAccess,
    onDismiss: () -> Unit,
) {
    val context = LocalContext.current
    val result = gallery.read()
    val value = (result as? LiveValue.Current)?.value
    val bugs = LocalBugReports.current
    val pictures = remember(value) { value?.let { context.galleryPictures(it, bugs) } }
    val shown = value?.shown
    LightboxFace(label = shown?.let { context.pictureNameText(it.picture.name) }, onDismiss = onDismiss) {
        when {
            result is LiveValue.Failed -> {
                AndroidNotice(
                    title = stringResource(R.string.image_load_failed),
                    advice = null,
                    error = result.error,
                    look = NoticeLook.STAGE,
                    action = null,
                )
            }

            value != null && shown != null && pictures != null -> {
                val discogs =
                    if (value.keepsDiscogsLine) {
                        LightboxDiscogsLine(
                            bridgeDiscogsDataNotice(),
                            shown.discogsPage,
                        )
                    } else {
                        null
                    }
                GalleryPager(
                    pager = rememberPagerState(shown.position.toInt()) { pictures.pictures.size },
                    pictures = pictures,
                    shown = pictures.pictures[shown.position.toInt()],
                    discogs = discogs,
                    showsStrip = value.showsStrip,
                    onFocus = gallery.focus,
                )
            }

            result is LiveValue.Current -> {
                // The library holds no such release, or it has nothing to show: there is nothing to look at.
                LaunchedEffect(Unit) { onDismiss() }
            }

            cover != null -> {
                // The cover opens at once, from the copy bae keeps, while core reads the release's pictures.
                val content =
                    remember(
                        releaseId,
                        cover,
                    ) { ImageContent.ReleaseImage(releaseId, BridgeGallerySource.Cover(cover)) }
                GalleryImage(
                    content = content,
                    label = context.pictureNameText(BridgePictureName.Cover),
                    turn = { BridgePictureTurn.FOCUSED },
                )
            }
        }
    }
}

/**
 * The pictures one page each in [pager], with the caption of the [shown] one, the [discogs] line under it and the strip
 * of every picture at the foot. [onFocus] takes the picture the person turned to. [pageKey] keeps the pager on its
 * picture while [pictures] gains or loses others.
 */
@Composable
fun <Key : Any> BoxScope.GalleryPager(
    pager: PagerState,
    pictures: GalleryPictures<Key>,
    shown: GalleryPicture<Key>,
    discogs: LightboxDiscogsLine?,
    showsStrip: Boolean,
    onFocus: (Key) -> Unit,
    pageKey: ((page: Int) -> Any)? = null,
) {
    val scope = rememberScreenScope()
    val current by rememberUpdatedState(pictures)
    LaunchedEffect(pager) {
        snapshotFlow { pager.settledPage }.drop(1).collect { onFocus(current.pictures[it].key) }
    }
    HorizontalPager(state = pager, key = pageKey, modifier = Modifier.fillMaxSize()) { page ->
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
            GalleryImage(content = content, label = picture.name) {
                if (page == pager.currentPage) BridgePictureTurn.FOCUSED else BridgePictureTurn.VISIBLE
            }
        }
    }
    GalleryFoot(
        pictures = pictures,
        shown = shown,
        discogs = discogs,
        showsStrip = showsStrip,
        onShow = { page -> scope.launch { pager.animateScrollToPage(page) } },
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
 * The gallery's foot at the bottom centre: the [shown] picture's caption, with the [discogs] line, over the strip of
 * every picture, when core says the gallery shows its strip.
 */
@Composable
private fun <Key : Any> BoxScope.GalleryFoot(
    pictures: GalleryPictures<Key>,
    shown: GalleryPicture<Key>,
    discogs: LightboxDiscogsLine?,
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
        AndroidLightboxCaption(label = shown.name, discogs = discogs)
        if (showsStrip) {
            AndroidThumbnailStrip(
                groups = pictures.groups,
                shown = shown.key,
                onShow = onShow,
                modifier = Modifier.fillMaxWidth(),
            )
        }
    }
}
