package fm.bae.fastvalues

/** How a value of a fast stream reached the View that draws it. */
enum class FastValueArrival {
    /** What the key held when the View started to follow it, or a fixed value of a shot: the View shows it at once. */
    CURRENT,

    /** A new value the stream pushed: a bar glides to it over the time until the next one is due. */
    PUSHED,
    ;

    /**
     * How a bar that shows the share [shown] of its whole, or nothing, moves to [share]: a pushed share glides there
     * from a shown share above zero. A bar that starts to show or empties shows at once, and so does a full one, so
     * the View reaches done the moment core says done.
     */
    fun glide(
        shown: Double?,
        share: Double,
    ): FastValueArrival = if ((shown ?: 0.0) > 0.0 && share > 0.0 && share < 1.0) this else CURRENT
}

/**
 * A View's following of one key of a fast stream: the stream hands it each
 * new value of the key on the main thread, at most four times a second, and
 * nothing runs between values. Starting to follow a key shows what it holds
 * at once.
 */
class ValueFollowing<V : Any>(
    private val show: (V?, FastValueArrival) -> Unit,
) {
    private var source: LatestSource<V>? = null
    private val pushed: (V?) -> Unit = { show(it, FastValueArrival.PUSHED) }

    /** Whether [source] names the key already followed. */
    fun follows(source: LatestSource<V>): Boolean = source == this.source

    /** Follow [source] from now on, showing what it holds at once; the source already followed changes nothing. */
    fun follow(source: LatestSource<V>) {
        if (source == this.source) return
        stop()
        this.source = source
        source.stream.routes.add(source.key, pushed)
        show(source.latest, FastValueArrival.CURRENT)
    }

    fun stop() {
        source?.let { it.stream.routes.remove(it.key, pushed) }
        source = null
    }
}
