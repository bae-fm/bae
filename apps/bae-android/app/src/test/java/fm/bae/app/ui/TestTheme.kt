package fm.bae.app.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import fm.bae.app.BugReports
import fm.bae.app.LocalBugReports
import fm.bae.app.shots.noCatalogOpens
import fm.bae.app.ui.appearance.AppearancePreferences
import fm.bae.app.ui.appearance.AppearanceStore
import fm.bae.app.ui.navigation.LocalCatalogOpens

/** [BaeTheme] in the default appearance, as the root opens it for a person who chose nothing, with no file read., with the root's bug reports. */
@Composable
internal fun TestTheme(content: @Composable () -> Unit) {
    val appearance = remember { AppearanceStore(AppearancePreferences()) {} }
    BaeTheme(appearance) {
        CompositionLocalProvider(
            LocalCatalogOpens provides noCatalogOpens,
            LocalBugReports provides BugReports(),
            content = content,
        )
    }
}
