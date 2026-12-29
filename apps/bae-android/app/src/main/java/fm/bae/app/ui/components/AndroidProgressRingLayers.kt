package fm.bae.app.ui.components

import android.content.Context
import androidx.compose.animation.core.withInfiniteAnimationFrameMillis
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.SemanticsPropertyKey
import androidx.compose.ui.semantics.semantics
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.repeatOnLifecycle
import fm.bae.app.ui.appearance.ThemeIcon
import fm.bae.app.ui.appearance.observeAndroidAnimatorScale
import fm.bae.app.ui.work.countsLayout
import fm.bae.app.ui.work.countsOnSizeChanged
import fm.bae.fastvalues.FastValueArrival
import fm.bae.fastvalues.LatestSource
import fm.bae.fastvalues.PixelGlide
import fm.bae.fastvalues.ValueFollowing
import kotlinx.coroutines.channels.awaitClose
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.callbackFlow
import kotlinx.coroutines.flow.collectLatest
import kotlin.math.PI
import kotlin.math.floor

/** The box of the ring's measures, which scale with the ring. */
private const val BOX = 16f

/** The radius down the middle of the stroke, in the box. */
private const val RADIUS = 6.25f

/** The stroke's width, in the box. */
private const val STROKE = 1.75f

/** Degrees in a whole circle, in half of one and in a quarter, and where the top and the bottom are on a canvas. */
private const val WHOLE = 360f
private const val HALF = 180f
private const val QUARTER = 90f
private const val TOP = -90f
private const val BOTTOM = 90f

/** How long the arc takes to turn once, at an animator scale of one. */
private const val TURN_MILLIS = 800f

/** With the system's animations off, the arc turns a step this often, a whole turn in [STEPS] steps. */
private const val STEP_MILLIS = 300L
private const val STEPS = 8

/** What a progress ring shows. */
sealed interface RingShare {
    /**
     * The share that [source], core's stream, hands the ring, which the ring glides to. While the stream holds none,
     * as before it names the key or after a failed read, the arc turns when [turnsWithoutShare], and the ring is
     * empty otherwise.
     */
    data class Followed(
        val source: LatestSource<Double>,
        val turnsWithoutShare: Boolean,
    ) : RingShare

    /** The share the ring's composable gives it, which shows at once. */
    data class Fixed(
        val share: Double,
    ) : RingShare

    /** No share: the arc turns. */
    data object Turning : RingShare
}

/**
 * What one ring shows, which its layers read as they move: a stream hands it each share, and no composable reads any
 * of it in composition. A stream's new share glides the stroke's end, which moves the layers only when the end reaches
 * a new pixel.
 */
class RingState {
    private val following = ValueFollowing<Double> { share, arrival -> draw(share, arrival) }

    /** The stroke's end, in pixels along the circle from the top, which a pushed share glides. */
    private val end = PixelGlide(::placeEnd)

    /** The circle's length in pixels, once the ring has a size. */
    private var circumference = 0f
    private var turnsWithoutShare = false

    /** The share the stroke shows; null while the ring is empty or turns. */
    var share: Double? = null
        private set

    /** Whether the arc is out in place of the stroke. */
    var isTurning by mutableStateOf(false)
        private set

    /** How far around the circle the stroke ends, in degrees from the top. */
    var sweep by mutableFloatStateOf(0f)
        private set

    /** How far the turning arc has turned, in degrees. */
    var turn by mutableFloatStateOf(0f)
        internal set

    /** Shows [content], following its stream when it has one. */
    internal fun show(content: RingShare) {
        when (content) {
            is RingShare.Followed -> {
                val changed = turnsWithoutShare != content.turnsWithoutShare
                turnsWithoutShare = content.turnsWithoutShare
                if (following.follows(content.source)) {
                    if (changed) draw(share, FastValueArrival.CURRENT)
                } else {
                    following.follow(content.source)
                }
            }

            is RingShare.Fixed -> {
                following.stop()
                turnsWithoutShare = false
                draw(content.share, FastValueArrival.CURRENT)
            }

            RingShare.Turning -> {
                following.stop()
                turnsWithoutShare = true
                draw(null, FastValueArrival.CURRENT)
            }
        }
    }

    /** Shows a step's [share], which the ring glides to as [arrival] says; null turns the arc. */
    internal fun showStep(
        share: Double?,
        arrival: FastValueArrival,
    ) {
        turnsWithoutShare = true
        draw(share, arrival)
    }

    /** The ring is [diameter] pixels across. */
    internal fun sized(diameter: Float) {
        circumference = (2 * PI * RADIUS / BOX * diameter).toFloat()
        end.moveTo(length(share), FastValueArrival.CURRENT)
    }

    /** Stops following the stream and ends the glide: the ring has left the screen. */
    internal fun stop() {
        following.stop()
        end.stop()
    }

    private fun draw(
        next: Double?,
        arrival: FastValueArrival,
    ) {
        val drawn = share
        share = next?.coerceIn(0.0, 1.0)
        isTurning = next == null && turnsWithoutShare
        end.moveTo(length(share), arrival.glide(drawn, share ?: 0.0))
    }

    private fun placeEnd(end: Float) {
        sweep = if (circumference > 0f) end / circumference * WHOLE else 0f
    }

    /** How far along the circle a stroke of [share] ends, in pixels. */
    private fun length(share: Double?): Float = circumference * (share ?: 0.0).toFloat()
}

/** What the ring that a node draws shows. A screen reader reads none of it. */
val RingStateKey = SemanticsPropertyKey<RingState>("RingState")

/**
 * The layers of a progress ring that shows [state]: a hairline track and, over it, an accent stroke with round ends
 * that fills clockwise from the top as far as a share, or an arc of a quarter that turns. The stroke is two half rings
 * and a dot at each end. Each part is drawn once into a layer of its own, and a new share or the turn rotates or hides
 * the layers, a half ring into the half of the box that clips it, so nothing is composed, laid out or drawn again. No
 * part is an Android View: Compose places an `AndroidView` again in each frame that moves it, so a ring on a sliding
 * page or a scrolling row would lay the window out in each frame. With the system's animations off the arc advances in
 * eight steps over 2.4 seconds. It is decoration to a screen reader: what surrounds it names what it stands for.
 */
@Composable
internal fun ProgressRingLayers(
    state: RingState,
    accent: Color,
    hairline: Color,
    modifier: Modifier = Modifier,
) {
    val context = LocalContext.current
    val lifecycle = LocalLifecycleOwner.current.lifecycle
    DisposableEffect(state) { onDispose { state.stop() } }
    // A stopped activity pauses Compose's frame clock and no `delay`, so the turn runs only while it is started.
    LaunchedEffect(state, lifecycle) {
        lifecycle.repeatOnLifecycle(Lifecycle.State.STARTED) { state.turnWhileAsked(context) }
    }
    Box(
        modifier =
            modifier
                .size(ThemeIcon.small)
                .semantics { this[RingStateKey] = state }
                .countsOnSizeChanged("ProgressRingLayers") { state.sized(minOf(it.width, it.height).toFloat()) }
                .countsLayout("ProgressRingLayers"),
    ) {
        // A round end draws a dot for a stroke of no length, and a half ring's edge shows where its clip cuts it.
        val drawn = { !state.isTurning && state.sweep > 0f }
        Spacer(Modifier.matchParentSize().drawBehind { track(hairline) })
        // The stroke's first half turns into the right half from the left one, then its second half into the left one.
        Box(Modifier.matchParentSize().rightHalfOnly()) {
            Spacer(
                Modifier
                    .matchParentSize()
                    .ringPart(angle = { state.sweep.coerceAtMost(HALF) }, shows = drawn) { arc(accent, BOTTOM, HALF) },
            )
        }
        Box(Modifier.matchParentSize().leftHalfOnly()) {
            Spacer(
                Modifier
                    .matchParentSize()
                    .ringPart(
                        angle = { (state.sweep - HALF).coerceAtLeast(0f) },
                        shows = { drawn() && state.sweep > HALF },
                    ) { arc(accent, TOP, HALF) },
            )
        }
        Spacer(Modifier.matchParentSize().ringPart(shows = drawn) { topDot(accent) })
        Spacer(Modifier.matchParentSize().ringPart(angle = { state.sweep }, shows = drawn) { topDot(accent) })
        Spacer(
            Modifier
                .matchParentSize()
                .ringPart(angle = { state.turn }, shows = { state.isTurning }) {
                    arc(accent, TOP, QUARTER, StrokeCap.Round)
                },
        )
    }
}

/** One part of the ring in a layer of its own, which [angle] turns and [shows] shows without drawing it again. */
private fun Modifier.ringPart(
    angle: () -> Float = { 0f },
    shows: () -> Boolean,
    draw: DrawScope.() -> Unit,
): Modifier =
    graphicsLayer {
        rotationZ = angle()
        alpha = if (shows()) 1f else 0f
    }.drawBehind(draw)

/** Clips what a node draws to the left half of its box. */
private fun Modifier.leftHalfOnly(): Modifier =
    drawWithContent { clipRect(right = floor(size.width / 2)) { this@drawWithContent.drawContent() } }

/** Clips what a node draws to the right half of its box. */
private fun Modifier.rightHalfOnly(): Modifier =
    drawWithContent { clipRect(left = floor(size.width / 2)) { this@drawWithContent.drawContent() } }

/** Pixels to a unit of the box. */
private fun DrawScope.unit(): Float = size.minDimension / BOX

private fun DrawScope.track(color: Color) = drawCircle(color, radius = RADIUS * unit(), style = Stroke(STROKE * unit()))

/** The stroke's arc from [start] over [sweep] degrees, with its ends as [cap] draws them. */
private fun DrawScope.arc(
    color: Color,
    start: Float,
    sweep: Float,
    cap: StrokeCap = StrokeCap.Butt,
) {
    val radius = RADIUS * unit()
    drawArc(
        color = color,
        startAngle = start,
        sweepAngle = sweep,
        useCenter = false,
        topLeft = center - Offset(radius, radius),
        size = Size(radius * 2, radius * 2),
        style = Stroke(STROKE * unit(), cap = cap),
    )
}

/** The round end of a stroke, at the top. */
private fun DrawScope.topDot(color: Color) =
    drawCircle(color, radius = STROKE * unit() / 2f, center = center - Offset(0f, RADIUS * unit()))

/**
 * Turns the arc while it is out, at the speed the system's animator scale sets, and in steps while the scale is zero.
 * A turn takes a frame callback on each frame, which moves one layer. An `AnimatedVectorDrawable`, which the render
 * thread plays with none, plays only in a View.
 */
private suspend fun RingState.turnWhileAsked(context: Context) {
    snapshotFlow { isTurning }.collectLatest { turning ->
        turn = 0f
        if (!turning) return@collectLatest
        animatorScales(context).collectLatest { scale ->
            turn = 0f
            if (scale > 0f) {
                val start = withInfiniteAnimationFrameMillis { it }
                while (true) {
                    withInfiniteAnimationFrameMillis { turn = (it - start) / (TURN_MILLIS * scale) % 1f * WHOLE }
                }
            } else {
                while (true) {
                    delay(STEP_MILLIS)
                    turn = (turn + WHOLE / STEPS) % WHOLE
                }
            }
        }
    }
}

/** The system's animator scale, now and as it changes. */
private fun animatorScales(context: Context): Flow<Float> =
    callbackFlow {
        val stop = observeAndroidAnimatorScale(context) { trySend(it) }
        awaitClose { stop() }
    }
