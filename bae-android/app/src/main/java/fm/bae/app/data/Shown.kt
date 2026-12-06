package fm.bae.app.data

/** A value a live read returned, with the key the read asked for. */
internal data class Shown<Key, Value>(
    val key: Key,
    val value: Value,
)

/** The value when the read returned it for [key]; null when it returned it for another key, or returned nothing yet. */
internal fun <Key, Value> Shown<Key, Value>?.at(key: Key): Value? = this?.takeIf { it.key == key }?.value
