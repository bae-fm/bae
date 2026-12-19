package fm.bae.app.ui.components

import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalContext
import fm.bae.app.BaeLogger
import fm.bae.app.DisplayError
import fm.bae.app.R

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

/** The web links of one page, and why the last tap on one of them opened nothing. */
class PageLinks(
    private val context: Context,
    private val failed: MutableState<Pair<String, DisplayError>?>,
) {
    fun open(url: String) {
        failed.value = openInBrowser(context, url, R.string.link_no_app)?.let { url to it }
    }

    /** The notice for the link at [url], when the last tap was on it and no app opened it. */
    fun failure(url: String): DisplayError? = failed.value?.takeIf { it.first == url }?.second
}

/** The links of the page that [page] identifies: another page starts with no notice. */
@Composable
fun rememberPageLinks(page: Any): PageLinks {
    val context = LocalContext.current
    val failed = remember(page) { mutableStateOf<Pair<String, DisplayError>?>(null) }
    return remember(context, failed) { PageLinks(context, failed) }
}
