package fm.bae.app.ui.components

import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.annotation.StringRes
import fm.bae.app.BaeLogger
import fm.bae.app.DisplayError

private val logger = BaeLogger("bae.OpenInBrowser")

/** Open `webUrl` in the browser; when no app on this device opens it, the error to show, which says [noApp]. */
fun openInBrowser(
    context: Context,
    webUrl: String,
    @StringRes noApp: Int,
): DisplayError? =
    try {
        context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(webUrl)).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        null
    } catch (e: ActivityNotFoundException) {
        logger.warning("no app opened the web address $webUrl", e)
        DisplayError(context.getString(noApp))
    }
