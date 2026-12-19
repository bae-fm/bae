package fm.bae.app.fakecore

import java.lang.reflect.Modifier

/**
 * A read the app opened: the call that opened it, by name and arguments, and the subscription the fake answered it with.
 */
internal class OpenedRead(
    val name: String,
    val arguments: List<Any?>,
    private val channels: List<PullChannel<*>>,
) {
    /** Whether the app has yet to cancel the read. */
    val isOpen: Boolean get() = channels.none { it.cancelled }

    /** What two reads of the same thing share. */
    val request: Pair<String, List<Any?>> get() = name to arguments

    override fun toString() = "$name(${arguments.joinToString()})"
}

/**
 * An object that pulls the values of one read: a fake subscription that keeps no [PullChannel] itself delegates to one.
 * A subscription's other fields lead to state that other reads share.
 */
internal interface HoldsPulls

/** Every read the app has opened on the fake core, each recorded from the call that opened it. */
internal class OpenReads {
    private val reads = mutableListOf<OpenedRead>()

    @Synchronized
    fun opened(
        name: String,
        arguments: List<Any?>,
        subscription: Any,
    ) {
        val channels = channelsOf(subscription)
        check(channels.isNotEmpty()) { "the fake's $name answers with a read whose cancel nothing can see" }
        // Kotlin suffixes the name of a call that takes an unsigned number.
        reads += OpenedRead(name.substringBefore('-'), arguments, channels)
    }

    /** The reads the app has not cancelled. */
    @Synchronized
    fun open(): List<OpenedRead> = reads.filter { it.isOpen }

    /** The pull channels in [holder]'s fields, and in the fields of each [HoldsPulls] among them. */
    private fun channelsOf(holder: Any): List<PullChannel<*>> =
        generateSequence<Class<*>>(holder.javaClass) { it.superclass }
            .takeWhile { it.name.startsWith(FAKE_PACKAGE) }
            .flatMap { it.declaredFields.asSequence() }
            .filterNot { Modifier.isStatic(it.modifiers) }
            .flatMap { field ->
                field.isAccessible = true
                when (val value = field.get(holder)) {
                    is PullChannel<*> -> listOf(value)
                    is HoldsPulls -> channelsOf(value)
                    else -> emptyList()
                }
            }.toList()

    private companion object {
        const val FAKE_PACKAGE = "fm.bae.app.fakecore."
    }
}
