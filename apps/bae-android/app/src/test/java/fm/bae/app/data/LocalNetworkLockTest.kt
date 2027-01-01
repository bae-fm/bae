package fm.bae.app.data

import android.app.Application
import android.content.Context
import android.net.wifi.WifiManager
import androidx.test.core.app.ApplicationProvider
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.fakecore.FakePlayback
import fm.bae.app.session.LocalNetworkLock
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import uniffi.bae_bridge_playback.BridgeBrowsingFor

/** The multicast lock core takes for each search of the local network, beside the one the picker of receivers takes. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class LocalNetworkLockTest {
    private val context: Context = ApplicationProvider.getApplicationContext()
    private val held get() = shadowOf(context.getSystemService(Context.WIFI_SERVICE) as WifiManager).activeLockCount

    /** A playback that takes the picker's calls to start and end its search for receivers. */
    private class BrowsingPlayback : FakePlayback() {
        override fun startCastDiscovery(asker: BridgeBrowsingFor) = Unit

        override fun stopCastDiscovery(asker: BridgeBrowsingFor) = Unit
    }

    /** With no library open there is no picker and no playback: the lock is the search's alone. */
    @Test
    fun aSearchTakesTheLockAndGivesItBack() {
        val lock = LocalNetworkLock(context)
        assertEquals(0, held)

        lock.acquire()
        lock.acquire()
        assertEquals("two searches at once", 2, held)
        lock.release()
        assertEquals("one search goes on", 1, held)
        lock.release()
        assertEquals(0, held)
    }

    @Test
    fun closingThePickerLeavesTheLockOfASearchHeld() {
        val lock = LocalNetworkLock(context)
        val cast = Cast(BrowsingPlayback(), context)
        lock.acquire()
        cast.startDiscovery(BridgeBrowsingFor.PICKER)
        assertEquals(2, held)

        cast.stopDiscovery(BridgeBrowsingFor.PICKER)

        assertEquals("the search still holds its own", 1, held)
        lock.release()
        assertEquals(0, held)
    }
}
