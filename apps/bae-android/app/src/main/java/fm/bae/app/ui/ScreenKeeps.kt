package fm.bae.app.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.currentCompositeKeyHash
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue

/** The last answer a read gave, which the next read of the same thing shows until it answers; null before one. */
class Kept<Value> {
    var value by mutableStateOf<Value?>(null)
}

/**
 * What one entry of the library's back stack keeps while other screens cover it, when its screen is not composed: the
 * objects that hold its reads' last answers. A popped entry drops them with itself.
 */
class ScreenKeeps {
    private val kept = mutableMapOf<List<Any?>, Any>()

    @Suppress("UNCHECKED_CAST")
    fun <Value : Any> keep(
        key: List<Any?>,
        make: () -> Value,
    ): Value = kept.getOrPut(key, make) as Value
}

/** The keeps of the back stack entry that shows; null outside the back stack, where nothing covers a screen. */
val LocalScreenKeeps = compositionLocalOf<ScreenKeeps?> { null }

/**
 * What [make] made at this place for these [keys], the same object again after a screen that covered this one leaves.
 * [keys] say what the object is for, as the keys of a `remember` do.
 */
@Composable
fun <Value : Any> rememberKept(
    vararg keys: Any?,
    make: () -> Value,
): Value {
    val keeps = LocalScreenKeeps.current
    val place = currentCompositeKeyHash
    return remember(keeps, *keys) { keeps?.keep(listOf<Any?>(place) + keys, make) ?: make() }
}
