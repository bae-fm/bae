package fm.bae.app.shots

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import fm.bae.app.BugReports
import fm.bae.app.LocalBugReports
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.AccentChoice
import fm.bae.app.ui.appearance.AppearanceMode
import fm.bae.app.ui.appearance.AppearancePreferences
import fm.bae.app.ui.appearance.AppearanceStore
import fm.bae.app.ui.appearance.SurfaceTone
import fm.bae.app.ui.navigation.LocalCatalogOpens

/** The look the design boards draw: dark, Midnight, Pink. */
internal val BOARD_APPEARANCE =
    AppearancePreferences(mode = AppearanceMode.DARK, accent = AccentChoice.PINK, tone = SurfaceTone.MIDNIGHT)

/** [BaeTheme] in [appearance] (the boards' look by default), which nothing a shot taps changes., with the root's bug reports. */
@Composable
internal fun ShotTheme(
    appearance: AppearancePreferences = BOARD_APPEARANCE,
    content: @Composable () -> Unit,
) {
    val store = remember { AppearanceStore(appearance) {} }
    BaeTheme(appearance = store) {
        CompositionLocalProvider(
            LocalCatalogOpens provides noCatalogOpens,
            LocalBugReports provides BugReports(),
            content = content,
        )
    }
}
