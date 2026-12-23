package fm.bae.app.ui.appearance

import android.animation.ValueAnimator
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.database.ContentObserver
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.PowerManager
import android.provider.Settings
import androidx.annotation.MainThread
import androidx.annotation.RequiresApi
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext

/**
 * Whether Android's animations are on: the current setting from the first composition, then each change that
 * [observeAndroidAnimatorScale] reports.
 */
@Composable
fun androidAnimationsAreOn(): Boolean {
    val context = LocalContext.current
    var on by remember(context) { mutableStateOf(currentAnimatorScale(context) > 0f) }
    DisposableEffect(context) {
        val stop = observeAndroidAnimatorScale(context) { on = it > 0f }
        onDispose { stop() }
    }
    return on
}

/** Reports the current platform setting and its changes on the UI thread until the caller unsubscribes. */
@MainThread
fun observeAndroidAnimatorScale(
    context: Context,
    onChange: (Float) -> Unit,
): () -> Unit =
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
        observePlatformScale(onChange)
    } else {
        observeLegacyScale(context, onChange)
    }

/** The animator scale of the platform now: zero while animations are off. */
private fun currentAnimatorScale(context: Context): Float =
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
        ValueAnimator.getDurationScale()
    } else {
        legacyAnimatorScale(context)
    }

// Before Android 13, the process's animator scale can lag behind Battery Saver and the setting, so read both.
private fun legacyAnimatorScale(context: Context): Float {
    val power = checkNotNull(context.getSystemService(PowerManager::class.java))
    return if (power.isPowerSaveMode) {
        0f
    } else {
        Settings.Global.getFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f)
    }
}

@RequiresApi(Build.VERSION_CODES.TIRAMISU)
private fun observePlatformScale(onChange: (Float) -> Unit): () -> Unit {
    val main = Handler(Looper.getMainLooper())
    var active = true
    val callback = Runnable { if (active) onChange(ValueAnimator.getDurationScale()) }
    val listener = ValueAnimator.DurationScaleChangeListener { main.post(callback) }
    ValueAnimator.registerDurationScaleChangeListener(listener)
    callback.run()
    return {
        active = false
        ValueAnimator.unregisterDurationScaleChangeListener(listener)
        main.removeCallbacks(callback)
    }
}

private fun observeLegacyScale(
    context: Context,
    onChange: (Float) -> Unit,
): () -> Unit {
    val resolver = context.contentResolver
    var active = true

    fun report() {
        if (active) onChange(legacyAnimatorScale(context))
    }
    val batterySaver =
        object : BroadcastReceiver() {
            override fun onReceive(
                context: Context,
                intent: Intent,
            ) = report()
        }
    val scaleSetting =
        object : ContentObserver(Handler(Looper.getMainLooper())) {
            override fun onChange(selfChange: Boolean) {
                report()
            }
        }
    // Only Android can send this protected broadcast. This path runs before Android added receiver flags.
    context.registerReceiver(batterySaver, IntentFilter(PowerManager.ACTION_POWER_SAVE_MODE_CHANGED))
    val scaleUri = Settings.Global.getUriFor(Settings.Global.ANIMATOR_DURATION_SCALE)
    resolver.registerContentObserver(scaleUri, false, scaleSetting)
    report()
    return {
        active = false
        resolver.unregisterContentObserver(scaleSetting)
        context.unregisterReceiver(batterySaver)
    }
}
