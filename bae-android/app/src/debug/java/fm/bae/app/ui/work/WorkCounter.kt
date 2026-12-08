package fm.bae.app.ui.work

import androidx.compose.runtime.Composer
import androidx.compose.runtime.CompositionTracer
import androidx.compose.runtime.InternalComposeTracingApi
import java.util.Collections
import java.util.IdentityHashMap

/**
 * The work that the app's composables and View classes did while a test counted it, keyed by each one's name.
 *
 * A test starts one with [start] and stops it with [stop]; while it runs, it counts:
 * - each run of one of our composable functions (a function under `fm.bae.`) that Compose did not skip, which
 *   Compose's composition tracer reports;
 * - each measure, placement and intrinsic question of a composable's root node, which [countsLayout] reports;
 * - each `onMeasure` and `onLayout` of one of our View classes, which [countsViewMeasure] and [countsViewLayout] report;
 * - each run of an action our code passes to `onSizeChanged` or `onGloballyPositioned`;
 * - the layout frames: the frames of Compose's clock, read through [frameTime], in which a counted node or View
 *   measured or placed;
 * - the instances of each composable and View class: the distinct root nodes and Views that measured, placed or
 *   answered an intrinsic question under its name.
 *
 * Only debug builds have the counter. A release build's [countsLayout] and the other counting calls do nothing.
 */
class WorkCounter private constructor(
    private val frameTime: () -> Long,
) {
    private val compositions = HashMap<String, Int>()
    private val measures = HashMap<String, Int>()
    private val placements = HashMap<String, Int>()
    private val intrinsics = HashMap<String, Int>()
    private val positionCallbacks = HashMap<String, Int>()
    private val frames = HashSet<Long>()
    private val nodes = HashMap<String, MutableSet<Any>>()

    /** The runs of the composable function [name] that Compose did not skip. */
    @Synchronized
    fun compositions(name: String): Int = compositions[name] ?: 0

    /** Every composable function that ran, with its runs. */
    @Synchronized
    fun compositions(): Map<String, Int> = compositions.toMap()

    /** The measures of [name]'s root node, or of the View class [name]. */
    @Synchronized
    fun measures(name: String): Int = measures[name] ?: 0

    /** The placements of [name]'s root node, or the layouts of the View class [name]. */
    @Synchronized
    fun placements(name: String): Int = placements[name] ?: 0

    /** The intrinsic size questions Compose asked [name]'s root node. */
    @Synchronized
    fun intrinsics(name: String): Int = intrinsics[name] ?: 0

    /**
     * The instances of the composable or View class [name] that did layout work: its distinct root nodes, or Views,
     * that measured, placed or answered an intrinsic question. A composable with no root node of its own has none, and
     * a node that a lazy layout reuses for another item counts once.
     */
    @Synchronized
    fun instances(name: String): Int = nodes[name]?.size ?: 0

    /** Every composable and View class that did layout work. */
    @Synchronized
    fun laidOut(): Set<String> = nodes.keys.toSet()

    /** The runs of the position callbacks counted under [name]. */
    @Synchronized
    fun positionCallbacks(name: String): Int = positionCallbacks[name] ?: 0

    /** The frames of Compose's clock in which a counted node or View measured or placed. */
    @Synchronized
    fun layoutFrames(): Int = frames.size

    @Synchronized
    internal fun composed(name: String) {
        compositions.merge(name, 1, Int::plus)
    }

    @Synchronized
    internal fun measured(
        name: String,
        node: Any,
    ) {
        measures.merge(name, 1, Int::plus)
        frames += frameTime()
        worked(name, node)
    }

    @Synchronized
    internal fun placed(
        name: String,
        node: Any,
    ) {
        placements.merge(name, 1, Int::plus)
        frames += frameTime()
        worked(name, node)
    }

    @Synchronized
    internal fun askedIntrinsic(
        name: String,
        node: Any,
    ) {
        intrinsics.merge(name, 1, Int::plus)
        worked(name, node)
    }

    private fun worked(
        name: String,
        node: Any,
    ) {
        nodes.getOrPut(name) { Collections.newSetFromMap(IdentityHashMap()) } += node
    }

    @Synchronized
    internal fun calledBack(name: String) {
        positionCallbacks.merge(name, 1, Int::plus)
    }

    /** Reports each composable of ours that runs to the counter that runs. */
    @OptIn(InternalComposeTracingApi::class)
    private object Tracer : CompositionTracer {
        override fun isTraceInProgress(): Boolean = running != null

        override fun traceEventStart(
            key: Int,
            dirty1: Int,
            dirty2: Int,
            info: String,
        ) {
            val counter = running ?: return
            functionName(info)?.let(counter::composed)
        }

        override fun traceEventEnd() = Unit
    }

    companion object {
        /** The counter that counts now, if a test started one. */
        @Volatile
        internal var running: WorkCounter? = null
            private set

        /**
         * Starts a counter, which counts until [stop]. [frameTime] gives the current frame time of Compose's clock,
         * such as the compose rule's `mainClock.currentTime`.
         */
        @OptIn(InternalComposeTracingApi::class)
        fun start(frameTime: () -> Long): WorkCounter {
            check(running == null) { "a work counter already counts" }
            val counter = WorkCounter(frameTime)
            running = counter
            Composer.setTracer(Tracer)
            return counter
        }

        /** Stops the counter that runs. */
        @OptIn(InternalComposeTracingApi::class)
        fun stop() {
            Composer.setTracer(null)
            running = null
        }

        /**
         * The name the counter keys a composable's runs by, from the tracer's `info`: the function's own name, such
         * as `AlbumRow` for `fm.bae.app.ui.library.AlbumRow (AlbumRow.kt:40)`. A function outside `fm.bae.`, and a
         * composable lambda, has none.
         */
        internal fun functionName(info: String): String? {
            val qualified = info.substringBefore(" (")
            if (!qualified.startsWith("fm.bae.")) return null
            val name = qualified.substringAfterLast('.')
            return name.takeUnless { it.contains('<') || it.contains('$') || it.startsWith("lambda") }
        }
    }
}
