package fm.bae.app.ui.albumdetail

import android.app.Application
import androidx.test.core.app.ApplicationProvider
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.ui.credits.trackRunsText
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_albums.BridgeCoveredTracks
import uniffi.bae_bridge_albums.BridgeTrackRun

/** The words for the tracks a Details row covers. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class DetailsRowsTest {
    private val context get() = ApplicationProvider.getApplicationContext<Application>()

    private fun run(
        first: Int,
        last: Int = first,
    ) = BridgeTrackRun(first.toString(), last.toString(), (last - first + 1).toUInt())

    @Test
    fun oneTrackIsNamedByItsNumber() {
        assertEquals("Track 10", context.trackRunsText(BridgeCoveredTracks.One("10")))
    }

    @Test
    fun aLongerRunNamesItsFirstAndLast() {
        assertEquals("Tracks 1 to 6", context.trackRunsText(BridgeCoveredTracks.Runs(listOf(run(1, 6)))))
    }

    @Test
    fun severalRunsAreListed() {
        assertEquals("Tracks 1, 3, and 7", context.trackRunsText(BridgeCoveredTracks.Runs(listOf(run(1), run(3), run(7)))))
    }
}
