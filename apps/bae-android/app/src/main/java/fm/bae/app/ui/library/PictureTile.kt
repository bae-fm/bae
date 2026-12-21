package fm.bae.app.ui.library

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.data.ImageContent
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.LocalAppearanceStore
import fm.bae.app.ui.appearance.ThemeRadius
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.appearance.colors
import fm.bae.app.ui.components.ImageSlot
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_shared.BridgeImageRef

/** The width of the accent ring around a selected picture. */
private val RING = 3.dp

/**
 * One picture of a person: a square or [round] tile of [picture] [size] across, with the chip of the main picture
 * when it is [main], and the accent ring when it is [selected].
 */
@Composable
fun PictureTile(
    picture: BridgeImageRef?,
    size: Dp,
    modifier: Modifier = Modifier,
    round: Boolean = false,
    main: Boolean = false,
    selected: Boolean = false,
) {
    PictureTile(
        content = picture?.let { ImageContent.LibraryImage(it) },
        size = size,
        modifier = modifier,
        round = round,
        badge = PictureBadge.MAIN.takeIf { main },
        selected = selected,
    )
}

/**
 * One picture of a person from any [content], a square or [round] tile [size] across, with a [badge] over its
 * bottom-left corner when it has one, and the accent ring when it is [selected].
 */
@Composable
fun PictureTile(
    content: ImageContent?,
    size: Dp,
    modifier: Modifier = Modifier,
    badge: PictureBadge? = null,
    round: Boolean = false,
    selected: Boolean = false,
) {
    val radius = if (round) size / 2 else ThemeRadius.artwork
    val accent = MaterialTheme.colorScheme.primary
    Box(
        modifier =
            modifier
                .size(size)
                .drawBehind {
                    if (selected) {
                        val width = RING.toPx()
                        val reach = width / 2
                        drawRoundRect(
                            color = accent,
                            topLeft = Offset(-reach, -reach),
                            size = Size(this.size.width + width, this.size.height + width),
                            cornerRadius = CornerRadius(radius.toPx() + reach),
                            style = Stroke(width),
                        )
                    }
                }.countsLayout("PictureTile"),
    ) {
        ImageSlot(
            content = content,
            cornerRadius = radius,
            iconPadding = size / 4,
            modifier = Modifier.matchParentSize(),
        )
        badge?.let { PictureTileBadge(it, Modifier.align(Alignment.BottomStart).padding(ThemeSpace.compact)) }
    }
}

enum class PictureBadge { MAIN, KEPT }

@Composable
private fun PictureTileBadge(
    badge: PictureBadge,
    modifier: Modifier,
) {
    val accent =
        if (badge == PictureBadge.MAIN) {
            val preferences by LocalAppearanceStore.current.preferences.collectAsState()
            preferences.accent.colors
        } else {
            null
        }
    Text(
        text =
            stringResource(
                when (badge) {
                    PictureBadge.MAIN -> R.string.person_edit_main
                    PictureBadge.KEPT -> R.string.person_pictures_kept
                },
            ),
        style = ThemeText.chip.style,
        color = accent?.onFill ?: BaeTheme.colors.onFill,
        modifier =
            modifier
                .background(accent?.fill ?: BaeTheme.colors.scrim, RoundedCornerShape(ThemeRadius.chip))
                .padding(horizontal = ThemeSpace.compact, vertical = ThemeSpace.line)
                .countsLayout("PictureTileBadge"),
    )
}
