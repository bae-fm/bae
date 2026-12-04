package fm.bae.app.ui.downloads

import android.app.Activity
import android.app.Application
import android.os.Looper
import android.view.accessibility.AccessibilityNodeInfo
import android.widget.TextView
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.fastvalues.LatestStream
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeDownloadTransferProgress
import java.time.Duration

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class DownloadProgressViewTest {
    @Test
    fun aPinWithoutAByteMeasurementReportsNoPercentage() {
        val download = DownloadProgressView(RuntimeEnvironment.getApplication())
        download.follow(LatestStream.written<BridgeDownloadTransferProgress>().source("release"))
        val info = AccessibilityNodeInfo()
        download.getChildAt(0).onInitializeAccessibilityNodeInfo(info)
        assertNull(info.rangeInfo)
    }

    /** The byte line is the same text while the amounts it shows are the same, and new words once they change. */
    @Test
    fun theByteLineFollowsTheAmountsItShows() {
        val activity = Robolectric.buildActivity(Activity::class.java).setup().get()
        val download = DownloadProgressView(activity).also { activity.setContentView(it) }
        val line = download.getChildAt(1) as TextView
        val progress = LatestStream.written<BridgeDownloadTransferProgress>()
        progress.write("release", transfer(bytesDone = 120_000_000uL, fraction = 0.4))
        download.follow(progress.source("release"))
        shadowOf(Looper.getMainLooper()).idleFor(FRAME)
        val shown = line.text.toString()
        assertNotEquals("", shown)

        progress.write("release", transfer(bytesDone = 120_000_000uL, fraction = 0.4000001))
        shadowOf(Looper.getMainLooper()).idleFor(FRAME)
        assertEquals(shown, line.text.toString())

        progress.write("release", transfer(bytesDone = 150_000_000uL, fraction = 0.5))
        shadowOf(Looper.getMainLooper()).idleFor(FRAME)
        assertNotEquals(shown, line.text.toString())
    }

    private fun transfer(
        bytesDone: ULong,
        fraction: Double,
    ) = BridgeDownloadTransferProgress(bytesDone = bytesDone, bytesTotal = 300_000_000uL, fraction = fraction, throughputBps = null)

    private companion object {
        val FRAME: Duration = Duration.ofMillis(20)
    }
}
