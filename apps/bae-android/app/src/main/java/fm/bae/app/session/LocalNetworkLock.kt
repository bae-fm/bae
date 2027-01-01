package fm.bae.app.session

import android.content.Context
import android.net.wifi.WifiManager
import uniffi.bae_bridge.BridgeMulticastLock

/**
 * The multicast lock of core's searches for the computer that keeps a library. While Wi-Fi power-save is on, Android
 * drops the multicast packets that such a computer answers with unless an app holds a lock. Core takes this one as a
 * search starts and gives it back as the search ends. The lock counts, since two searches may run at once, and it is
 * apart from the lock that the picker of receivers holds ([fm.bae.app.data.Cast]).
 */
internal class LocalNetworkLock(
    context: Context,
) : BridgeMulticastLock {
    private val lock =
        (context.applicationContext.getSystemService(Context.WIFI_SERVICE) as WifiManager)
            .createMulticastLock("bae-local-network")
            .apply { setReferenceCounted(true) }

    override fun acquire() = lock.acquire()

    override fun release() = lock.release()
}
