package fm.bae.app.ui

import androidx.compose.runtime.Recomposer

/**
 * How many times the running recomposers have recomposed so far. A motion that
 * the view reads in layout or drawing leaves it as it was, whatever the
 * motion's steps.
 */
internal fun recompositionCount(): Long = Recomposer.runningRecomposers.value.sumOf { it.changeCount }
