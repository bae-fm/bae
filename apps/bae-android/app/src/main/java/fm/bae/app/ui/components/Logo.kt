package fm.bae.app.ui.components

import androidx.annotation.DrawableRes
import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.wrapContentSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ColorFilter
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.withTransform
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalResources
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.hideFromAccessibility
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import fm.bae.app.LocalBugReports
import fm.bae.app.R
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.SemanticColors
import fm.bae.app.ui.appearance.androidAnimationsAreOn
import fm.bae.app.ui.work.countsLayout
import kotlin.math.roundToInt
import kotlin.math.sqrt

/**
 * Every proportion is a fraction of the sheep's width, as the design system's
 * Logo component (`design/system/components/Logo`) gives them.
 */
private object Proportion {
    const val SHEEP_HEIGHT = 545f / 584f
    const val WORD_WIDTH = 0.52f
    const val WORD_ASPECT = 1556f / 736f
    const val GAP = 0.06f
    const val GLOW_WIDTH = 2.6f
    const val GLOW_CENTRE = 0.65f
    const val POOL_WIDTH = 1.25f
    const val POOL_HEIGHT = 0.34f
    const val POOL_CENTRE = 0.90f

    /** Where the pool's gradient ends, as a fraction of its width: the ellipse's far corner. */
    val POOL_REACH = 0.5f * sqrt(2f)
    const val GLOW_INNER_STOP = 0.30f
    const val GLOW_MIDDLE_STOP = 0.55f
    const val GLOW_OUTER_STOP = 0.80f
    const val POOL_MIDDLE_STOP = 0.5f
    const val POOL_CLEAR_STOP = 0.72f
}

private val wordEdgeOffset = 1.dp

private fun wholeDp(length: Dp): Dp = length.value.roundToInt().dp

/**
 * The sheep over the word "bae". [size] is the sheep's width; the word and the
 * glow scale with it. With [bob] the sheep and the word each float and tilt
 * while Android's animations are on: each is an animated vector that Android's
 * render thread plays (`logo_sheep_float` and `logo_word_float`, which the
 * build writes with the float's timing). While they are off, the logo draws the
 * still logo's images. With [glow] a soft disc of light sits behind the sheep
 * and a pool of light under it, both still. A screen reader reads the sheep and the word as one image named "bae",
 * as the board names them.
 */
@Composable
fun Logo(
    size: Dp,
    bob: Boolean,
    glow: Boolean,
    modifier: Modifier = Modifier,
) {
    val colors = BaeTheme.colors
    val sheepHeight = size * Proportion.SHEEP_HEIGHT
    // The word's box and the gap are whole dp, as the board draws them.
    val wordWidth = wholeDp(size * Proportion.WORD_WIDTH)
    val wordHeight = wholeDp(wordWidth / Proportion.WORD_ASPECT)
    val wordColour = if (glow) colors.logoWord else MaterialTheme.colorScheme.onSurface
    val floats = bob && androidAnimationsAreOn()
    val label = stringResource(R.string.logo_label)
    Box(modifier = modifier.countsLayout("Logo")) {
        Column(
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(wholeDp(size * Proportion.GAP)),
        ) {
            // The sheep's slot is the glow's anchor, so the glow stays still while the sheep floats over it.
            Box(
                modifier =
                    Modifier.size(size, sheepHeight).drawBehind {
                        if (glow) {
                            drawGlow(colors)
                        }
                    },
            ) {
                if (floats) {
                    FloatingPiece(
                        R.drawable.logo_sheep,
                        R.drawable.logo_sheep_float,
                        size,
                        sheepHeight,
                        listOf(LoopingVectorView.Layer()),
                    )
                } else {
                    Image(
                        painter = painterResource(R.drawable.logo_sheep),
                        contentDescription = null,
                        modifier = Modifier.size(size, sheepHeight),
                    )
                }
            }
            if (floats) {
                FloatingWord(wordWidth, wordHeight, glow, wordColour)
            } else {
                StillWord(wordWidth, wordHeight, glow, wordColour)
            }
        }
        // The logo's one node for a screen reader, as the board names it, the size of the sheep and the word together:
        // the drawings under it have no description.
        Box(
            modifier =
                Modifier.matchParentSize().semantics {
                    contentDescription = label
                    role = Role.Image
                },
        )
    }
}

/** The word, floating: with [glow] over a copy in the edge's colour, 1dp right and down, that floats with it. */
@Composable
private fun FloatingWord(
    wordWidth: Dp,
    wordHeight: Dp,
    glow: Boolean,
    wordColour: Color,
) {
    val colors = BaeTheme.colors
    val edge = with(LocalDensity.current) { wordEdgeOffset.toPx() }
    FloatingPiece(
        R.drawable.logo_word,
        R.drawable.logo_word_float,
        wordWidth,
        wordHeight,
        // With the glow, the word is cream with a thin edge; without it, the word takes the text colour
        // around it.
        listOfNotNull(
            if (glow) {
                LoopingVectorView.Layer(tint = colors.logoWordEdge.toArgb(), dx = edge, dy = edge)
            } else {
                null
            },
            LoopingVectorView.Layer(tint = wordColour.toArgb()),
        ),
        modifier = Modifier.countsLayout("FloatingWord"),
    )
}

/**
 * A piece of the logo that floats: [loop], drawn over a slot [width] by [height] as [plain] would be, with the room
 * its drawing has around the piece reaching past the slot on every side, where the piece floats. A screen reader reads
 * none of it.
 */
@Composable
private fun FloatingPiece(
    @DrawableRes plain: Int,
    @DrawableRes loop: Int,
    width: Dp,
    height: Dp,
    layers: List<LoopingVectorView.Layer>,
    modifier: Modifier = Modifier,
) {
    val resources = LocalResources.current
    val bugs = LocalBugReports.current
    val room =
        remember(resources, plain, loop) {
            val floating = resources.getDrawable(loop, null).intrinsicWidth
            floating.toFloat() / resources.getDrawable(plain, null).intrinsicWidth
        }
    Box(modifier = modifier.size(width, height).countsLayout("FloatingPiece")) {
        // The drawing's view is no stop for a screen reader: Compose reads a node over a view after the screen's
        // other nodes.
        Box(modifier = Modifier.matchParentSize().wrapContentSize(unbounded = true)) {
            AndroidView(
                modifier = Modifier.requiredSize(width * room, height * room).semantics { hideFromAccessibility() },
                factory = { LoopingVectorView(it, loop, bugs) },
                update = { piece -> piece.setLayers(layers) },
            )
        }
    }
}

/** The word, still: with [glow] over a copy in the edge's colour, 1dp right and down. */
@Composable
private fun StillWord(
    wordWidth: Dp,
    wordHeight: Dp,
    glow: Boolean,
    wordColour: Color,
) {
    val colors = BaeTheme.colors
    Box(modifier = Modifier.size(wordWidth, wordHeight).countsLayout("StillWord")) {
        // With the glow, the word is cream with a thin edge; without it, the word takes the text colour around it.
        if (glow) {
            Image(
                painter = painterResource(R.drawable.logo_word),
                contentDescription = null,
                colorFilter = ColorFilter.tint(colors.logoWordEdge),
                modifier = Modifier.size(wordWidth, wordHeight).offset(wordEdgeOffset, wordEdgeOffset),
            )
        }
        Image(
            painter = painterResource(R.drawable.logo_word),
            contentDescription = null,
            colorFilter = ColorFilter.tint(wordColour),
            modifier = Modifier.size(wordWidth, wordHeight),
        )
    }
}

/** The disc of light centred 65% down the sheep and the pool under it; neither takes layout. */
private fun DrawScope.drawGlow(colors: SemanticColors) {
    val discRadius = size.width * Proportion.GLOW_WIDTH / 2
    val disc = Offset(size.width / 2, size.height * Proportion.GLOW_CENTRE)
    drawCircle(
        brush =
            Brush.radialGradient(
                0f to colors.logoGlowCentre,
                Proportion.GLOW_INNER_STOP to colors.logoGlowInner,
                Proportion.GLOW_MIDDLE_STOP to colors.logoGlowMiddle,
                Proportion.GLOW_OUTER_STOP to colors.logoGlowOuter,
                1f to colors.logoGlowOuter.copy(alpha = 0f),
                center = disc,
                radius = discRadius,
            ),
        radius = discRadius,
        center = disc,
    )
    val poolWidth = size.width * Proportion.POOL_WIDTH
    val poolHeight = size.height * Proportion.POOL_HEIGHT
    // A circle of the pool's width squeezed to its height, so its gradient squeezes with it.
    withTransform({
        translate(size.width / 2, size.height * Proportion.POOL_CENTRE)
        scale(1f, poolHeight / poolWidth, pivot = Offset.Zero)
    }) {
        drawCircle(
            brush =
                Brush.radialGradient(
                    0f to colors.logoPoolCentre,
                    Proportion.POOL_MIDDLE_STOP to colors.logoPoolMiddle,
                    Proportion.POOL_CLEAR_STOP to colors.logoPoolMiddle.copy(alpha = 0f),
                    center = Offset.Zero,
                    radius = poolWidth * Proportion.POOL_REACH,
                ),
            radius = poolWidth / 2,
            center = Offset.Zero,
        )
    }
}
