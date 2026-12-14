package fm.bae.app.ui.downloads

import android.app.Activity
import android.app.Application
import android.view.accessibility.AccessibilityNodeInfo
import android.widget.TextView
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BugReports
import fm.bae.fastvalues.LatestStream
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import uniffi.bae_bridge_transfers.BridgeDownloadTransferProgress

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class DownloadProgressViewTest {
    @Test
    fun aPinWithoutAByteMeasurementReportsNoPercentage() {
        val download = DownloadProgressView(RuntimeEnvironment.getApplication(), BugReports())
        download.follow(LatestStream.written<BridgeDownloadTransferProgress>().source("release"))
        val info = AccessibilityNodeInfo()
        download.getChildAt(0).onInitializeAccessibilityNodeInfo(info)
        assertNull(info.rangeInfo)
    }

    /** The byte line is the same text while the amounts it shows are the same, and shows new words at once when they change. */
    @Test
    fun theByteLineFollowsTheAmountsItShows() {
        val activity = Robolectric.buildActivity(Activity::class.java).setup().get()
        val download = DownloadProgressView(activity, BugReports()).also { activity.setContentView(it) }
        val line = download.getChildAt(1) as TextView
        val progress = LatestStream.written<BridgeDownloadTransferProgress>()
        progress.write("release", transfer(bytesDone = 120_000_000uL, fraction = 0.4))
        download.follow(progress.source("release"))
        val shown = line.text.toString()
        assertNotEquals("", shown)

        progress.write("release", transfer(bytesDone = 120_000_001uL, fraction = 0.4000001))
        assertEquals(shown, line.text.toString())

        progress.write("release", transfer(bytesDone = 150_000_000uL, fraction = 0.5))
        assertNotEquals(shown, line.text.toString())
    }

    private fun transfer(
        bytesDone: ULong,
        fraction: Double,
    ) = BridgeDownloadTransferProgress(bytesDone = bytesDone, bytesTotal = 300_000_000uL, fraction = fraction, throughputBps = null)
}
