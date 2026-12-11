package fm.bae.app.ui.work

import android.view.View
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.unit.IntSize

// A release build counts no work: each counting call of the debug build's source set gives what it wraps unchanged,
// or does nothing.

@Suppress("UnusedParameter")
fun Modifier.countsLayout(name: String): Modifier = this

@Suppress("UnusedParameter")
fun Modifier.countsOnSizeChanged(
    name: String,
    action: (IntSize) -> Unit,
): Modifier = onSizeChanged(action)

@Suppress("UnusedParameter")
fun Modifier.countsOnGloballyPositioned(
    name: String,
    action: (LayoutCoordinates) -> Unit,
): Modifier = onGloballyPositioned(action)

@Suppress("UnusedParameter")
fun countsViewMeasure(view: View) = Unit

@Suppress("UnusedParameter")
fun countsViewLayout(view: View) = Unit
