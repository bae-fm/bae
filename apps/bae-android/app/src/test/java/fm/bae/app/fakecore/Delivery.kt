package fm.bae.app.fakecore

/**
 * One read of the fake core: the readers that subscribed to it and the value it last delivered. [publish] delivers a
 * value to the readers only when it differs from the last one, as core's live queries do, and a reader that subscribes
 * later gets the last value first.
 */
internal class Delivery<T : Any> {
    private val readers = mutableListOf<(T) -> Unit>()
    private val owed = OweOnChange<T> { value -> readers.forEach { it(value) } }

    fun add(reader: (T) -> Unit) {
        readers += reader
        owed.replayTo(reader)
    }

    /** Move readers onto this delivery, giving them its current value when it differs from their last one. */
    fun takeReadersFrom(other: Delivery<T>) {
        owed.replayTo { current ->
            var changed = true
            other.owed.replayTo { previous -> changed = previous != current }
            if (changed) other.readers.forEach { it(current) }
        }
        readers += other.readers
        other.readers.clear()
    }

    fun publish(value: T) = owed.owe(value)
}
