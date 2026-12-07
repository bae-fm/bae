package fm.bae.fastvalues

/**
 * One key of a fast stream, which a composable hands to the View that draws
 * it. Only ValueFollowing reads its values.
 */
@ConsistentCopyVisibility
data class LatestSource<V : Any> internal constructor(
    internal val stream: LatestStream<V>,
    internal val key: String,
) {
    internal val latest: V? get() = stream.latest(key)
}
