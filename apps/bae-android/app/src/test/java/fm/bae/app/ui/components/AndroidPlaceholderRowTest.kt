package fm.bae.app.ui.components

import android.app.Application
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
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
import org.junit.Assert.assertNotEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

private const val LARGER_FONT = 1.5f

private const val SETTLE_MILLIS = 100L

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

    @Test
    fun aLibraryRowPlaceholderIsAsTallAsItsRow() = assertLibraryRow(fontScale = 1f)

    @Test
    fun aLibraryRowPlaceholderIsAsTallAsItsRowAtALargerFont() = assertLibraryRow(fontScale = LARGER_FONT)

    @Test
    fun anInsetLibraryRowPlaceholderIsAsTallAsItsRow() = assertInsetLibraryRow(fontScale = 1f)

    @Test
    fun anInsetLibraryRowPlaceholderIsAsTallAsItsRowAtALargerFont() = assertInsetLibraryRow(fontScale = LARGER_FONT)

    @Test
    fun aLibraryRowWithNoSecondLineIsAsTallAsItsPlaceholder() = assertOneLineLibraryRow(fontScale = 1f)

    @Test
    fun aLibraryRowWithNoSecondLineIsAsTallAsItsPlaceholderAtALargerFont() = assertOneLineLibraryRow(fontScale = LARGER_FONT)

    @Test
    fun anInsetLibraryRowWithNoSecondLineIsAsTallAsItsPlaceholder() = assertOneLineInsetLibraryRow(fontScale = 1f)

    @Test
    fun anInsetLibraryRowWithNoSecondLineIsAsTallAsItsPlaceholderAtALargerFont() = assertOneLineInsetLibraryRow(fontScale = LARGER_FONT)

    @Test
    fun aListedTrackRowPlaceholderIsAsTallAsItsRow() = assertListedTrackRow(fontScale = 1f)

    @Test
    fun aListedTrackRowPlaceholderIsAsTallAsItsRowAtALargerFont() = assertListedTrackRow(fontScale = LARGER_FONT)

    @Test
    fun aPinningRowPlaceholderIsAsTallAsItsRow() = assertPinningRow(fontScale = 1f)

    @Test
    fun aPinningRowPlaceholderIsAsTallAsItsRowAtALargerFont() = assertPinningRow(fontScale = LARGER_FONT)

    private fun assertLibraryRow(fontScale: Float) =
        assertAsTall(
            fontScale,
            row = { AndroidLibraryRow(title = "Name", subtitle = "Detail") },
            placeholder = { AndroidLibraryRowPlaceholder() },
        )

    private fun assertInsetLibraryRow(fontScale: Float) =
        assertAsTall(
            fontScale,
            row = { AndroidLibraryRow(title = "Name", subtitle = "Detail", inset = true) },
            placeholder = { AndroidLibraryRowPlaceholder(inset = true) },
        )

    private fun assertOneLineLibraryRow(fontScale: Float) =
        assertAsTall(
            fontScale,
            row = { AndroidLibraryRow(title = "Name") },
            placeholder = { AndroidLibraryRowPlaceholder() },
        )

    private fun assertOneLineInsetLibraryRow(fontScale: Float) =
        assertAsTall(
            fontScale,
            row = { AndroidLibraryRow(title = "Name", inset = true) },
            placeholder = { AndroidLibraryRowPlaceholder(inset = true) },
        )

    private fun assertListedTrackRow(fontScale: Float) =
        assertAsTall(
            fontScale,
            row = { AndroidTrackRow(track, menu = null) },
            placeholder = { AndroidTrackRowPlaceholder() },
        )

    private fun assertPinningRow(fontScale: Float) =
        assertAsTall(
            fontScale,
            row = {
                val op = PreviewData.downloadOp()
                AndroidPinningRow(
                    op = op,
                    progress = PreviewData.downloadStore().latestProgress(op.releaseId),
                    onCancel = {},
                    onRetry = {},
                )
            },
            placeholder = { AndroidPinningRowPlaceholder() },
        )

    private fun assertAsTall(
        fontScale: Float,
        row: @Composable () -> Unit,
        placeholder: @Composable () -> Unit,
    ) {
        var rowHeight = 0
        var placeholderHeight = 0
        compose.mainClock.autoAdvance = false
        compose.setContent {
            val density = Density(LocalDensity.current.density, fontScale)
            TestTheme {
                CompositionLocalProvider(
                    LocalDensity provides density,
                    LocalImageStore provides ImageStore.unresolved(),
                ) {
                    Column {
                        Column(Modifier.onSizeChanged { rowHeight = it.height }) { row() }
                        Column(Modifier.onSizeChanged { placeholderHeight = it.height }) { placeholder() }
                    }
                }
            }
        }
        compose.mainClock.advanceTimeBy(SETTLE_MILLIS)
        assertNotEquals(0, rowHeight)
        assertEquals(rowHeight, placeholderHeight)
    }
}
