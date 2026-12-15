package fm.bae.app.ui.components

import androidx.compose.material3.ButtonColors
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.graphics.Color
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.LocalAppearanceStore
import fm.bae.app.ui.appearance.appearanceColorScheme

@Composable
internal fun tonalColors(): ButtonColors =
    ButtonDefaults.filledTonalButtonColors(
        disabledContainerColor = disabledContainer(),
        disabledContentColor = disabledContent(),
    )

/** Dark mode's colour scheme, which the gallery's backdrop is drawn in, whichever appearance is chosen. */
@Composable
private fun stageScheme(): ColorScheme {
    val preferences by LocalAppearanceStore.current.preferences.collectAsState()
    return remember(preferences) { appearanceColorScheme(preferences, dark = true) }
}

/** A tonal button on the gallery's backdrop, which is dark in both modes: dark mode's tile under white words. */
@Composable
internal fun stageTonalColors(): ButtonColors =
    ButtonDefaults.filledTonalButtonColors(
        containerColor = stageScheme().secondaryContainer,
        contentColor = BaeTheme.colors.onFill,
        disabledContainerColor = disabledContainer(),
        disabledContentColor = disabledContent(),
    )

/** A text button uses the dark palette on the gallery backdrop in both appearances. */
@Composable
internal fun stageTextColors(tone: ButtonTone): ButtonColors {
    val scheme = stageScheme()
    return textColors(tone.color(scheme), scheme)
}

@Composable
internal fun outlinedColors(tone: Color): ButtonColors =
    ButtonDefaults.outlinedButtonColors(contentColor = tone, disabledContentColor = disabledContent())

/** A text button's colours: the accent unless a [tone] says another, whatever colour surrounds the button. */
@Composable
internal fun textColors(
    tone: Color?,
    scheme: ColorScheme = MaterialTheme.colorScheme,
): ButtonColors =
    ButtonDefaults.textButtonColors(
        contentColor = tone ?: scheme.primary,
        disabledContentColor = disabledContent(scheme.onSurface),
    )

/** A disabled button's words: the screen's text at 38%, whatever the kind and tone. */
@Composable
internal fun disabledContent(color: Color = MaterialTheme.colorScheme.onSurface) = color.copy(alpha = DISABLED_ALPHA)

/** A disabled filled or tonal button's fill, and a plain outlined one's outline: the screen's text at 12%. */
@Composable
internal fun disabledContainer(): Color = MaterialTheme.colorScheme.onSurface.copy(alpha = DISABLED_FILL_ALPHA)

private const val DISABLED_FILL_ALPHA = 0.12f
