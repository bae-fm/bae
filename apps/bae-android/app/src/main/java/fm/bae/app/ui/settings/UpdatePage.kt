package fm.bae.app.ui.settings

import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import fm.bae.app.BaeLogger
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.ui.components.openInBrowser

private val logger = BaeLogger("bae.UpdatePage")

/** Where a person who got bae from no store gets the newer one. */
private const val INSTALLATION_PAGE = "https://bae.fm/guide/installation#android"

/** A store that installs bae: the package of its app, and its website's address for an app, up to the app's package. */
private enum class AppStore(
    val packageName: String,
    val website: String,
) {
    GOOGLE_PLAY("com.android.vending", "https://play.google.com/store/apps/details?id="),
    F_DROID("org.fdroid.fdroid", "https://f-droid.org/packages/"),
}

/**
 * Open the page of the place the person got bae from: this edition's page in the store that installed it, or bae.fm's
 * installation page when no store did. The error to show when no app on this device opens the page.
 */
internal fun openUpdatePage(context: Context): DisplayError? {
    val installer = installerPackage(context)
    val store = AppStore.entries.find { it.packageName == installer }
    return when {
        store == null -> openInBrowser(context, INSTALLATION_PAGE, R.string.link_no_app)
        openInStore(context, store) -> null
        else -> openInBrowser(context, store.website + context.packageName, R.string.link_no_app)
    }
}

/** The package of the app that installed this one; null when Android names none, as for an install over adb. */
private fun installerPackage(context: Context): String? =
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
        context.packageManager.getInstallSourceInfo(context.packageName).installingPackageName
    } else {
        @Suppress("DEPRECATION")
        context.packageManager.getInstallerPackageName(context.packageName)
    }

/** Open bae's page in the app of [store]; whether that app opened it. Both stores' apps open `market` addresses. */
private fun openInStore(
    context: Context,
    store: AppStore,
): Boolean =
    try {
        context.startActivity(
            Intent(Intent.ACTION_VIEW, Uri.parse("market://details?id=${context.packageName}"))
                .setPackage(store.packageName)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
        )
        true
    } catch (e: ActivityNotFoundException) {
        logger.warning("the app of $store can't open bae's page", e)
        false
    }
