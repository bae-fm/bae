package fm.bae.app.shots

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material3.AlertDialogDefaults
import androidx.compose.material3.BottomSheetDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.MenuDefaults
import androidx.compose.material3.ProvideTextStyle
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import builds.shots.WindowOverScreen
import builds.shots.windowOverScreen
import fm.bae.app.data.ImageStore
import fm.bae.app.data.LocalImageStore
import fm.bae.app.data.TestImages
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.AccentChoice
import fm.bae.app.ui.appearance.AppearanceMode
import fm.bae.app.ui.appearance.AppearancePreferences
import fm.bae.app.ui.appearance.SurfaceTone
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidDialogActions
import fm.bae.app.ui.components.AndroidMenuShape
import fm.bae.app.ui.components.AndroidSheetBody
import fm.bae.app.ui.components.AndroidSheetHeading
import fm.bae.app.ui.components.DialogHead
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.components.androidMenuColor
import fm.bae.app.ui.components.dialogPane
import kotlinx.coroutines.Dispatchers
import uniffi.bae_bridge.BridgeHistoryMember
import uniffi.bae_bridge.BridgeHistoryShown
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryState
import uniffi.bae_bridge.BridgeListCountExtra
import uniffi.bae_bridge_shared.BridgeDropboxLocation
import uniffi.bae_bridge_shared.BridgeFolderLabel
import uniffi.bae_bridge_shared.BridgeStorageLocation
import uniffi.bae_bridge_shared.BridgeSyncCause
import uniffi.bae_bridge_shared.BridgeSyncFix
import uniffi.bae_bridge_shared.BridgeSyncShown
import uniffi.bae_bridge_shared.BridgeSyncStatusWord
import uniffi.bae_bridge_shared.BridgeSyncTone
import java.time.Duration

// What the shots share: the surfaces a screen, a sheet and a dialog are drawn on, and the data
// they are staged with.

/**
 * A sheet's body on the sheet's surface, rising from the foot of [behind], which the scrim dims, as a bottom
 * sheet opens over its page; [top] pins a tall one, as in [SheetOverScrim]. The sheet's own window isn't drawn in a test.
 */
@Composable
internal fun SheetScene(
    heading: AndroidSheetHeading = AndroidSheetHeading(),
    top: Dp? = null,
    behind: @Composable () -> Unit,
    content: @Composable ColumnScope.() -> Unit,
) {
    ScreenScene {
        Box(modifier = Modifier.fillMaxSize()) {
            behind()
            SheetOverScrim(heading, top = top, content = content)
        }
    }
}

/**
 * A sheet at the foot of the space it is in, with the scrim over the rest of that space. With [top], the
 * sheet is pinned to that height from the top of the space, as the design system's `top` pins a tall one.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun SheetOverScrim(
    heading: AndroidSheetHeading = AndroidSheetHeading(),
    top: Dp? = null,
    content: @Composable ColumnScope.() -> Unit,
) {
    WindowOverScreen {
        Box(
            modifier = Modifier.fillMaxSize().windowOverScreen().background(BaeTheme.colors.scrim),
            contentAlignment = Alignment.BottomCenter,
        ) {
            Surface(
                modifier =
                    Modifier
                        .fillMaxWidth()
                        .then(if (top == null) Modifier else Modifier.fillMaxHeight().padding(top = top))
                        // After the padding, so the name sits on the sheet's own box and not on the cell above it.
                        .dialogPane(heading.title),
                shape = BottomSheetDefaults.ExpandedShape,
                color = BottomSheetDefaults.ContainerColor,
            ) {
                SheetWithHandle(heading, content)
            }
        }
    }
}

/** The sheet's body under the drag handle Material's modal sheet draws above it. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun SheetWithHandle(
    heading: AndroidSheetHeading,
    content: @Composable ColumnScope.() -> Unit,
) {
    Column(horizontalAlignment = Alignment.CenterHorizontally) {
        DragHandleBar()
        Column(modifier = Modifier.fillMaxWidth()) { AndroidSheetBody(heading, content) }
    }
}

/**
 * Material's drag handle, drawn as it draws it: a 32 by 4 bar with 22 above and below it. The button TalkBack
 * names "Drag handle" is the bar, as the board's is, and not the 48 dp that the bar and its margins take.
 */
@Composable
private fun DragHandleBar() {
    Box(
        modifier =
            Modifier
                .padding(vertical = 22.dp)
                .semantics {
                    role = Role.Button
                    contentDescription = "Drag handle"
                }.size(width = 32.dp, height = 4.dp)
                .background(MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.4f), MaterialTheme.shapes.extraLarge),
    )
}

/**
 * [content] as wide as it is, as a preview cell that hugs its content draws a component that fills its parent's
 * width on a screen: a row that stretches across a dialog is as wide as its words in the board's preview.
 */
@Composable
internal fun HuggingContent(content: @Composable () -> Unit) {
    Box(modifier = Modifier.width(IntrinsicSize.Max)) { content() }
}

/** [content] inside a screen's side padding, with [top] above it. */
@Composable
internal fun InsideScreenEdges(
    top: Dp = 0.dp,
    content: @Composable () -> Unit,
) {
    Box(modifier = Modifier.padding(start = ThemeSpace.edge, top = top, end = ThemeSpace.edge)) { content() }
}

/** The page inset around an Android component preview that has no named rows. */
@Composable
internal fun InsidePreviewPage(content: @Composable () -> Unit) {
    Box(modifier = Modifier.padding(ThemeSpace.edge)) { content() }
}

/** A screen of its own, on the screen's background, in the look [appearance] gives (the boards' by default). */
@Composable
internal fun ScreenScene(
    appearance: AppearancePreferences = BOARD_APPEARANCE,
    content: @Composable () -> Unit,
) {
    ShotTheme(appearance) {
        Surface(modifier = Modifier.fillMaxSize(), color = MaterialTheme.colorScheme.background) { content() }
    }
}

/**
 * The look of a phone whose person chose nothing: the system's mode, Midnight and Pink, so Appearance
 * reads System. The shots run at night, so the system's mode is dark.
 */
internal val SYSTEM_APPEARANCE =
    AppearancePreferences(mode = AppearanceMode.SYSTEM, accent = AccentChoice.PINK, tone = SurfaceTone.MIDNIGHT)

/**
 * A dialog's [parts] drawn in place, as its window would show them: over [behind], dimmed by the scrim, centred on
 * the phone, with title, message, content and buttons on the dialog's surface, as wide as it says, 16 apart with the buttons 24 below
 * the content, as the design system's dialog sets them. With [keyboardUp], a field has focus: the keyboard's inset
 * holds the bottom of the screen, and the page and the dialog fit in the space above it, as the board's keyboard
 * leaves them.
 */
@Composable
internal fun InPlaceDialogScene(
    behind: @Composable () -> Unit = {},
    keyboardUp: Boolean = false,
    dialog: @Composable () -> DialogParts,
) {
    ScreenScene {
        Box(modifier = Modifier.fillMaxSize().padding(bottom = if (keyboardUp) KEYBOARD_HEIGHT else 0.dp)) {
            behind()
            WindowOverScreen {
                Box(
                    modifier =
                        Modifier
                            .fillMaxSize()
                            .windowOverScreen()
                            .background(BaeTheme.colors.scrim)
                            .padding(horizontal = ThemeSpace.page),
                    contentAlignment = Alignment.Center,
                ) {
                    InPlaceDialog(dialog())
                }
            }
        }
    }
}

/**
 * A dialog's [parts] on the dialog's surface, as wide as it says, 16 apart with the buttons 24 below the content, as the
 * design system's dialog sets them.
 */
@Composable
internal fun InPlaceDialog(parts: DialogParts) {
    DialogSurface(modifier = Modifier.width(parts.width).dialogPane(parts.title)) {
        // Material's dialog sets its content's text in bodyMedium, so unstyled text in [parts] draws as it does there.
        ProvideTextStyle(MaterialTheme.typography.bodyMedium) {
            Column(modifier = Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(ThemeSpace.edge)) {
                if (parts.title != null || parts.message != null) DialogHead(parts.title, parts.message)
                parts.content?.invoke()
                Box(
                    modifier = Modifier.fillMaxWidth().padding(top = ThemeSpace.related),
                    contentAlignment = Alignment.CenterEnd,
                ) {
                    AndroidDialogActions(parts.action, parts.dismiss)
                }
            }
        }
    }
}

/**
 * A component board's dialog: [parts] centred in the board's cell and dimmed by the scrim over the whole cell, as the
 * design system's dialog draws inside the preview cell that holds it.
 */
@Composable
internal fun DialogInCell(parts: DialogParts) {
    WindowOverScreen {
        Box(
            modifier = Modifier.fillMaxSize().windowOverScreen().background(BaeTheme.colors.scrim),
            contentAlignment = Alignment.Center,
        ) {
            InPlaceDialog(parts)
        }
    }
}

/** A screen with a field in focus: the keyboard's inset holds the bottom of the screen, and [content] fits above it. */
@Composable
internal fun KeyboardScene(content: @Composable () -> Unit) {
    ScreenScene { Box(modifier = Modifier.fillMaxSize().padding(bottom = KEYBOARD_HEIGHT)) { content() } }
}

/** What the count of History says about whose plays it shows: [shown], and the library's two other people to choose. */
internal fun historyChoice(shown: BridgeHistoryShown) =
    BridgeListCountExtra.History(
        members =
            listOf(
                BridgeHistoryMember(member = "ana", name = "Ana", chosen = false),
                BridgeHistoryMember(member = "ben", name = "Ben", chosen = shown is BridgeHistoryShown.Member),
            ),
        shown = shown,
    )

/**
 * The height of the board's keyboard (the design system's `AndroidKeyboard`): 10 above four rows of 46-high keys, 10
 * apart, then 10 more to the 28-high gesture bar.
 */
private val KEYBOARD_HEIGHT = 262.dp

/** The surface a dialog's words sit on. */
@Composable
internal fun DialogSurface(
    modifier: Modifier = Modifier,
    content: @Composable () -> Unit,
) {
    Surface(
        modifier = modifier,
        shape = AlertDialogDefaults.shape,
        color = AlertDialogDefaults.containerColor,
        tonalElevation = AlertDialogDefaults.TonalElevation,
    ) {
        Box(modifier = Modifier.padding(ThemeSpace.section)) { content() }
    }
}

/**
 * The extra time a shot of an indeterminate spinner advances, as `enterMillis`. The board draws the arc from 12 to
 * 3 o'clock. On the stopped clock the spinner's arc starts at 12 o'clock only at 3.46 s (the harness's settle plus
 * this), and covers about 50 degrees there: the nearest the real animation comes. The spinner turns in the app.
 */
internal const val SPINNER_ARC_MILLIS = 3_360L

internal const val TWO_HOURS_SECONDS = 7_200L

/** How long ago the Sync boards say it last synced: two hours, or three days once signed out. */
internal val twoHoursAgo: Duration = Duration.ofSeconds(TWO_HOURS_SECONDS)
internal val threeDaysAgo: Duration = Duration.ofDays(3)

internal fun syncShown(
    status: BridgeSyncStatusWord,
    statusKey: String,
    tone: BridgeSyncTone,
    cause: BridgeSyncCause? = null,
    fix: BridgeSyncFix? = null,
    lastSyncedAgo: Duration? = null,
) = BridgeSyncShown(
    status = status,
    statusKey = statusKey,
    shortStatusKey = statusKey,
    tone = tone,
    cause = cause,
    fix = fix,
    lastSynced = lastSyncedAgo?.let { ShotClock.before(it) },
)

internal val sceneDropbox =
    BridgeStorageLocation.Dropbox(
        location = BridgeDropboxLocation.AppFolder,
        accountLabel = "mara.quill@example.com",
        folderLabel = BridgeFolderLabel(name = "Music", webUrl = "https://www.dropbox.com/home/Music"),
    )

internal val sceneLibrary =
    BridgeLibrary(
        id = "home",
        name = "Home music",
        path = "/libraries/home",
        state =
            BridgeLibraryState.Openable(
                BridgeStorageLocation.Dropbox(
                    location = BridgeDropboxLocation.AppFolder,
                    accountLabel = "mara.quill@example.com",
                    folderLabel = null,
                ),
            ),
        isActive = false,
        offersOpen = true,
    )

/**
 * An open menu's [items] on the menu's surface, [end] in from the box's right edge and [top] down from its top, or
 * when it is [above] [top] up from the box's foot: layoutlib draws an open menu's popup blank, so the menu's contents
 * are drawn in a surface like its own, in [AndroidMenu]'s shape and colour. A menu is a window of its own, which TalkBack reads before the page it opens over, so the surface is marked as a window and the
 * element list reads it first.
 */
@Composable
internal fun BoxScope.OpenMenu(
    top: Dp,
    end: Dp = 0.dp,
    above: Boolean = false,
    items: @Composable ColumnScope.() -> Unit,
) {
    WindowOverScreen {
        Surface(
            shape = AndroidMenuShape,
            color = androidMenuColor(),
            tonalElevation = MenuDefaults.TonalElevation,
            shadowElevation = MenuDefaults.ShadowElevation,
            modifier =
                Modifier
                    .align(if (above) Alignment.BottomEnd else Alignment.TopEnd)
                    .windowOverScreen()
                    .padding(end = end)
                    .offset(y = if (above) -top else top),
        ) {
            Column(modifier = Modifier.padding(vertical = ThemeSpace.related).width(IntrinsicSize.Max), content = items)
        }
    }
}

/** A component on the backdrop colour, as the lightbox draws its controls. */
@Composable
internal fun OnTheBackdrop(content: @Composable () -> Unit) = Row(modifier = Modifier.background(BaeTheme.colors.backdrop)) { content() }

/** A queue row on the surface the queue's sheet gives it, as the board draws the row on its own surface. */
@Composable
internal fun OnTheSheet(content: @Composable () -> Unit) =
    Column(modifier = Modifier.background(MaterialTheme.colorScheme.surface)) { content() }

/** [content] with an image store that resolves no image, so each cover draws its placeholder. */
@Composable
internal fun Images(content: @Composable () -> Unit) =
    CompositionLocalProvider(LocalImageStore provides ImageStore.unresolved(), content = content)

/** [content] with the artwork that the boards draw, named by its image ID. */
@Composable
internal fun Covers(content: @Composable () -> Unit) =
    CompositionLocalProvider(
        LocalImageStore provides
            ImageStore(
                fetchLibraryImageBytes = { ref, _ ->
                    boardArtwork(ref.id)
                },
                fetchSourcePictureBytes = { address -> boardArtwork(address.substringAfterLast('/')) },
                dispatcher = Dispatchers.Unconfined,
            ),
        content = content,
    )

/** The artwork the board draws for [title]: its picture when the design system has one, else the gradient for it. */
internal fun boardArtwork(title: String): ByteArray =
    BaeBoardShot::class.java.getResourceAsStream("/$title.jpg")?.use { it.readBytes() } ?: fallbackCover(title)

/**
 * The picture of the set that a scan or a catalog image named [name] of [album] draws, as the design system's gallery
 * draws it: the album's own back, disc or booklet when the set has one, and its cover when it has none.
 */
internal fun boardScan(
    name: String,
    album: String,
): ByteArray {
    val words = name.lowercase()
    val kind =
        when {
            "booklet" in words || "liner" in words -> " booklet"
            "disc" in words || "medium" in words -> " disc"
            listOf("back", "tray", "spine", "inlay").any { it in words } -> " back"
            else -> ""
        }
    val scan = if (BaeBoardShot::class.java.getResource("/$album$kind.jpg") != null) album + kind else album
    return boardArtwork(scan)
}

/**
 * The artwork the board draws for a title it has no picture of: a 135 degree gradient from `hsl(hue 42% 52%)` to
 * `hsl(hue+48 46% 24%)`, the hue a hash of the title, as the design system's Artwork computes it.
 */
private fun fallbackCover(title: String): ByteArray {
    var hue = 0
    for (char in title) hue = (hue * HUE_HASH_FACTOR + char.code) % HUE_DEGREES
    return TestImages.gradientPng(
        size = 256,
        topLeft = hsl(hue.toFloat(), 0.42f, 0.52f),
        bottomRight = hsl(((hue + HUE_STEP) % HUE_DEGREES).toFloat(), 0.46f, 0.24f),
    )
}

/** CSS's `hsl()` as an opaque colour. */
private fun hsl(
    hue: Float,
    saturation: Float,
    lightness: Float,
): Int {
    val chroma = (1 - kotlin.math.abs(2 * lightness - 1)) * saturation

    fun channel(offset: Float): Float {
        val k = (offset + hue / HUE_SECTOR) % HUE_SECTORS
        return lightness - chroma / 2 * maxOf(-1f, minOf(k - 3, minOf(9 - k, 1f)))
    }

    fun byte(value: Float) = (value * BYTE_MAX).toInt().coerceIn(0, BYTE_MAX.toInt())
    return (0xFF shl ALPHA_SHIFT) or (byte(channel(0f)) shl RED_SHIFT) or (byte(channel(8f)) shl GREEN_SHIFT) or byte(channel(4f))
}

private const val HUE_HASH_FACTOR = 31
private const val HUE_DEGREES = 360
private const val HUE_STEP = 48
private const val HUE_SECTOR = 30f
private const val HUE_SECTORS = 12f
private const val BYTE_MAX = 255f
private const val ALPHA_SHIFT = 24
private const val RED_SHIFT = 16
private const val GREEN_SHIFT = 8
