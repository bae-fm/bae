package fm.bae.app.fakecore

/**
 * One read of the fake core: the readers that subscribed to it and the value it last delivered. [publish] delivers a
 * value to the readers only when it differs from the last one, as core's live queries do, and a reader that subscribes
 * later gets the last value first.
 */
internal class Delivery<T : Any> {
    private val readers = mutableListOf<(T) -> Unit>()
    private var last: T? = null

    fun add(reader: (T) -> Unit) {
        readers += reader
        last?.let(reader)
    }

    fun publish(value: T) {
        if (value == last) return
        last = value
        readers.forEach { it(value) }
    }
}
