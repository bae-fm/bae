package fm.bae.app.ui

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.LocalTonalElevationEnabled
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import fm.bae.app.ui.appearance.AppearanceMode
import fm.bae.app.ui.appearance.AppearancePreferences
import fm.bae.app.ui.appearance.AppearanceStore
import fm.bae.app.ui.appearance.LocalAppearanceStore
import fm.bae.app.ui.appearance.SemanticColors
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.appearance.ToneSurfaces
import fm.bae.app.ui.appearance.appearanceColorScheme
import fm.bae.app.ui.appearance.colors
import fm.bae.app.ui.appearance.semanticColors
import fm.bae.app.ui.appearance.surfaces

val LocalPrimaryFill = staticCompositionLocalOf<Color> { error("BaeTheme provides primary button colors") }
private val LocalSemanticColors = staticCompositionLocalOf<SemanticColors> { error("BaeTheme provides colours") }
private val LocalToneSurfaces = staticCompositionLocalOf<ToneSurfaces> { error("BaeTheme provides surfaces") }
private val LocalIsDark = staticCompositionLocalOf<Boolean> { error("BaeTheme provides the appearance") }

/**
 * The text styles Material's own components draw with, set to the design's: a button's or chip's label, a snackbar's
 * message, a field's text, its raised label and its helper line. Material's other styles stay as they are.
 */
private val baeTypography =
    Typography(
        labelLarge = ThemeText.androidLabel.style,
        bodyMedium = ThemeText.body.style,
        bodySmall = ThemeText.detail.style,
        bodyLarge = ThemeText.androidBodyLarge.style,
    )

/** The shared theme's roles for the chosen appearance. */
object BaeTheme {
    val colors: SemanticColors
        @Composable
        @ReadOnlyComposable
        get() = LocalSemanticColors.current

    val surfaces: ToneSurfaces
        @Composable
        @ReadOnlyComposable
        get() = LocalToneSurfaces.current

    /** Whether the chosen appearance is dark. */
    val isDark: Boolean
        @Composable
        @ReadOnlyComposable
        get() = LocalIsDark.current
}

/**
 * The theme for the chosen [appearance]. The app opens it once, at the activity's root, with the store read from
 * the person's appearance file; every screen below inherits it.
 */
@Composable
fun BaeTheme(
    appearance: AppearanceStore,
    content: @Composable () -> Unit,
) {
    val preferences by appearance.preferences.collectAsState()
    val isDark =
        when (preferences.mode) {
            AppearanceMode.SYSTEM -> isSystemInDarkTheme()
            AppearanceMode.LIGHT -> false
            AppearanceMode.DARK -> true
        }
    val colorScheme = remember(preferences, isDark) { appearanceColorScheme(preferences, isDark) }
    CompositionLocalProvider(
        LocalAppearanceStore provides appearance,
        LocalPrimaryFill provides preferences.accent.colors.selection,
        LocalSemanticColors provides semanticColors(isDark),
        LocalIsDark provides isDark,
        LocalToneSurfaces provides preferences.tone.surfaces(isDark),
        LocalTonalElevationEnabled provides false,
    ) {
        MaterialTheme(colorScheme = colorScheme, typography = baeTypography, content = content)
    }
}

/** A shot's theme: the default appearance, nothing read from the person's files. */
@Composable
fun PreviewTheme(content: @Composable () -> Unit) {
    val appearance = remember { AppearanceStore(AppearancePreferences()) {} }
    BaeTheme(appearance, content)
}
