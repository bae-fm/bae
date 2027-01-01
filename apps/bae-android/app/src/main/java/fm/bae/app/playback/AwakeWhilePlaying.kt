package fm.bae.app.playback

import android.annotation.SuppressLint
import android.content.Context
import android.os.PowerManager

/**
 * Keeps the processor awake while a track loads or plays. The audio system does so while there is sound, and the
 * playback service keeps the process alive, but with the screen off neither keeps the phone from sleeping through a
 * wait for the next track's bytes.
 */
internal class AwakeWhilePlaying(
    context: Context,
) {
    private val lock =
        (context.getSystemService(Context.POWER_SERVICE) as PowerManager)
            .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "bae:playback")
            .apply { setReferenceCounted(false) }

    /**
     * Keep the phone awake from now on, or let it sleep. A play lasts as long as the person lets it, so no limit ends
     * it.
     */
    @SuppressLint("WakelockTimeout")
    fun set(playing: Boolean) {
        if (playing == lock.isHeld) return
        if (playing) lock.acquire() else lock.release()
    }
}
