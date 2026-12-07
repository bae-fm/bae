package fm.bae.app.ui.work

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** The counter keys a composable's runs by its function's own name, from the composition tracer's text. */
class WorkCounterNameTest {
    @Test
    fun theCounterKeysOurFunctionsByName() {
        assertEquals("AlbumRow", WorkCounter.functionName("fm.bae.app.ui.library.AlbumRow (AlbumRow.kt:40)"))
        assertNull(WorkCounter.functionName("fm.bae.app.ui.BaeTheme.<anonymous> (BaeTheme.kt:98)"))
        assertNull(WorkCounter.functionName("androidx.compose.material3.MaterialTheme (MaterialTheme.kt:59)"))
    }
}
