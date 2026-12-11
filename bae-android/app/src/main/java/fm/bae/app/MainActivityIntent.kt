package fm.bae.app

import android.content.Context
import android.content.Intent

/**
 * Opens bae's main screen over whatever bae shows: the activity the manifest
 * names for the launcher, brought to the front with its state kept. The
 * playback notification, the widget and a sign-in's return open it.
 */
internal fun mainActivityIntent(context: Context): Intent =
    checkNotNull(context.packageManager.getLaunchIntentForPackage(context.packageName)) {
        "the manifest names no launcher activity"
    }.setFlags(Intent.FLAG_ACTIVITY_CLEAR_TOP or Intent.FLAG_ACTIVITY_SINGLE_TOP)
