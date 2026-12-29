package fm.bae.fastvalues

/**
 * One key of a fast stream, which a composable hands to the View that draws
 * it. Only ValueFollowing reads its values; a composable may ask whether it holds one.
 */
@ConsistentCopyVisibility
data class LatestSource<V : Any> internal constructor(
    internal val stream: LatestStream<V>,
    internal val key: String,
) {
    internal val latest: V? get() = stream.latest(key)

    /** Whether the key holds a value now, for a composable that shows something else while it holds none. */
    val holdsValue: Boolean get() = latest != null
}
