package fm.bae.app.ui.components

import android.app.Application
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.unit.Density
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.data.ImageStore
import fm.bae.app.data.LocalImageStore
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.storage.AndroidPinningRow
import fm.bae.app.ui.storage.AndroidPinningRowPlaceholder
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(BaeRobolectricTestRunner::class)
// Legacy graphics measures no font's line height.
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], application = Application::class)
class AndroidPlaceholderRowTest {
    @get:Rule
    val compose = createComposeRule()

    private val track =
        TrackRowData(
            title = "Track Title",
            line = "Track Artist, Compilation Album",
            duration = "3:00",
            listing = TrackListing(cover = null),
        )

    /** Each kind of row a long list draws, beside its placeholder. */
    private val rows: Map<String, Pair<@Composable () -> Unit, @Composable () -> Unit>> =
        mapOf(
            "library row" to
                Pair(
                    { AndroidLibraryRow(title = "Name", subtitle = "Detail") },
                    { AndroidLibraryRowPlaceholder() },
                ),
            "inset library row" to
                Pair(
                    { AndroidLibraryRow(title = "Name", subtitle = "Detail", inset = true) },
                    { AndroidLibraryRowPlaceholder(inset = true) },
                ),
            "listed track row" to
                Pair(
                    { AndroidTrackRow(track, menu = null) },
                    { AndroidTrackRowPlaceholder() },
                ),
            "pinning row" to
                Pair(
                    {
                        val op = PreviewData.downloadOp()
                        AndroidPinningRow(
                            op = op,
                            progress = PreviewData.downloadStore().latestProgress(op.releaseId),
                            onCancel = {},
                            onRetry = {},
                        )
                    },
                    { AndroidPinningRowPlaceholder() },
                ),
        )

    @Test
    fun aPlaceholderIsAsTallAsItsRow() {
        val fontScale = mutableFloatStateOf(1f)
        val shown = mutableStateOf(rows.values.first())
        var rowHeight = 0
        var placeholderHeight = 0
        compose.setContent {
            val density = Density(LocalDensity.current.density, fontScale.floatValue)
            TestTheme {
                CompositionLocalProvider(
                    LocalDensity provides density,
                    LocalImageStore provides ImageStore.unresolved(),
                ) {
                    val (row, placeholder) = shown.value
                    Column {
                        Column(Modifier.onSizeChanged { rowHeight = it.height }) { row() }
                        Column(Modifier.onSizeChanged { placeholderHeight = it.height }) { placeholder() }
                    }
                }
            }
        }
        for (scale in listOf(1f, 1.5f)) {
            for ((kind, pair) in rows) {
                fontScale.floatValue = scale
                shown.value = pair
                compose.waitForIdle()
                assertEquals("$kind at font scale $scale", rowHeight, placeholderHeight)
            }
        }
    }
}
